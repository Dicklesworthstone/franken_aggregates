# R8: U.S. aggregates industry structure, geography and calibration anchors

**Report:** R8 (FrankenAggregates research series) · **As of:** 2026-11-28 · **Access date for every FACT URL below:** 2026-11-28
**Inputs re-verified:** DR1 = `deep-research-results-chatgpt.md`, DR2 = `deep-research-results-chatgpt-jeprompt.md` (cited as `DR1:line`, `DR2:line`).
**Scope:** the eight R8 items: producer universe/ownership; state production and unit values; the long-haul system; DOJ/FTC market definitions; price, cost and freight anchors; per-capita consumption; what a credible whole-U.S. twin looks like; and 25–40 high-information local markets.

---

## 0. Conventions (read first)

**Labels**
- **FACT**: verified by me against a primary source or primary dataset, with a URL in the source key (§0.2), accessed 2026-11-28, or against a 10-K page or table.
- **FACT[U]**: cited by DR1/DR2 or a secondary source, not independently verified here.
- **DESIGN**: a FrankenAggregates modeling choice.
- **HYPOTHESIS**: a testable claim; the test is named.
- **TARGET**: a proposed calibration or backtest tolerance.
- **OPEN**: unresolved.

**Units (no naked numbers)**
- **mt** = metric tonne. **st** = short ton (2,000 lb). 1 mt = 1.10231 st.
- **Mmt** = million metric tonnes. **Mst** = million short tons.
- **USGS** (MCS, MYB, MIS) reports in **metric tonnes**.
- **Vulcan, Martin Marietta (MLM), CRH, Knife River, Arcosa and Granite** report "tons", meaning **short tons**. CRH states that its U.S. reserves are in short tons.
- **Amrize** reports "tons" in its 10-K. Whether that is metric or short is **OPEN**.
- **$/mt ÷ 1.10231 = $/st.**
- Price bases:
  - **USGS unit value**: f.o.b. plant, all customers, including internal transfers at estimated value.
  - **Freight-adjusted ASP** (Vulcan): excludes billed freight and delivery.
  - **Reported ASP** (MLM): includes acquisition mix.
  - **Organic ASP** (MLM): excludes acquisitions and divestitures.
  - **Knife River ASP**: includes freight.

### 0.1 What changed versus DR1/DR2
- **All 2026 ownership events DR1/DR2 asserted are now verified** (§2.1.1). The Vulcan–CalPortland item is upgraded to FACT on two primary sources: the DOJ Taiheiyo filing and Vulcan's 2026-06-08 release.
- **The "PPI +6.1% YoY, Oct-2026" claim is verified.** It is BLS WPU1321, preliminary.
- **New since the DRs:**
  - USGS MIS Q2-2026 restates 2025 S&G at **923 Mmt**, not MCS's **870 Mmt** (§2.2.1, trap T3).
  - Diesel averaged **$5.0–6.3/gal** May–Oct 2026, versus $3.66/gal in 2025 (§2.5.2).
  - MLM's Bahamas contract of affreightment **expires in 2026**.
  - MSHA hours concentration closely tracks the USGS size-class distribution. This is useful, but **circular** (§2.7).

### 0.2 Source key (all accessed 2026-11-28)

| Key | Source | URL / file |
|---|---|---|
| S1 | Vulcan Materials FY2025 Form 10-K | https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm |
| S2 | Vulcan Q3-2026 earnings release (8-K Ex.99-1, filed 2026-10-29) | https://www.sec.gov/Archives/edgar/data/0001396009/000114036126041095/ef20084525_ex99-1.htm |
| S3 | Vulcan Q3-2026 Form 10-Q (filed 2026-10-29) | https://www.sec.gov/Archives/edgar/data/1396009/000162828026068102/vmc-20260930.htm |
| S4 | Martin Marietta FY2025 Form 10-K (filed 2026-02-19) | https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-20251231.htm |
| S5 | Martin Marietta Q3-2026 Form 10-Q | https://www.sec.gov/Archives/edgar/data/916076/000119312526447418/mlm-20260930.htm |
| S6 | CRH FY2025 Form 10-K (filed 2026-02-18) | https://www.sec.gov/Archives/edgar/data/849395/000162828026009043/crh-20251231.htm |
| S7 | CRH 8-K Ex.99.1, Arcosa completion | https://www.sec.gov/Archives/edgar/data/0000849395/000119312526429523/d187492dex991.htm |
| S8 | Knife River FY2025 Form 10-K | https://www.sec.gov/Archives/edgar/data/1955520/000195552026000003/knf-20251231.htm |
| S9 | Arcosa FY2025 Form 10-K (filed 2026-02-27) | https://www.sec.gov/Archives/edgar/data/1739445/000173944526000029/aca-20251231.htm |
| S10 | Amrize FY2025 Form 10-K (filed 2026-02-18) | https://www.sec.gov/Archives/edgar/data/2035989/000203598926000017/holcim-20251231.htm |
| S11 | Granite Construction FY2025 Form 10-K | https://www.sec.gov/Archives/edgar/data/861459/000086145926000004/gva-20251231.htm |
| S12 | Eagle Materials 10-K, FY ended 2026-03-31 | https://www.sec.gov/Archives/edgar/data/918646/000119312526230979/exp-20260331.htm |
| S13 | Vulcan press release 2026-06-08 (PR Newswire text via finviz mirror) | https://finviz.com/news/360087/vulcan-sharpens-aggregates-focus-exits-california-concrete-expands-aggregates-footprint-in-dallas-fort-worth-and-into-colorado |
| S14 | USGS Mineral Commodity Summaries 2026, Stone (Crushed) | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf |
| S15 | USGS MCS 2026, Sand and Gravel (Construction) | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf |
| S16 | USGS Minerals Yearbook 2023, Crushed Stone (advance tables `myb1-2023-stonec-ert.xlsx`) | USGS NMIC crushed-stone statistics page |
| S17 | USGS Minerals Yearbook 2023, Construction S&G (advance tables `myb1-2023-sandc-ert.xlsx`) | USGS NMIC construction S&G statistics page |
| S18 | USGS Mineral Industry Surveys, Crushed Stone and Sand & Gravel, Q2-2026 (`mis-2026q2-conagg.pdf/.xlsx`) | USGS NMIC MIS page |
| S19 | MSHA Open Government Data `Mines.txt` (file dated 2026-11-27) | https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp |
| S20 | MSHA `MinesProdQuarterly.txt` (through 2026 Q3; file dated 2026-11-27) | same |
| S21 | Federal Register full texts of DOJ Competitive Impact Statements and FTC notices | https://www.federalregister.gov/d/{doc}: 2026-16850, 2026-11658, 2018-14192, 2018-09458, 2018-00578, 2018-13190, 2015-11724, 2014-15959, 07-5902, 07-2856, 97-14933, 96-24002 |
| S22 | NJ AG v. CRH plc & Arcosa, D.N.J. 2:26-cv-13625, proposed consent judgment (filed 2026-10-20) | https://www.naag.org/wp-content/uploads/2026/11/NJ-Asphalt-Consent-Judgment.pdf |
| S23 | BLS Public Data API v1 (PPI series) | https://api.bls.gov/publicAPI/v1/timeseries/data/ |
| S24 | EIA weekly retail on-highway diesel, U.S. and PADDs (`pet_pri_gnd_dcus_{nus,R10..R50,SCA}_w.htm`; `_a`, `_m`) | https://www.eia.gov/dnav/pet/pet_pri_gnd_dcus_nus_w.htm |
| S25 | EIA Electric Power Monthly Table 5.6.A (Sep-2026 vs Sep-2025) | https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_5_6_a |
| S26 | BLS QCEW 2025 annual averages by industry | https://data.bls.gov/cew/data/api/2025/a/industry/{212312,212321,2123}.csv |
| S27 | Census Vintage 2025 state population estimates | https://www2.census.gov/programs-surveys/popest/tables/2020-2025/state/totals/NST-EST2025-POP.xlsx |
| S28 | ATRI Operational Costs of Trucking, landing page (2026 Update = 2025 data) | https://truckingresearch.org/atri-research/operational-costs-of-trucking/ |
| S29 | Lake Carriers' Association, Oct-2026 limestone cargo report | https://lcaships.com/cargo-reports-october-2026-limestone-from-ports-text-tabular-copy-2/ |

---

## 1. Executive summary: the most decision-relevant findings

1. **National scale, latest vintage (FACT, S18).** USGS MIS Q2-2026 puts **2025** U.S. construction-aggregates output at **2,400 Mmt worth $40.0B** f.o.b. plant (≈2,646 Mst).
   - Crushed stone: **1,480 Mmt / $26.9B**.
   - Construction sand and gravel: **923 Mmt / $13.1B**.
   - MCS 2026, published early 2026, had **1.50 Bmt and 870 Mmt** (S14, S15; DR1:9). **Pin data vintages.** The S&G series has moved by about 6% between releases.
2. **Not all of it is construction aggregate (FACT, S14).** About **72%** of crushed stone went to construction aggregate in 2025, **17%** to cement and **6%** to lime.
   - Construction-grade supply is therefore roughly **1,990 Mmt ≈ 2,190 Mst** (DESIGN arithmetic: 0.72 × 1,480 + 923).
   - That is **~5.8 mt (6.4 st) per person**, using the Vintage-2025 population of 341.78 M (S27). The all-uses figure is **7.0 mt (7.7 st) per person**.
3. **Regional intensity varies about 3×, and state production about 12× (FACT-derived, S18 + S27).**
   - Census-division production per person runs from **3.8 mt in the Pacific** division to **12.6 mt in West North Central**.
   - States run from **2.9 mt (MA, NJ)** to **36 mt (WY)**.
   - Production is not consumption. Interstate and water flows matter most in the deficit states: CA, NJ, MA, NY, FL, LA and HI.
4. **Three majors now each move ~200–240 Mst/yr.** Together they hold roughly **26–29% of U.S. construction-grade tonnage** (DESIGN estimate; volume definitions differ).
   - Vulcan: 2025 production 227.7 Mst; shipments 226.8 Mst (S1).
   - Martin Marietta: 2025 shipments 198.5 Mst (S4). Pro forma it adds ~20 Mst/yr from the QUIKRETE exchange and >8 Mst/yr from New Frontier (S5).
   - CRH: 2025 U.S. extraction 204.5 Mst (S6). Arcosa adds ~34 Mst (S9).
5. **All 2026 events are verified (§2.1.1):**
   - QUIKRETE–Summit closed 2025-02-10 (FACT[U], ~$11.5B EV).
   - MLM–QUIKRETE asset exchange closed **2026-02-23**.
   - MLM–New Frontier closed 2026-05-15.
   - Vulcan sold its California ready-mix to CalPortland (Taiheiyo); completion was announced **2026-06-08**. Vulcan bought Brannan's rail-served Lamar, CO quarry and a DFW yard.
   - MLM–Lhoist North America closed **2026-08-21** for **$12.9B**.
   - CRH–Arcosa closed **2026-10-23**, at **$150/share, ~$8.5B EV**.
6. **The long tail is enormous, and mostly tiny (FACT, S14, S15, S19, S20).**
   - USGS counts ~1,400 crushed-stone companies operating 3,500 quarries, and ~3,400 S&G companies operating 6,500 pits.
   - MSHA lists **4,334 live Stone-canvass mines**: 2,882 active and 1,452 intermittent, of which 1,059 are portable.
   - MSHA lists **6,029 live S&G mines**: 2,399 active and 3,630 intermittent, of which 2,963 are portable.
   - The median 2025 S&G mine logged **4,081 operator hours**, about 2 FTE. The median stone mine logged **13,929 hours**, about 7 FTE.
7. **Concentration by hours matches USGS size classes.**
   - The top **10%** of stone mines (432) hold **53.4%** of 2025 operator hours (FACT, S20).
   - USGS counts **397 crushed-stone operations ≥1 Mmt producing ~50.5%** of tonnage (FACT, S16).
   - This supports an hours→capacity mapping. But USGS imputes its nonrespondents from MSHA hours, so the agreement is **partly circular** (trap T1).
8. **Price geography: the 2025 crushed-stone unit value spans ~3.8× across major states (FACT-derived, S18).**
   - High: **NC $28.87/mt**, GA $28.40, VA $26.86, SC $25.72, TN $24.84, PA $22.54.
   - Low: **MO $9.23/mt**, IA $10.13, OK $11.63, CO $13.25, IN $14.00.
   - S&G spans **$7.94/mt (MN)** to **$20.74/mt (MD)**.
   - This surface is a first-order calibration target.
9. **The majors price well above USGS averages (FACT).**
   - Vulcan's freight-adjusted ASP was **$21.98/st** in 2025 (2024: $21.08; 2023: $19.02) and **$22.84/st** in Q3-2026, +4% YoY (S1, S2).
   - MLM's Q3-2026 **reported ASP was $22.41/st (−3.6%)** and its **organic ASP $23.48/st (+1.0%)**. Acquisition mix dilutes the reported figure (S5).
   - USGS's 2025 national crushed-stone value was **$16.49/st** (= $18.18/mt).
   - So "the industry price" must be defined by basis and mix.
10. **PPI is verified (FACT, S23; October 2026, preliminary).**
    - **WPU1321** (construction sand, gravel and crushed stone): **562.372, +6.1% YoY**.
    - PCU212321212321 (construction S&G mining): **+7.5%**.
    - PCU212312212312 (crushed and broken limestone): **+5.5%**.
    - PCU327320327320 (ready-mix concrete): **+2.4%**.
    - PCU324121324121 (asphalt paving mixtures and blocks): **+7.8%**.
11. **A 2026 diesel shock is in the data (FACT, S24).**
    - U.S. on-highway diesel averaged **$3.660/gal in 2025**. It averaged $5.600 (May), $5.024 (Jun), $4.955 (Jul), $5.462 (Aug), **$6.291 (Sep)** and $6.252 (Oct) in 2026.
    - On 2026-11-23 it ranged from **$5.294 (Gulf Coast, PADD 3)** to **$7.436 (California)**.
    - Vulcan's Q3-2026 freight-adjusted cash cost was **$10.89/st, +7% YoY, +3% excluding diesel** (S2).
    - The gym's fuel shock and pass-through mechanics need to be first-class.
12. **Freight is about a quarter of delivered revenue (FACT, S1, S2).**
    - Vulcan billed **$1,215.2M** of freight and delivery on 226.8 Mst in 2025, **$5.36/st across all tons**. Q3-2026 was **$5.82/st**.
    - Mode split: **~80%** truck direct, **~15%** via a rail or water yard then truck, **<5%** direct rail or water.
    - Downstream delivery radius is **~20–25 miles**.
13. **Truck cost anchor.** ATRI's 2026 Update (2025 data) gives **$2.336 per mile** all-in and **$1.854 per mile excluding fuel** (FACT, S28).
    - At a 25-st payload with an empty return, that is **≈$0.19 per ton-mile one-way**. At late-2026 diesel it is **≈$0.21** (DESIGN arithmetic).
    - This is consistent with DR2:144's **$0.15–$0.25 per ton-mile** (FACT[U]).
14. **Rail and water reshape market boundaries (FACT, S21 2014-15959; S1; S4).**
    - DOJ's MLM/TXI case put **quarry-to-yard rail hauls at 100–200 miles** and **yards handling 75–100-car unit trains** inside the Dallas market.
    - Vulcan's capacity equivalents: one railcar ≈ 4–5 truckloads; one barge ≈ 65; one Panamax self-unloader ≈ 2,500.
    - MLM runs **89 aggregates yards**. Vulcan runs **107 sales yards**.
15. **Ocean imports are small nationally but decisive locally (FACT, S14, S15; S4; S3).**
    - Crushed-stone imports were **~10 Mmt** in 2025, about 0.7% of output. Over 2021–24 they came from Canada (42%), Mexico (23%), the Bahamas (15%) and Honduras (15%).
    - S&G imports were **~4 Mmt**, about 90% from Canada.
    - **MLM's take-or-pay contracts of affreightment expire in 2026 (Bahamas) and 2027 (Nova Scotia)** (S4, MD&A p.44).
    - Vulcan's Calica quarry (Quintana Roo, Mexico) remains offline. A NAFTA tribunal (July 2026) found a violation but awarded negligible damages. Vulcan filed a new ICSID claim in October 2026 (S3).
16. **Great Lakes limestone is weak (FACT, S29).** U.S.-flag Lakes limestone shipments were **2.95 M tons in Oct-2026 (−7.8% YoY)** and **18.8 M tons YTD (−17.7%; −22.4% vs. the 5-year average)**. The unit is "tons"; LCA convention is net (short) tons (FACT[U]).
17. **Deficit markets are identifiable from public data (FACT, S16, S18).**
    - Louisiana has **0 crushed-stone quarries and 9 yards** (MYB 2023).
    - Hawaii has the highest all-aggregates unit value, **$29.02/mt**.
    - Mississippi crushed stone is **$49.54/mt** on just 2.18 Mmt.
    - California produces **3.3 mt/person**. NJ and MA produce **2.9 mt/person**.
18. **Antitrust markets are county-set or metro, DOT-spec-qualified, and multimodal (FACT, S21).**
    - DOJ has defined coarse-aggregate markets as sets of counties: Atlanta and its submarkets, Forsyth/north Fulton GA, Washington County MD, southern WV counties.
    - The remedy is always **named quarries and rail yards**.
    - The 2026 cases moved downstream: **Shelby County TN hot-mix asphalt** (CRH/APAC-Standard), **San Diego ready-mix** (Taiheiyo/CalPortland–Vulcan) and **New Jersey HMA** (NJ AG v. CRH/Arcosa; five plants).
19. **Vertical foreclosure is a real theory, not a hypothetical (FACT, S21 2018-14192).** In CRH/Pounding Mill, the parties held >80% of WVDOT-qualified aggregate in four counties. DOJ alleged that controlling the aggregate source could weaken an independent asphalt rival. The gym should score input foreclosure.
20. **Seasonality is severe and regional (FACT, S18).**
    - Nationally, Q1 is **19.2%** of 2025 crushed stone and **18.4%** of S&G.
    - Minnesota S&G is only **3.7%** in Q1. Texas S&G is **22.5%**.
    - MSHA hours are flatter: Q1 is **23.4%** of 2025 stone hours (S20). Maintenance in the off-season decouples hours from tons.
21. **Labor and power anchors (FACT, S26, S25).**
    - QCEW 2025: NAICS 2123 (nonmetallic mining) **103,242 jobs** at an average annual pay of **$88,990**. NAICS 212321 (construction S&G): **32,072 jobs, $87,720**. NAICS 212312 (limestone): **23,725 jobs, $85,513**.
    - Industrial electricity in Sep-2026 averaged **9.52¢/kWh** nationally: TN 6.81, TX 6.99, CA 24.17.
22. **Short-run signals disagree, so treat USGS quarterlies as noisy (HYPOTHESIS).**
    - USGS Q2-2026 shows crushed stone **+6.8% YoY** (S18).
    - Over the same quarter, MSHA stone hours rose only **+0.6%** (S20).
    - In Q3-2026, Vulcan's shipments fell **3%** and MLM's organic shipments **1.1%** (S2, S5).
    - Some state quarter changes are implausible: Nevada S&G +118% in Q1, Minnesota S&G +72% in Q2.
    - **Test:** compare the Q2/Q3-2026 MIS revisions in the next release, and regress state MIS YoY on MSHA-hours YoY.
23. **Twin design implication (DESIGN, §3).** Model ~1,400 explicitly named sites covering ~60% of operator hours:
    - every majors' site, plus
    - stone mines >50k hours (722 mines, 65.6% of stone hours), plus
    - S&G mines >25k hours (690 mines, 54.3% of S&G hours).

    Model ~5,100 mid-size archetype agents, plus a county-level fringe supply curve for ~4,000 tiny, intermittent or portable sites. Calibrate to:
    - USGS state × quarter tonnage and value,
    - the majors' quarterly volumes and ASPs, and
    - PPI WPU1321.

---

## 2. Detailed findings

### 2.1 Item 1: Producer universe and ownership, as of 2026-11

#### 2.1.1 Re-verification of the 2026 claims

| Claim (DR1:23 and others) | Status | Primary evidence | Detail |
|---|---|---|---|
| CRH completed the Arcosa acquisition 2026-10-23, ~$8.5B | **FACT** | S7 | $150/share cash; EV ~$8.5B. Announced 2026-06-22 (FACT[U]: 11.5× 2026E adj. EBITDA; 109 quarries and yards, 9 asphalt plants, 19 terminals, ~35 Mst 2025 aggregates shipments). DOJ referred the matter to New Jersey without a Second Request (FACT[U]). The NJ AG filed in D.N.J. **2:26-cv-13625 on 2026-10-20** with a proposed consent judgment to divest five HMA plants: Flemington (205 Pennsylvania Ave, an Arcosa plant), Hillsborough (340 Valley Rd, an Arcosa plant), South River, Howell and Pennington (FACT, S22). The 2026-10-22 approval date is FACT[U]. |
| MLM–QUIKRETE asset exchange closed 2026-02-23 | **FACT** | S5 | MLM received aggregates operations of ~20 Mst/yr in **VA, MO, KS and Vancouver BC**, a Vancouver asphalt and paving business, and **$450M** cash. QUIKRETE received the **Midlothian TX cement plant**, the cement terminals, Texas ready-mix and land. MLM booked $172M of goodwill. FACT[U]: total consideration $3,175M; MLM 2026 shipments guidance 222 Mst (vs. 202 Mst before the deal). |
| MLM acquired New Frontier Materials (St. Louis) | **FACT** | S5 | Closed 2026-05-15; >8 Mst/yr. |
| MLM acquired Lhoist North America, ~$12.9B | **FACT** | S5 | Closed **2026-08-21**: **$7.0B cash + 10,953,543 MLM shares (~$5.9B)**. The lime and specialty business is a new adjacency for MLM. Its lime quarries are in the MSHA Stone canvass (trap T4). Q3-2026 Specialties revenue was $362M; gross profit $88M. |
| Vulcan sold California ready-mix to CalPortland and bought Brannan | **FACT** | S13, S3, S21 (2026-11658) | The 2026-06-08 release announces completion of the CA ready-mix sale. It also announces the purchase of Brannan Sand & Gravel's **southern Colorado and DFW operations**: "a rail-connected aggregate quarry with long-term reserves in Lamar, Colorado" and "a new distribution yard in Dallas-Fort Worth". The release does not name the buyer. The buyer is established by **U.S. v. Taiheiyo Cement (CalPortland)**, D.D.C. (FR 2026-11658, 2026-06-11; deal $712M), which required divesting **three San Diego County ready-mix plants to Holliday Rock**. A CA AG settlement requires hiring ≥90% of the employees. The 10-Q (S3) reports a Q2-2026 sale of **California ready-mix plus USVI aggregates and ready-mix for $722.1M** ($572.1M cash plus a $150M receivable due Dec-2027). It also reports **2026 acquisitions of $290.6M**: CO and TX aggregates, CA asphalt, KY aggregates, TN aggregates. |
| QUIKRETE took Summit Materials private, Feb 2025 | FACT[U] | Summit 8-K snippet; DR2:81 | Closed 2025-02-10; ~$11.5B EV. MSHA still lists **"Summit Materials LLC"** as controller of 15 live stone and 42 live S&G mines, and "Quikrete Holdings Inc." of 16 S&G mines (FACT, S19). This is controller-name lag (trap T6). |
| Amrize spun out of Holcim, June 2025 | FACT[U] | (search snippets) | Record date 2025-06-20; trading on NYSE/SIX as AMRZ from 2025-06-23. The FY2025 10-K is FACT (S10; §2.1.2). |

**Q3-2026 operating metrics (FACT)**

**Vulcan (S2):**
- Shipments **62.7 Mst (−3%)**; YTD 172.6 Mst.
- Freight-adjusted ASP **$22.84/st (+4%; +5% mix-adjusted)**.
- Gross profit **$9.46/st**. Cash gross profit **$11.95/st** (vs. $11.84).
- Freight-adjusted cash cost **$10.89/st (+7%; +3% ex-diesel)**.
- Freight and delivery revenue **$364.8M** (YTD $1,013.4M).
- Asphalt **3.9 Mst at $85.49/st**. Ready-mix **0.5 M yd³ at $192.21/yd³**.
- FY2026 adjusted EBITDA guidance **~$2.4B**.

**Martin Marietta (S5):**
- Shipments **67.1 Mst (+15.9%)**; organic **57.3 Mst (−1.1%)**.
- ASP **$22.41/st (−3.6%)**; organic **$23.48/st (+1.0%; +2.7% mix-adjusted)**.
- Aggregates revenue **$1,662M**; gross profit **$512M**.
- 9M shipments **+15.4%**; 9M organic ASP **+1.5%** (+3.1% mix-adjusted).

#### 2.1.2 The majors and listed second tier: 10-K anchors (FACT unless noted)

| Producer | Sites / footprint | Volume | Reserves | Price / margin anchors | Geography | Source |
|---|---|---|---|---|---|---|
| **Vulcan** | 425 active aggregates facilities; 71 asphalt; 76 concrete. Division table: 248 production sites (204 stone + 44 S&G), 107 sales yards, 66 recycle/landfill = 421 | 2025 production 227.7 Mst (2024: 224.2; 2023: 236.0); shipments 226.8 Mst | **16,555.7 Mst** P&P (63% owned / 37% leased; 310k acres); 83% on production-stage properties; 248 production / 81 development / 35 exploration properties; reserve price assumption $14.30–$28.10/st | FA ASP $21.98/st; GP $8.66/st; cash GP $11.33/st (2025) | Top-10 states = 90% of revenue and top-5 = 63%. Order: CA, TX, GA, TN, VA, NC, FL, AL, SC, AZ. 40–55% of volume historically public. Top-5 customers ≈7% of revenue, none >2%. 11,172 U.S. employees | S1 Item 1 (pp.~3–6), Item 2 (pp.~27–31), MD&A (p.~52) |
| **Martin Marietta** | ~400 quarries, mines and yards in 28 states, Canada and the Bahamas; 89 aggregates yards; 4 cement terminals (held for sale at YE2025); 13 underground mines; 45 asphalt plants | 2025 shipments 198.5 Mst (+3.8%; 2024 191.1); pricing +6.9% | Crushed stone 15,988 Mst (East 8,739; Central 2,809; Southwest 3,462; West 977); S&G 924 Mst; ~85 years of life; sites 194 owned / 126 leased / 64 mixed / 16 contractual | 2024 ex-freight division ASPs for reserve tests (§2.5.1) | Top-10 states = 76% of revenue: TX, NC, CO, CA, GA, FL, SC, AZ, IA, MN. Shipments 37% infrastructure, 22% residential, ~36% nonresidential. ~9,600 employees; 2025 capex $807M | S4 Item 1, Item 2, MD&A p.44 |
| **CRH (Americas)** | 1,725 U.S. Americas Materials Solutions locations; **736 U.S. quarries and pits**; 136,345 acres owned + 69,519 leased (U.S.) | Annualized aggregates volume 380.7 Mst group, **231.1 Mst Americas** (includes internal use and annualized acquisitions; trap T7). U.S. extraction 211.6 / 207.1 / **204.5 Mst** (2023 / 2024 / 2025) | U.S. **18,344 million short tons** in-situ (81% hard rock / 12% S&G / 7% other); 88 years to depletion; group 27,519 Mst reserves + 12,968 resources | Not disclosed per ton | National, plus Arcosa (TX, NJ/NY, etc.) since 2026-10-23 | S6 Item 2 |
| **Arcosa** (now CRH) | 52 natural-aggregates operations, 11 specialty, 23 inactive | 2025 production 33.3 Mst (natural 29.9; specialty 3.4). Shipments ~42 Mst of aggregates, specialty materials and asphalt, of which >80% natural and recycled aggregates (≈34 Mst) | 1,250 Mst (684 owned = 55%); natural aggregates 888.2 Mst (TX 184.4) | Stavola bought 2024-10-01 for $1.2B (12.0× gross LTM EBITDA, FACT[U] DR2:263) | TX ≈35% and NJ ≈20% of segment revenue | S9 Item 2 |
| **Knife River** | 208 active aggregates sites; 135 ready-mix; 55 asphalt; 9 liquid-asphalt terminals | 2025 aggregates sold 32.5 Mst; ~35% internal use | 1.3 B st; West 705.1 Mst / 71 sites; Mountain 226.2 / 35; Central 372.8 / 102 | ASP crushed stone **$21.55/st**, S&G **$14.39/st** (*both including freight*) | Western and mid-size markets; Strata acquired 2025-03-07 | S8 |
| **Amrize** | >1,000 sites: 18 cement plants, 143 terminals, **467 aggregates operations**, 273 ready-mix, 50 asphalt; reserves from **376 aggregates pits and quarries** + 16 cement quarries (U.S. + Canada) | Not extracted (OPEN) | 8,220 M "tons" (3,952 proven + 4,268 probable); resources 6,412 M (unit OPEN) | n/a | U.S. + Canada; 2025 acquisitions totaling $98M (Canada RMC/precast, Jamaica Aggregates) | S10 |
| **Granite Construction** | 116 properties: CA 34, KY 1, other 81; 86 production-stage | 2025 aggregates production **22.8 Mst** (2024 18.7; 2023 17.5) | CA: 526.4 Mst S&G + 435.0 hard rock; KY: 407.3 hard rock; other: 338.5 S&G + 373.6 hard rock (≈2,081 Mst); resources 697.7 Mst | Reserve price assumptions **$5–$40/st** | CA and KY are each >10% of mining operations | S11 Item 2 |
| **Eagle Materials** | Aggregates: Central Texas (Austin) limestone and gravel **2,500 kst/yr capacity**; Kansas City limestone (*not operating*); Northern Colorado S&G **1,700 kst/yr** | n/a | n/a | n/a | Cement-centric; aggregates are small | S12 Item 1 table |

**Non-SEC majors and large privates.** Footprint counts are **MSHA live mines (active + intermittent) by current controller**, FACT per S19. The narrative columns are FACT[U].

| Controller (MSHA field) | Live Stone mines | Live S&G mines | Share of 2025 Stone hours | Share of 2025 S&G hours | Notes |
|---|---|---|---|---|---|
| Martin Marietta Materials Inc | 240 | 76 | 7.4% | 2.3% | Includes legacy QUIKRETE-exchange sites. Lhoist lime sites likely still under the Lhoist name (OPEN) |
| CRH PLC | 199 | 221 | 6.9% | 6.2% | Arcosa operators already show "CRH PLC" |
| Vulcan Materials Company | 194 | 50 | 8.0% | 3.3% | |
| Heidelberg Materials AG | 122 | 38 | 5.0% | 1.2% | Includes cement quarries. DR2:82: >200 aggregate sites and terminals in the U.S. and Canada (FACT[U]) |
| Rogers Group Inc | 74 | — | 1.8% | — | Largest private by own description (DR2:84; DR1:34 FACT[U]) |
| Amrize Ltd | 45 | 49 | 4.0% | 1.7% | Stone hours include cement |
| Mathy Construction | 33 | 39 | — | — | Upper Midwest |
| New Enterprise Stone & Lime | 32 | — | — | — | PA |
| Knife River Corporation | 31 | 90 | — | 1.3% | |
| Riverstone Group | 27 | — | — | — | IL/IA (FACT[U]) |
| Cemex S A | 22 | 24 | 3.4% | 1.4% | Stone hours include cement. DR2:83: ~52 U.S. aggregate quarries (FACT[U]) |
| Carmeuse Holding SA | 22 | — | 2.0% | — | **Lime**, not construction aggregate (trap T4) |
| Luck family (Luck Stone) | 22 | — | — | — | VA/NC/SC (DR1:35, 310) |
| Colas S A | 22 | 29 | — | — | |
| Summit Materials LLC / Quikrete Holdings Inc. | 15 | 42 + 16 | 1.8% (Quikrete) | 1.2% (Summit) | Same ultimate owner (QUIKRETE) |
| GCC SAB de CV | 15 | — | — | — | Cement plus aggregates (Rockies) |
| Polycor Inc | 16 | — | — | — | **Dimension stone** (trap T4) |
| Clyde Companies (CCI) | — | 40 | — | 1.2% | Utah (Geneva Rock, FACT[U]) |
| Granite Construction Inc | — | 33 | — | 1.2% | |
| Atlas Energy Solutions / Iron Oak Energy Solutions | — | (several) | — | 2.0% / 1.8% | **Frac sand** in the S&G canvass (trap T5) |
| Eagle Materials Inc | — | — | 1.7% | — | Mostly cement-quarry hours |

Other names DR1 cites (FACT[U]): **Dolese** (OK; employee-owned), **National Lime & Stone** (OH; 30+ locations; truck, rail and river), **Luck Stone** (Bull Run autonomy deployment). Many smaller controllers in MSHA are individuals or family holding companies. The twin should map these to anonymized "independent" agents rather than named personas (DESIGN).

#### 2.1.3 National concentration (DESIGN estimate)

- **Denominator.** All-uses 2025 output is 2,646 Mst (2,400 Mmt). Construction-grade is ~2,193 Mst (1,990 Mmt).
- **2025 numerators:**
  - Vulcan 226.8 Mst (shipments)
  - CRH U.S. 204.5 Mst (extraction; includes internal use)
  - MLM 198.5 Mst (shipments)
  - Arcosa ≈34 Mst
  - Knife River 32.5 Mst
  - Granite 22.8 Mst (production)
- **Shares of construction-grade tonnage:** Vulcan ≈10.3%, CRH ≈9.3%, MLM ≈9.1% (top-3 ≈ 29%). Adding Arcosa, Knife River and Granite gives ≈33%.
- **Pro forma late 2026:** CRH+Arcosa ≈239 Mst. MLM ≈222 Mst on guidance (FACT[U]), plus New Frontier for part of the year. Vulcan ≈227 Mst.
- **Cross-check against hours.** The same three firms hold **22.3%** of Stone-canvass hours and **11.8%** of S&G hours in 2025 (S20). Both denominators are diluted: Stone by cement, lime and dimension-stone hours; S&G by frac sand and very small pits.
- **HYPOTHESIS:** majors' tonnage share exceeds their hours share because large automated quarries have higher tons per hour.
  - **Test:** for majors, regress disclosed division tonnage (Vulcan's division production table, S1) on the sum of MSHA hours for their controller-mapped mines in those states.

#### 2.1.4 Ownership mapping rules (DESIGN)

- **Controller key.** Use MSHA `CURRENT_CONTROLLER_NAME` plus `CURRENT_OPERATOR_NAME` as the primary ownership key, with an override table for known lags:
  - Summit → QUIKRETE
  - Lhoist → MLM (after 2026-08-21)
  - the QUIKRETE-exchange sites → MLM (after 2026-02-23)
  - Brannan southern CO / DFW → Vulcan (after 2026-06)
  - Arcosa → CRH (already reflected)
- **Effective dates.** Keep each override in a dated ledger so backtests use **as-of ownership**.
- **One site per operation.** Map multiple MSHA IDs at one operation to one `site_id` (DR1:306).

### 2.2 Item 2: State production, unit values, top states, and metro demand

#### 2.2.1 National totals by source vintage (FACT)

| Series | 2025 crushed stone | 2025 construction S&G | Total | Value | Source |
|---|---|---|---|---|---|
| MCS 2026 (estimate, early 2026) | 1,500 Mmt; $27.0B; unit value $18.50e/mt | 870 Mmt; $12.6B; $14.50e/mt | 2,370 Mmt (2,610 Mst) | $39.6B | S14, S15, DR1:9 |
| MIS Q2-2026 (2025 by quarter, 284 / 387 / 443 / 367 Mmt stone) | 1,480 Mmt; $26.9B (**$18.18/mt = $16.49/st**) | **923 Mmt**; $13.1B (**$14.19/mt = $12.87/st**) | **2,400 Mmt** (2,646 Mst) | **$40.0B** ($16.67/mt) | S18 Tables 1, 3, 5 |
| MYB 2023 (final) | ≈1,550 Mmt (3,423 operations; 3,531 active quarries + 389 yards) | ≈967 Mmt (5,497 operations; 6,324 pits + 479 dredges + 319 yards) | ≈2,517 Mmt | n/a | S16, S17 |
| MCS unit-value trend, crushed stone | $13.26 → 14.31 → 15.86 → 17.50e → 18.50e/mt (2021 → 2025) | S&G: $10.52 → 11.35 → 12.54 → 13.90e → 14.50e/mt | | | S14, S15 |

**2026 to date (FACT, S18)**
- Q2-2026 crushed stone **413 Mmt (+6.8%)**.
- Q2-2026 S&G **261 Mmt (+4.0%)**.
- Q2-2026 total **674 Mmt (+5.7%)**.
- Q1-2026: stone 301 Mmt (+6.0%), S&G 181 Mmt (+6.5%), total 482 Mmt (+6.2%).
- 1H-2026 total ≈ +5.9%.

**Value basis (FACT, S18 footnote).** MIS dollar values are "**based on data from the 2024 Minerals Yearbook**". The quarterly values are therefore **projected** unit values, not surveyed transaction prices (trap T3).

**MCS 2026 structure (FACT, S14, S15)**
- **Crushed stone.** About 1,400 companies run 3,500 quarries and >180 yards.
  - Rock types: limestone/dolomite 70%, granite 14%, traprock 6%.
  - Uses: construction aggregate 72%, cement 17%, lime 6%.
  - Top-10 states (TX, PA, FL, MO, OH, NC, TN, GA, VA, IN) ≈56% of output.
- **Construction S&G.** About 3,400 companies run 6,500 pits and >200 yards.
  - Top-10 states (TX, CA, AZ, MN, MI, UT, WA, CO, NY, WI) ≈54% of output.

**End-use opacity (FACT, S16, S17)**
- **Crushed stone (MYB 2023):** **915 Mmt (59%)** had no end-use breakdown, and 367 Mmt (24%) was estimated.
- **S&G:** **716 Mmt (74%)** unspecified and 475 Mmt (49%) estimated.
- DR2:37 also notes that the 2025 end-use split is not in MCS.
- **DESIGN:** end-use shares in the twin must be priors with wide bands, not targets.

#### 2.2.2 State table, 2025: tonnage, value, unit value, and production per person

Source: S18 Tables 2, 4 and 6 (MIS Q2-2026; 2025 annual) and S27 (July-2025 population). Unit values = value ÷ quantity, computed by me. "Total" is construction aggregates (crushed stone + S&G). Sorted by total tonnage. Values in $ are per metric tonne.

| State | Total 2025 (Mmt) | Value ($M) | $/mt total | Stone (Mmt) | Stone $/mt | S&G (Mmt) | S&G $/mt | mt per person | st per person |
|---|---|---|---|---|---|---|---|---|---|
| Texas | 292.0 | 5,230 | 17.91 | 192.0 | 18.75 | 100.0 | 16.30 | 9.21 | 10.15 |
| California | 129.0 | 2,370 | 18.37 | 40.6 | 17.41 | 88.3 | 18.80 | 3.28 | 3.61 |
| Florida | 107.0 | 2,150 | 20.09 | 81.5 | 20.74 | 25.2 | 18.25 | 4.56 | 5.03 |
| Ohio | 102.0 | 1,590 | 15.59 | 72.3 | 16.18 | 29.5 | 13.97 | 8.57 | 9.45 |
| Missouri | 101.0 | 958 | 9.49 | 91.7 | 9.23 | 9.1 | 12.29 | 16.11 | 17.75 |
| Pennsylvania | 92.9 | 2,000 | 21.53 | 83.4 | 22.54 | 9.5 | 13.21 | 7.11 | 7.84 |
| New York | 75.4 | 1,280 | 16.98 | 43.8 | 17.19 | 31.6 | 16.71 | 3.77 | 4.16 |
| North Carolina | 71.7 | 1,890 | 26.36 | 62.7 | 28.87 | 8.9 | 9.54 | 6.40 | 7.06 |
| Michigan | 69.8 | 698 | 10.00 | 28.9 | 12.18 | 40.9 | 8.44 | 6.89 | 7.60 |
| Illinois | 69.6 | 963 | 13.84 | 50.9 | 14.46 | 18.6 | 12.20 | 5.47 | 6.03 |
| Indiana | 68.3 | 950 | 13.91 | 54.8 | 14.00 | 13.4 | 13.58 | 9.79 | 10.80 |
| Georgia | 67.8 | 1,790 | 26.40 | 59.5 | 28.40 | 8.3 | 12.11 | 6.00 | 6.61 |
| Tennessee | 67.8 | 1,680 | 24.78 | 61.6 | 24.84 | 6.2 | 23.31 | 9.27 | 10.22 |
| Arizona | 63.3 | 1,110 | 17.54 | 11.9 | 15.38 | 51.3 | 18.07 | 8.30 | 9.15 |
| Kentucky | 62.5 | 899 | 14.38 | 53.8 | 14.85 | 8.7 | 11.45 | 13.57 | 14.95 |
| Virginia | 59.8 | 1,540 | 25.75 | 52.5 | 26.86 | 7.4 | 18.07 | 6.73 | 7.42 |
| Minnesota | 58.8 | 496 | 8.44 | 9.7 | 10.96 | 49.1 | 7.94 | 10.09 | 11.12 |
| Wisconsin | 54.3 | 577 | 10.63 | 25.3 | 12.89 | 29.0 | 8.66 | 9.09 | 10.02 |
| Alabama | 53.2 | 954 | 17.93 | 40.0 | 19.12 | 13.2 | 14.32 | 10.24 | 11.29 |
| Oklahoma | 52.8 | 622 | 11.78 | 41.0 | 11.63 | 11.8 | 12.29 | 12.81 | 14.12 |
| Utah | 50.8 | 773 | 15.22 | 12.1 | 12.73 | 38.6 | 16.04 | 14.35 | 15.82 |
| Colorado | 45.7 | 661 | 14.46 | 12.3 | 13.25 | 33.3 | 14.95 | 7.60 | 8.38 |
| South Carolina | 45.6 | 1,010 | 22.15 | 34.1 | 25.72 | 11.6 | 11.38 | 8.19 | 9.02 |
| Washington | 43.4 | 698 | 16.08 | 13.5 | 16.96 | 29.9 | 15.69 | 5.42 | 5.98 |
| Iowa | 43.2 | 449 | 10.39 | 30.9 | 10.13 | 12.3 | 11.14 | 13.34 | 14.70 |
| Arkansas | 40.4 | 536 | 13.27 | 32.6 | 13.25 | 7.7 | 13.57 | 12.97 | 14.30 |
| Nevada | 36.8 | 419 | 11.39 | 10.0 | 13.90 | 26.8 | 10.45 | 11.21 | 12.36 |
| Oregon | 33.9 | 526 | 15.52 | 22.8 | 14.65 | 11.1 | 17.30 | 7.93 | 8.74 |
| Maryland | 31.3 | 553 | 17.67 | 24.8 | 16.85 | 6.5 | 20.74 | 5.00 | 5.51 |
| New Jersey | 28.2 | 535 | 18.97 | 17.1 | 23.04 | 11.1 | 12.70 | 2.95 | 3.26 |
| Massachusetts | 21.0 | 414 | 19.71 | 10.8 | 22.22 | 10.2 | 17.06 | 2.94 | 3.24 |
| Hawaii | 6.4 | 186 | **29.02** | n/a | n/a | 0.6 | 43.46 | 4.47 | 4.93 |
| Mississippi | 11.8 | 211 | 17.88 | 2.2 | **49.54** | 9.7 | 10.78 | 3.99 | 4.40 |

**Withheld states (FACT, S18):** Delaware, Louisiana and Nebraska are "W" (withheld). Louisiana has **0** crushed-stone quarries and 9 yards in MYB 2023 (S16).

**Top-state ordering 2025 (FACT, S18)**
- **Crushed stone:** TX 192.0, MO 91.7, PA 83.4, FL 81.5, OH 72.3, NC 62.7, TN 61.6, GA 59.5, IN 54.8, KY 53.8, VA 52.5, IL 50.9 Mmt. MIS puts MO above PA; MCS listed PA second.
- **S&G:** TX 100.0, CA 88.3, AZ 51.3, MN 49.1, MI 40.9, UT 38.6, CO 33.3, NY 31.6, WA 29.9, OH 29.5, WI 29.0, NV 26.8 Mmt.

**Texas as a calibration check.** Texas is **12.2%** of national tonnage (S18). Its Stone-canvass hours share is **12.4%**, a close match. Its S&G hours share is **18.3%** against an S&G tonnage share of **10.8%**.
- **HYPOTHESIS:** the gap is Permian frac sand in the S&G canvass.
- **Test:** drop Atlas/Iron Oak and other industrial-sand controllers and SIC 1446, then recompute.

**MYB 2023 unit values for comparison (FACT, S16; $/mt crushed stone):** GA 24.76, NC 24.01, VA 22.21, MS 41.29, MO 8.87, TX 16.13, FL 17.87. The ranking is stable from 2023 to 2025, and the Southeast premium widened.

#### 2.2.3 Seasonality (FACT, S18; 2025 quarters)

| Series | Q1 | Q2 | Q3 | Q4 | Q1 share |
|---|---|---|---|---|---|
| U.S. crushed stone (Mmt) | 284 | 387 | 443 | 367 | 19.2% |
| U.S. S&G (Mmt) | 170 | 251 | 279 | 224 | 18.4% |
| Minnesota S&G (kt) | 1,810 | 10,800 | 22,500 | 14,100 | **3.7%** (Q3 45.8%) |
| Michigan S&G (kt) | 2,910 | 14,500 | 15,500 | 8,040 | 7.1% |
| Maine total (kt) | 615 | 4,690 | 6,870 | 4,060 | 3.8% |
| Texas S&G (kt) | 22,500 | 24,900 | 28,300 | 24,600 | 22.5% |
| Florida crushed stone (kt) | 21,600 | 19,600 | 20,400 | 19,900 | **26.5%** |
| MSHA Stone operator hours (M h; S20) | 34.26 | 38.13 | 37.99 | 36.23 | 23.4% |
| MSHA S&G operator hours (M h; S20) | 14.24 | 17.93 | 18.18 | 16.42 | 21.3% |

**DESIGN.** Seasonality should be a state-level (or climate-zone) production-window parameter: frost laws, plant shutdowns, asphalt season. National monthly demand curves would mis-time the North by a quarter.

#### 2.2.4 Top metro demand centers

**Statewide demand (FACT, S27; Vintage 2025, July-2025 population)**
- TX 31.71M; FL 23.46M; NY 20.00M; PA 13.06M; IL 12.72M; OH 11.90M; GA 11.30M; NC 11.20M; NJ 9.55M; VA 8.88M; WA 8.00M; AZ 7.62M; TN 7.32M; MA 7.15M; CO 6.01M.
- Fastest 2020→2025 absolute growth among the large states: TX (+2.47M), FL (+1.87M), NC (+0.75M), GA (+0.57M), AZ (+0.44M).
- Note that CA is flat: 39.53M (2020) → 39.36M (2025).

**Metros (FACT[U]; populations not verified here).** The largest aggregates demand centers by population and growth are:
- NYC–NJ; LA–Inland Empire; Chicago; DFW; Houston; Washington–NoVA–Baltimore; Philadelphia; Atlanta; Miami–South Florida; Phoenix; Boston; SF Bay Area; Seattle; Minneapolis–St Paul; San Diego; Tampa; Denver; Charlotte; Austin–San Antonio; Orlando; Nashville; Raleigh.
- **OPEN / DESIGN:** ingest the Census CBSA Vintage-2025 file (`cbsa-est2025-alldata`) and county permits (Census BPS) as the twin's demand base. Every metro demand number in the twin should come from that ingest, not from this list.

### 2.3 Item 3: The long-haul system

#### 2.3.1 Mode split and capacity equivalents (FACT, S1)

- **Vulcan 2025 shipments by mode:**
  - **~80%** directly from the producing site to the customer by truck
  - **~15%** to a rail- or water-served distribution yard first, then by truck
  - **<5%** directly to the customer by rail or water (also DR1:19)
- Vulcan's logistics team handles nearly half of shipments. The downstream delivery radius is ~20–25 miles.
- **Capacity equivalents:** a truck carries **20–25 st**. A railcar equals **4–5 truckloads** (≈90–125 st). A barge equals **65 truckloads** (≈1,300–1,600 st). An ocean vessel (Panamax self-unloader) equals **2,500 truckloads** (≈50,000–62,500 st). The st conversions are my arithmetic (DESIGN).
- **Unit train (FACT, S21 2014-15959):** 75–100 cars (≈7,000–12,500 st at 90–125 st/car, DESIGN arithmetic).

#### 2.3.2 Rail

| Evidence | What it shows | Label |
|---|---|---|
| DOJ MLM/TXI CIS (FR 2014-15959; D.D.C. 1:14-cv-01079; $2.7B deal; Texas AG co-plaintiff) | The Dallas-area market for **TxDOT-qualified aggregate** included rail-fed supply. Quarries ship **100–200 miles** to rail yards able to unload **75–100-car unit trains**. Remedy: divest MLM's **North Troy quarry (Mill Creek, OK)** and the **Dallas and Frisco rail yards**. The CIS also names a competitor quarry at **Bridgeport, TX** | FACT (S21) |
| MLM 10-K MD&A p.44 | "The Company's rail network primarily serves its Texas, Southeast and Gulf Coast markets". 89 aggregates yards. Railcars are partly leased. Rail risks: congestion, crews, locomotives, weather, contract negotiation | FACT (S4) |
| Vulcan Brannan (2026-06-08) | Rail-connected Lamar, CO quarry plus a new DFW distribution yard. **HYPOTHESIS:** Lamar → DFW rail flows (~400+ rail miles) will be a new long-haul lane. **Test:** watch Vulcan's 2026 10-K yard list and STB waybill flows (OPEN) | FACT (S13) / HYPOTHESIS |
| Arcosa | TX ≈35% of segment revenue; production sites have "adequate road and/or railroad access" | FACT (S9) |
| AAR weekly carloads, "crushed stone, sand & gravel" | Not fetched (the AAR landing page had no numbers) | OPEN |
| STB Carload Waybill Sample (public use file) | Would give O–D lane volumes and revenue per ton-mile for STCC 14 (nonmetallic minerals) | OPEN (proxy) |

#### 2.3.3 Inland water: rivers, Great Lakes, Hudson, Chesapeake

**Great Lakes (FACT, S29)**
- LCA reports **2.95 M tons** of U.S.-flag limestone in Oct-2026, down **7.8% YoY** and **17.3%** below the 5-year October average.
- **YTD 18.8 M tons, −17.7% YoY, −22.4%** below the 5-year average.
- A tabular PDF by loading port (`lime1026.pdf`) was not parsed (OPEN). Michigan loading ports such as Calcite, Stoneport, Port Inland, Cedarville and Drummond Island, and Ohio's Marblehead, are FACT[U].
- LCA says the U.S.-flag fleet moves ">90 million tons of cargo annually" (all dry bulk).
- **DESIGN:** model a Great Lakes limestone lane set with a **seasonal closure** (Soo Locks winter closure, FACT[U]) and an exogenous steel and cement demand share. Limestone moves for flux and cement too.

**Hudson / NYC (FACT[U] / FACT)**
- DR1:316 cites CRH/Tilcon barge deliveries for NYC's East River Park (FACT[U]).
- Arcosa's Stavola (five hard-rock quarries, 12 asphalt plants, three recycled-aggregate sites serving the NY/NJ metro; DR2:196) is now CRH. The NJ HMA consent decree is FACT (S22).

**Chesapeake / Hampton Roads (FACT, S21 07-5902)**
- In Vulcan/Florida Rock, DOJ defined a **South Hampton Roads** coarse-aggregate market.
- The remedy included **Florida Rock's barge-fed Chesapeake, VA yard** and a **Richmond-area quarry**.
- South Hampton Roads has no local hard-rock quarry, so supply arrives by barge and rail (FACT[U] for the geology).

**Lower Mississippi / Gulf (FACT, S16 for LA; FACT[U] for river sources)**
- Louisiana has 0 crushed-stone quarries and 9 yards.
- Supply arrives by barge from Ohio and upper-Mississippi river quarries (e.g., KY, IL, MO), by rail from AR, OK and TX, and by ship.
- Vulcan's Southwest division includes LA and MS (S1).

**Ohio River (FACT[U], DR1:324)**
- National Lime & Stone uses an Ohio River distribution site near New Martinsville, WV, and rail yards in Cambridge, OH and Pittsburgh.

**USACE Waterborne Commerce tonnage for limestone and S&G (commodity codes 41xx)** was not fetched (OPEN). It is the right source for barge lanes.

#### 2.3.4 Ocean imports

| Source system | Owner | Destination | Status (2026-11) | Label |
|---|---|---|---|---|
| **Orca quarry (Vancouver Island, BC)**, Polaris partnership | **Vulcan 88% / 'Namgis First Nation 12%** | CA and HI, via a **CSL Americas** shipping contract | Operating. Vulcan's Western division includes BC | FACT (S1) |
| **Freeport, Grand Bahama** | Vulcan (South division) | FL and Gulf (FACT[U]) | Operating. Vulcan employs 1 person in the Bahamas | FACT (S1) |
| **Calica (Quintana Roo, Mexico)** | Vulcan (International division; 407.6 Mst reserves remain booked) | Historically the Gulf Coast and FL (FACT[U]) | **Offline.** NAFTA tribunal (July 2026): Mexico violated NAFTA, negligible damages, ancillary claim outside jurisdiction. New **ICSID claim under the Netherlands–Mexico BIT** filed Oct-2026. International division production was 0.2 Mst in 2025 | FACT (S3, S1) |
| **Puerto Cortés, Honduras** | Vulcan (International; 63.3 Mst reserves; 32 employees) | Gulf (FACT[U]) | Small | FACT (S1) |
| **Bahamas** | Martin Marietta | East and Gulf coasts | **Take-or-pay contract of affreightment expires 2026**. Minimum requirements met in 2025 | FACT (S4 p.44) |
| **Nova Scotia** (Auld's Cove, FACT[U]) | Martin Marietta | East and Gulf coasts | **Contract of affreightment expires 2027**. $41M of PP&E is in the Bahamas and Canada combined | FACT (S4) |
| **Vancouver, BC** | Martin Marietta (from the QUIKRETE exchange, 2026-02-23) | BC local plus Pacific Northwest (FACT[U]) | New 2026 | FACT (S5) |

**USGS import totals (FACT, S14, S15)**
- **Crushed stone imports: ~10 Mmt in 2025.** 2021–24 shares: Canada 42%, Mexico 23%, Bahamas 15%, Honduras 15%. That is about 0.7% of U.S. crushed-stone output.
- **Construction S&G imports: ~4 Mmt**, 90% from Canada. MYB 2023 shows 4,170 kt of S&G from Canada (S17).
- **HYPOTHESIS:** Mexico's 23% share in 2021–24 is dominated by pre-May-2022 Calica volumes. Post-2022 Mexican imports should be markedly lower.
  - **Test:** pull the USGS MYB import-by-country tables for 2022–2024, or Census USA Trade HS 2517.10 by district and country.

#### 2.3.5 Deficit markets (FACT-derived screen; DESIGN for use)

**Screen:**
1. 2025 production per person < 4.6 mt, **or**
2. crushed-stone unit value > $25/mt, **or**
3. documented long-haul supply.

| Market | Indicator | Supply mode | Label |
|---|---|---|---|
| Southern California / LA basin | CA 3.28 mt/person; S&G $18.80/mt; Vulcan's #1 revenue state; BC rock imported | Truck from Inland Empire and desert S&G; ocean from BC | FACT (S18, S1) / FACT[U] (pit depletion) |
| SF Bay Area | Same CA statistics | Ocean (BC), barge, truck | FACT[U] |
| NYC / Long Island | NY 3.77 mt/person; NJ 2.95 | Hudson barge, rail, NJ traprock by truck | FACT (S18) / FACT[U] |
| Boston / eastern New England | MA 2.94 mt/person; New England 4.95 | Truck; some ocean (Nova Scotia, FACT[U]) | FACT (S18) |
| South Hampton Roads | DOJ-defined market | Barge and rail yards | FACT (S21) |
| South Florida / Gulf Florida | FL 4.56 mt/person; stone $20.74/mt | Lake Belt local limestone; imports from Bahamas and Mexico | FACT (S18) / FACT[U] |
| Louisiana / New Orleans / Baton Rouge | 0 quarries; LA data withheld | Barge, rail, ship | FACT (S16) |
| Mississippi Gulf Coast | MS stone $49.54/mt on 2.18 Mmt; 3.99 mt/person | Barge, rail, imports | FACT (S18) |
| Houston / Upper Texas Coast | No local hard rock (FACT[U]); TX stone $18.75/mt | Rail from Central TX and OK; ships | FACT[U] |
| Hawaii | $29.02/mt all aggregates; 4.47 mt/person | Local basalt plus BC imports via Vulcan's CSL contract | FACT (S18, S1) |
| Memphis / Mid-South | Low local hard rock (FACT[U]) | River barge and rail | FACT[U] |

### 2.4 Item 4: DOJ/FTC merger cases and the local markets they defined

All rows are FACT from Federal Register full texts (S21) and S22. Buyers are listed where the text names them; otherwise OPEN.

| # | Case (year) | FR doc / court / docket | Deal size | Product market(s) | Geographic market(s) | Remedy (divested assets → buyer) | Lesson for the twin |
|---|---|---|---|---|---|---|---|
| 1 | **Vulcan / Florida Rock** (2007) | 07-5902; D.D.C. 1:07-cv-02044 | $4.6B | Coarse aggregate (DOT-spec) | **Atlanta** (county-set submarkets: NW, W, SW, S, SE Atlanta), **Chattanooga**, **South Hampton Roads** | Florida Rock quarries in NW, W and SW Atlanta, Chattanooga and Richmond VA; Florida Rock's barge-fed Chesapeake yard; Vulcan's South Atlanta quarry and its SE Atlanta development quarry → buyer OPEN | Metro markets split into **quadrant submarkets**. Undeveloped (development) quarries count as competitive assets. Barge yards are market participants |
| 2 | **Cemex / Rinker** (2007) | 07-2856; D.D.C. 1:07-cv-00640 | n/a here | Aggregate; ready-mix; concrete block | **Tucson** (aggregate); FL and AZ (ready-mix, block) | Tucson aggregate plants → OPEN | Desert S&G metro with few sources |
| 3 | **MLM / Texas Industries** (2014) | 2014-15959; D.D.C. 1:14-cv-01079; with the Texas AG | ~$2.7B | **TxDOT-qualified aggregate** | Dallas-area counties; rail-fed | **North Troy quarry (Mill Creek, OK)** plus **Dallas and Frisco rail yards** → OPEN | **Out-of-state quarry plus rail yards are in the metro market**. 100–200-mile rail hauls; 75–100-car unit trains; competitor quarry at Bridgeport TX |
| 4 | **Vulcan / Aggregates USA** (2017–18) | 2018-00578; D.D.C. 1:17-cv-02761 | ~$900M | Coarse aggregate (DOT-qualified) | **Knoxville**, **Tri-Cities TN**, **Abingdon VA** | All Aggregates USA sites in those areas → **Blue Water Industries** | PE-backed buyer creates a new regional. Appalachian valley geography |
| 5 | **MLM / Bluegrass Materials** (2018) | 2018-09458; D.D.C. 1:18-cv-00973; with the Maryland AG | $1.625B | **DOT-qualified aggregate** | **Forsyth and north Fulton counties, GA**; **Washington County, MD** | **Forsyth quarry lease (Suwanee, GA)**; **Beaver Creek quarry (Hagerstown, MD)** → OPEN | The parties were "**two of only three**" qualified sources. Markets are **one or two counties** |
| 6 | **CRH (Oldcastle) / Pounding Mill** (2018) | 2018-14192 | n/a here | **WVDOT-qualified aggregate** and **asphalt concrete** | **Wyoming, Raleigh, Mercer and Summers counties, WV** | **Pounding Mill quarry (Rocky Gap, VA)** → **Salem Stone** | Combined share >80%. **Vertical theory**: control of aggregate harms an independent asphalt rival. Supply crosses state lines (a VA quarry serves WV counties) |
| 7 | **FTC: CRH / Ash Grove** (2018) | FTC notice 2018-13190 | n/a here | Construction S&G; crushed limestone; cement | **Omaha / Council Bluffs** (S&G); **Johnson County, KS** (crushed limestone); Montana (cement) | Omaha S&G → **Martin Marietta**; Olathe and Louisburg quarries plus asphalt plants → **Summit** (now QUIKRETE); Trident cement → **GCC** | The FTC acts on cement/aggregate combinations. Buyers are other majors |
| 8 | **FTC: Holcim / Lafarge** (2015) | 2015-11724 | n/a here | Cement, slag | Multiple | Cement and slag plants and terminals | Cement-only. Shows the cement-terminal market (a twin adjacency) |
| 9 | **MLM / American Aggregates** (1997) | 97-14933 | n/a here | Aggregate | **Marion County (Indianapolis), IN** | **Harding Street quarry (Indianapolis)** → OPEN | A single-county market |
| 10 | **Oldcastle (CRH) / Tilcon** (1996) | 96-24002; D. Conn. 396-CV-01749 | n/a here | Aggregate; **hot-mix asphalt** | **Hartford, CT** area | **East Granby quarry** plus asphalt plants → OPEN | The vertical aggregate→HMA chain. Old, but structural |
| 11 | **Taiheiyo (CalPortland) / Vulcan CA ready-mix** (2026) | 2026-11658 (2026-06-11); D.D.C.; DOJ PR 2026-05-21; plus a CA AG settlement | $712M | **Ready-mix concrete** | **San Diego County** | **3 ready-mix plants → Holliday Rock**; CA AG requires hiring ≥90% of the employees | **90-minute delivery window, often ~30 minutes driving**. Ready-mix markets are smaller than aggregates markets |
| 12 | **CRH (APAC-Tennessee) / Standard** (2026) | 2026-16850; docket 2:26-cv-03012 | ≥$133.9M | **TDOT-approved hot-mix asphalt** | **Shelby County (Memphis), TN** | **Tuggle Road and Millington HMA plants → Dunn Investment** | 2026 enforcement targets **asphalt plants**, not quarries |
| 13 | **NJ AG v. CRH / Arcosa** (2026) | D.N.J. 2:26-cv-13625, filed 2026-10-20 (S22) | ~$8.5B (whole deal) | Hot-mix asphalt | Central New Jersey (the plant locations) | **5 HMA plants**: Flemington, South River, Hillsborough, Howell, Pennington → an Acquirer approved by the AG | Federal DOJ referred the matter to the state (FACT[U]); **a state AG as a separate enforcer** |

**Cross-case regularities (FACT-derived; DESIGN for use)**
1. **Product market = specification-qualified material.** Cases 1, 3, 4, 5 and 6 define the product as DOT-qualified coarse aggregate, not "rock". The twin must carry an **`approved_sources[state DOT]` attribute per site and product**. Source approval is a barrier (DR2:118, FACT[U]).
2. **Geographic market = county sets around a metro, or a rural county cluster.** These are drawn from **customer locations**, not producer locations. Delivered-cost geometry decides membership. Out-of-state quarries count when rail-fed (Case 3) or close to the line (Case 6).
3. **Remedies divest named physical nodes:** quarries, development quarries, rail yards, barge yards and HMA plants. Buyers are regionals or PE platforms (Blue Water, Salem Stone, Holliday Rock, Dunn Investment) or other majors (MLM, Summit, GCC).
4. **The 2026 shift is downstream.** Two DOJ cases and one state case are about HMA and ready-mix. A 2026-faithful gym must model **ready-mix (90-minute window)** and **HMA (TDOT/NJDOT-approved)** competition, not just quarries.
5. **No HHIs were extracted.** CIS texts typically state that entry is unlikely to be timely or sufficient because of permitting and reserve scarcity (FACT[U]; the exact wording is not extracted). **OPEN:** extract each CIS's entry paragraph and any share figures.

**DESIGN (regulator agent).** On any acquisition, the gym computes the following for each affected **county-set market**, defined as the customer counties within the delivered-cost isochrone of the merging sites:
- the qualified-capacity share,
- the number of independent qualified sources, and
- the post-merger delivered-cost-weighted HHI.

**TARGET.** Replaying cases 1, 3, 4, 5 and 6 on their deal-year footprints should flag **every** DOJ-named market. It should also flag ≤2 spurious markets per case.

### 2.5 Item 5: Anchors for price, cost and freight

#### 2.5.1 Price anchors

**A. USGS unit values (FACT, S14, S15, S18)**
- **National, 2025:**
  - crushed stone $18.18/mt ($16.49/st) per MIS, or $18.50e/mt per MCS;
  - construction S&G $14.19/mt ($12.87/st) per MIS, or $14.50e/mt per MCS.
- **Trend 2021→2025 (MCS):** crushed stone +39.5%; S&G +37.8%.
- **State 2025:** see §2.2.2 (range $7.61–$49.54/mt crushed stone).
- **Basis:** f.o.b. plant, all customers including captive use. MIS values are projected from MYB 2024 unit values.

**B. Company ASPs (FACT; short tons)**

| Company / basis | 2023 | 2024 | 2025 | Q3-2026 | Source |
|---|---|---|---|---|---|
| Vulcan, freight-adjusted ASP | $19.02 | $21.08 | $21.98 (+4.3%) | **$22.84** (+4%) | S1, S2 |
| Vulcan, cash gross profit per st | n/a | n/a | $11.33 | $11.95 | S1, S2 |
| Vulcan, implied freight-adjusted cash cost per st (ASP − cash GP) | n/a | n/a | $10.65 | **$10.89** (reported) | S1, S2 (DESIGN arithmetic for 2025) |
| MLM, reported ASP | n/a | n/a | pricing +6.9% | **$22.41** (−3.6%) | S4, S5 |
| MLM, organic ASP | n/a | n/a | n/a | **$23.48** (+1.0%; +2.7% mix-adjusted) | S5 |
| Knife River ASP *including freight* | n/a | n/a | stone $21.55; S&G $14.39 | n/a | S8 |

**MLM 2024 ex-freight ASPs used in its reserve tests (FACT, S4 Item 2)**

| Division | Crushed stone ($/st) | S&G ($/st) |
|---|---|---|
| East | 21.79 | 12.72 |
| Central | 20.13 | 14.15 |
| Southwest | 15.70 | 18.74 |
| West | 17.22 | 20.70 |

Two points stand out:
- **Southwest and West S&G is priced above crushed stone.** This is the desert/western S&G scarcity signal.
- **East crushed stone is the highest-priced product.**

**Reserve-test price ranges (FACT)**
- Vulcan: **$14.30–$28.10/st** (S1).
- Granite: **$5–$40/st** (S11).

These are the empirical bounds on site-level ex-plant prices in the twin (DESIGN: clamp priors to roughly $5–$45/st).

**Downstream price anchors (FACT, S2; Q3-2026)**
- Vulcan asphalt: **$85.49/st**.
- Vulcan ready-mix: **$192.21/yd³**.

**C. BLS PPI series (FACT, S23; values are index levels; Oct-2026 values are preliminary "P"; 12-month averages computed by me)**

| Series ID | Title (BLS) | Oct-2026 | YoY | 2024 avg | 2025 avg | 2025 vs 2024 |
|---|---|---|---|---|---|---|
| **WPU1321** | Construction sand, gravel and crushed stone (commodity) | **562.372** | **+6.1%** | 492.5 | 526.8 | +7.0% |
| PCU212312212312 | Crushed and broken limestone mining and quarrying (industry) | 527.386 | +5.5% | 465.3 | 497.0 | +6.8% |
| PCU212312212312P | the same, primary products | 537.928 | +5.7% | 473.2 | 506.3 | +7.0% |
| PCU212321212321 | Construction sand and gravel mining (industry) | 612.406 | +7.5% | 536.7 | 565.5 | +5.4% |
| PCU327320327320 | Ready-mix concrete manufacturing | 402.369 | +2.4% | 390.9 | 394.2 | +0.8% |
| PCU324121324121 | Asphalt paving mixture and block manufacturing | 448.167 | +7.8% | 412.4 | 426.8 | +3.5% |
| WPU132 | Concrete ingredients and related products (title FACT[U]) | 479.057 | +4.4% | 433.1 | 457.0 | +5.5% |
| PCU212313212313, PCU212319212319 | (granite; other crushed stone) | **the API returned "Series does not exist"** | | | | |

- Index base periods were not retrieved (OPEN). Use these series as **growth-rate** targets only.
- **HYPOTHESIS:** PPI WPU1321 tracks majors' **mix-adjusted** ASP growth within ±2 pp per year, because PPI is a fixed-basket, same-customer index.
  - Evidence so far: 2025 PPI +7.0% vs MLM pricing +6.9% and Vulcan FA ASP +4.3%. Q3-2026 PPI ≈ +6% vs Vulcan +5% mix-adjusted and MLM organic +2.7% mix-adjusted.
  - **Test:** a quarterly series 2015–2026 of PPI vs Vulcan and MLM mix-adjusted ASP.

#### 2.5.2 Cost anchors

**Diesel: EIA weekly retail on-highway diesel, all types, $/gal including taxes (FACT, S24)**

| Area | 2026-10-19 | 2026-10-26 | 2026-11-23 |
|---|---|---|---|
| U.S. | 6.276 | **6.352** | **5.695** |
| East Coast (PADD 1) | 5.984 | 6.079 | 5.619 |
| New England (1A) | 6.470 | 6.421 | 6.064 |
| Central Atlantic (1B) | 6.508 | 6.496 | 6.146 |
| Lower Atlantic (1C) | 5.740 | 5.890 | 5.378 |
| Midwest (PADD 2) | 6.352 | 6.480 | 5.671 |
| Gulf Coast (PADD 3) | 5.903 | 5.951 | **5.294** |
| Rocky Mountain (PADD 4) | 6.422 | 6.521 | 5.772 |
| West Coast (PADD 5) | 7.394 | 7.329 | 6.709 |
| West Coast excluding CA | 6.659 | 6.614 | 6.079 |
| California | 8.242 | 8.155 | **7.436** |

**History (FACT, S24)**
- **Annual U.S. averages:** 2020 $2.551; 2021 $3.287; 2022 $4.989; 2023 $4.214; 2024 $3.760; **2025 $3.660**.
- **2026 monthly:** May $5.600; Jun $5.024; Jul $4.955; Aug $5.462; **Sep $6.291**; Oct $6.252.

**DESIGN notes**
- Quarry mobile equipment burns **off-road (dyed) diesel**, which is free of road-use excise taxes. Model:

  `off-road price = on-road PADD price − federal and state on-road excise`

  The federal rate is 24.4¢/gal (FACT[U]); state rates come from a table (OPEN).
- Haul trucks pay the on-road price.
- **HYPOTHESIS (diesel intensity):** Vulcan's Q3-2026 cost growth implies about **0.2 gal of diesel per st** shipped, net of any pass-through:
  - Diesel added ~4 pp of a 7% increase in freight-adjusted cash cost, on a ~$10.18/st base. That is ≈$0.41/st.
  - Retail diesel rose from ~$3.7 (Q3-2025, FACT[U]) to $5.57 (Jul–Sep 2026 average). That is ≈$1.87/gal.
  - **Test:** the EIA monthly 2025 series, plus any gallons disclosure in the Vulcan, MLM or Knife River 10-Ks. Compare with engineering priors of 0.1–0.3 gal/t (FACT[U]).

**Electricity: industrial ¢/kWh, Sep-2026 vs Sep-2025 (FACT, S25, Table 5.6.A)**

| State | Sep-2026 | Sep-2025 | State | Sep-2026 | Sep-2025 |
|---|---|---|---|---|---|
| **U.S. total** | **9.52** | 8.90 | Georgia | 8.81 | 7.53 |
| Tennessee | **6.81** | 6.57 | Virginia | 9.86 | 9.73 |
| Texas | 6.99 | 6.56 | Colorado | 10.04 | 9.20 |
| Arizona | 7.95 | 8.18 | Ohio | 10.19 | 8.63 |
| North Carolina | 8.45 | 7.89 | Missouri | 10.21 | 9.34 |
| Florida | 9.18 | 9.14 | Pennsylvania | 10.31 | 9.09 |
| California | **24.17** | 24.65 | | | |

**DESIGN.** Fixed crushing, screening and conveying power is roughly **1–3 kWh per mt** (FACT[U]; engineering prior). At the U.S. average of 9.52¢ that is ≈$0.10–0.29/mt; in CA ≈$0.24–0.73/mt. Electricity is a small line except in California. Model it as state-level industrial tariffs plus a demand-charge term (OPEN).

**Labor: QCEW 2025 annual averages, private ownership (FACT, S26)**

| NAICS | Description | Establishments | Employment | Average annual pay |
|---|---|---|---|---|
| 2123 | Nonmetallic mineral mining and quarrying (all) | 6,190 | **103,242** | $88,990 |
| 212312 | Crushed and broken limestone | 1,156 | 23,725 | $85,513 |
| 212313 | Crushed and broken granite | 312 | 6,411 | $90,676 |
| 212319 | Other crushed and broken stone | 512 | 7,844 | $91,738 |
| 212321 | Construction sand and gravel | 2,694 | **32,072** | $87,720 |

**State examples (FACT, S26)**
- **212321:** TX 234 establishments / 4,021 jobs / $86,414; **CA 122 / 2,031 / $118,999**; FL 118 / 764 / $77,675; CO 74 / 916 / $84,749; AZ 45 / 583 / $79,326.
- **212312:** PA 88 / 2,102 / $86,546; TX 58 / 1,643 / $90,311; MO 141 / 2,332 / $82,812; TN 81 / 1,501 / $83,906; FL 32 / 979 / $99,588.
- **212313:** GA 68 / 1,691 / $92,354; NC 74 / 1,434 / $89,204; VA 41 / 895 / $97,521.
- Some cells are suppressed. For example, NAICS 2123 is suppressed ("N") in GA and PA.

**Derived (DESIGN)**
- The crushed-stone NAICS (212312 + 212313 + 212319) plus 212321 total **~70,050 jobs** and a wage bill of ≈**$6.14B**. That is ≈**$2.56/mt** of 2025 construction-aggregate output (wages only, before benefits).
- The MSHA hours route gives a higher figure. Stone + S&G operator hours were 213.4 M in 2025 (S20); at ~$42/h (≈$88,990 ÷ ~2,100 h) that is ≈$9.0B, or ≈$3.7/mt. MSHA hours include cement, lime and frac-sand operations, and plant-site hours.
- **Prior:** labor is **$2.5–$4.5/mt**, which is **15–25% of the ex-plant value** of $16.67/mt.
- **Trap T8.** QCEW classifies establishments by primary activity. Quarries inside integrated firms can be coded to NAICS 3273 or 2373, so QCEW employment under-counts quarry labor.

**Operator-hour productivity (DESIGN arithmetic; S18 ÷ S20)**
- 2025 crushed stone: 1,480 Mmt ÷ 146.6 M Stone-canvass operator hours ≈ **10.1 mt/h**.
- S&G: 923 Mmt ÷ 66.8 M hours ≈ **13.8 mt/h**.
- Contractor hours are excluded (MSHA reports them separately; not pulled).
- These ratios are biased by canvass contamination (traps T4 and T5).
- They are the **seed for hours→capacity mapping** in §2.7 and must be re-fit per state against MIS totals.

**Cost structure (FACT, S4 MD&A).** MLM lists aggregates cost-of-revenue components in this order:
1. labor and benefits
2. DD&A
3. internal freight
4. repairs and maintenance
5. external freight
6. supplies
7. energy
8. contract services

Together these are **86%** of aggregates cost of revenues in 2025.

DR2:180 lists the same cash categories plus explosives, wear steel and tires (FACT[U]).

#### 2.5.3 Freight anchors

**Vulcan billed freight (FACT, S1, S2).** Freight and delivery revenue was:
- **$1,215.2M in 2025** on 226.8 Mst = **$5.36/st across all tons**;
- **$364.8M in Q3-2026** on 62.7 Mst = **$5.82/st**;
- **$1,013.4M YTD-2026** on 172.6 Mst = **$5.87/st**.

Segment sales were $6,297.2M, which is freight-adjusted revenue $4,985.4M + freight and delivery $1,215.2M + other $96.6M. **Freight is ~19% of segment sales** and **~24% on top of freight-adjusted revenue**.

**HYPOTHESIS.** About half of Vulcan tons are delivered (its logistics team "handles nearly half"). If so, billed freight is **≈$11–12/st per delivered ton**, about 50% of the FOB price.
- **Test:** compare this with the ton-mile prior below at a 20–25-mile mean haul. The two disagree, which suggests that rail and water freight on yard-served tons (~15% of tons) carries a large share of freight revenue. Decompose using the yard-served share.

**Truck (FACT, S28; DESIGN derivation)**
- ATRI 2026 Update (2025 data): average all-in **$2.336 per mile**, +3.4%, a record. Excluding fuel: **$1.854 per mile**, +4.2%.
- Implied fuel ≈ $0.482/mi at the 2025 average diesel price of $3.66/gal (≈7.6 mpg, DESIGN).
- ATRI's per-hour cost and line items are behind a download form (OPEN).
- **DESIGN, $ per ton-mile:** 25-st payload, empty backhaul.

  `cost per ton-mile (one-way) = 2 × $2.336 ÷ 25 ≈ $0.187`

- **Repriced to late-2026 diesel:** fuel/mi × (5.7–6.3 ÷ 3.66) gives ≈$0.75–0.83/mi, so total ≈$2.60–2.68/mi and **≈$0.21 per ton-mile**.
- This is consistent with DR2:144 (**$0.15–$0.25 per ton-mile one-way**, FACT[U]).
- **Caveat.** ATRI is for-hire truckload, long-haul and line-haul dominated. Aggregate dump-truck work is **time-dominated**: queueing, loading, scaling, dumping and urban congestion.
- **DESIGN, cost per trip:**

  `cost per trip = c_hour × (load + queue + unload + 2 × distance ÷ speed) + c_mile × 2 × distance`

  Priors: c_hour ≈ $1.854/mi × ~35 mph ≈ **$65/h** excluding fuel (HYPOTHESIS), and c_mile = fuel + tires ≈ $0.55–0.85/mi.
  - **Test:** calibrate against state DOT haul-rate schedules or Davis-Bacon truck-driver rates plus equipment-rental schedules (Caltrans Equipment Rental Rates; USACE EP 1110-1-8; FACT[U]/OPEN). Also against Vulcan's $5.36/st average billed freight.
- **Rule-of-thumb check (FACT[U], DR2:144):** a $4/st FOB advantage disappears over ~16–27 extra one-way miles at $0.15–0.25/ton-mile. This sets the **truck-shed half-width** that the twin's market geometry must reproduce.

**Rail (OPEN, with priors)**
- No public aggregate tariff was fetched.
- **HYPOTHESIS:** unit-train aggregate moves at **$0.03–$0.08 per ton-mile** plus terminal handling of **$1–3/st** at each end.
  - **Test:** the STB Public Use Waybill Sample, STCC 14 (crushed stone), revenue per ton-mile by distance band.
  - TXI evidence: 100–200-mile hauls are economic into DFW (S21).
- MLM notes that railcar leases and limited rail providers "can adversely affect lease rates … and ultimately the freight rates" (S4).

**Barge (OPEN, with priors)**
- **HYPOTHESIS:** **$0.01–$0.03 per ton-mile** on the inland system, plus fleeting and terminal costs.
  - **Test:** USDA AMS Grain Transportation Report barge-rate indices (a proxy) and USACE WCSC lanes.

**Ocean (OPEN, with priors)**
- **HYPOTHESIS:** BC→California delivered freight is **$8–15/st**, so landed rock is roughly the destination's local crushed-stone price.
  - **Test:** Census USA Trade HS 2517.10 imports by customs district, comparing CIF and customs value per tonne (Los Angeles, San Francisco, Tampa, New Orleans, Honolulu).
- The **take-or-pay contracts of affreightment** (MLM, S4) and the **CSL contract** (Vulcan, S1) mean ocean capacity is a **committed fixed cost with min/max volume bands**. Model it that way (DESIGN).

### 2.6 Item 6: Per-capita consumption and its regional variation

**National (FACT-derived; S18, S27)**
- **2025, all uses:** 2,400 Mmt ÷ 341.78 M people = **7.02 mt/person (7.74 st)**.
- **Construction-grade only:** (0.72 × 1,480 + 923) ≈ 1,989 Mmt → **5.82 mt/person (6.41 st)**.
- **MCS vintage:** 2,370 Mmt → 6.93 mt/person all-uses; construction-grade ≈1,950 Mmt → 5.71 mt/person.
- **MYB 2023:** ≈2,517 Mmt ÷ 336.76 M = **7.47 mt/person**.
- Net imports (~14 Mmt) add ≈0.04 mt/person, which is negligible nationally.

**By Census division, 2025 production per person (FACT-derived; S18 Table 5, S27)**

| Division | 2025 output (Mmt) | Population (M) | mt per person | st per person |
|---|---|---|---|---|
| Pacific | 206 | 53.80 | **3.83** | 4.22 |
| Middle Atlantic | 197 | 42.61 | 4.62 | 5.10 |
| New England | 76.4 | 15.43 | 4.95 | 5.46 |
| South Atlantic | 400 | 70.20 | 5.70 | 6.28 |
| East North Central | 364 | 47.69 | 7.63 | 8.41 |
| West South Central | 404 | 43.57 | 9.27 | 10.22 |
| East South Central | 195 | 20.07 | 9.72 | 10.71 |
| Mountain | 273 | 26.35 | 10.36 | 11.42 |
| West North Central | 277 | 22.07 | **12.55** | 13.84 |

**Interpretation**
- **Production per person is not consumption per person.** High values in WNC (MO 16.1, IA 13.3, SD 19.1, ND 16.8 mt/person) and Mountain (WY 36.4, UT 14.4, ID 13.7) mix four things:
  - stone for cement and lime (MO is a major cement and lime state, FACT[U]);
  - exports by river or rail (MO, KY, IA into the Mississippi system; OK into TX);
  - low-population, high-road-mileage states;
  - S&G used for fill and base with low unit values ($7–9/mt).
- **Low values flag deficit or import markets:** Pacific 3.8 (CA 3.28); Mid-Atlantic 4.6 (NJ 2.95, NY 3.77); New England (MA 2.94, CT 3.69); FL 4.56.
- **HYPOTHESIS (consumption model).** State consumption per person ≈ α + β₁·(population growth rate) + β₂·(lane-miles per person) + β₃·(construction spending per person). The production–consumption gap is explained by net interstate shipments.
  - **Test:** fit on MIS 2025 state production, adjusted for interstate flows from **FAF5** (SCTG 11 "natural sands" and SCTG 12 "gravel and crushed stone" state-to-state tonnage; FACT[U] that FAF carries these; OPEN to ingest).
  - **TARGET:** after the flow adjustment, the residual consumption per person in the 15 largest states is within ±25% of the regression fit.
- **DESIGN (demand prior).** County demand per quarter = population × division consumption-per-person prior (ex-cement/lime: use the construction-only share) × a seasonal factor × a growth multiplier from building permits and DOT lettings. Then scale so state-level supply plus net flows reproduces MIS state × quarter totals.

### 2.7 Item 7: What a credible whole-U.S. twin looks like

#### 2.7.1 Site counts: USGS vs MSHA (FACT)

| Measure | Crushed stone | Construction S&G | Source |
|---|---|---|---|
| USGS companies (2025) | ~1,400 | ~3,400 | S14, S15 |
| USGS quarries/pits + yards (2025) | 3,500 quarries + >180 yards | 6,500 pits + >200 yards | S14, S15 |
| USGS operations (MYB 2023) | 3,423 operations; 3,531 active quarries; 389 yards | 5,497 operations; 6,324 active pits; 479 dredging operations; 319 yards | S16, S17 |
| MSHA canvass, active | 2,882 | 2,399 | S19 |
| MSHA canvass, intermittent | 1,452 | 3,630 | S19 |
| MSHA temporarily idled | 149 | 443 | S19 |
| MSHA live portable | 1,059 | 2,963 | S19 |
| MSHA live mine type | 2,619 + 1,445 surface; **108 underground** (active); 162 "facility" | 6,006 surface; 23 facility | S19 |
| MSHA mines with >0 operator hours in 2025 | 4,324 | 6,242 | S20 |

**Key MSHA primary SIC counts, active / intermittent (FACT, S19)**
- 1442 construction S&G: 2,120 / 3,452
- 1442-01 common sand: 279 / 178
- 1422 crushed limestone: 1,403 / 503
- 1429 crushed stone NEC: 440 / 464
- 1423 granite: 273 / 43
- 1429-02 sandstone: 103 / 47
- 1429-04 traprock: 77 / 17
- 1446 industrial sand: 192 / 96
- 1411 dimension stone NEC: 157 / 178

**Crushed-stone aggregate SICs** (1422, 1423, 1429 and its sub-codes) give ≈2,330 active mines.

**MSHA's 108 active underground stone mines** compare with **13** at MLM, the largest underground operator (S4). The remainder include limestone mines in the Midwest and Appalachia (FACT[U]).

#### 2.7.2 Operator-hours distribution, 2025 (FACT, S20; MSHA quarterly employment/hours; operator hours only)

| Hours band (2025) | Stone mines | Share of Stone hours | S&G mines | Share of S&G hours |
|---|---|---|---|---|
| ≤2,000 | 695 | 0.4% | 2,212 | 2.4% |
| 2,000–10,000 | 1,143 | 4.2% | 2,237 | 17.0% |
| 10,000–25,000 | 997 | 11.3% | 1,103 | 26.4% |
| 25,000–50,000 | 767 | 18.5% | 453 | 23.4% |
| 50,000–100,000 | 417 | 19.8% | 183 | 18.0% |
| 100,000–200,000 | 171 | 16.2% | 41 | 8.4% |
| >200,000 | 134 | **29.6%** | 13 | 4.5% |
| **Total** | **4,324 (146.6 M h)** | 100% | **6,242 (66.8 M h)** | 100% |

**Hours quantiles, p10 / p25 / p50 / p75 / p90 / p99**
- Stone: 906 / 3,979 / **13,929** / 35,000 / 77,301 / 345,763 h.
- S&G: 242 / 1,023 / **4,081** / 11,906 / 26,973 / 88,353 h.

**Top shares of hours**
- Top 1%: stone 13.0%, S&G 14.0%.
- Top 5%: 38.8% / 36.0%.
- Top 10%: 53.4% / 51.7%.
- Top 20%: 70.1% / 70.5%.
- Top 50%: 92.8% / 93.6%.

**Top states by hours**
- Stone: TX 12.4%, PA 6.5%, MO 6.5%, FL 4.6%, AL 4.2%, TN 4.1%, GA 3.9%, CA 3.6%, KY 3.6%, VA 3.4%, IN 3.4%, OK 3.3%.
- S&G: TX 18.3%, CA 9.3%, AZ 5.4%, UT 4.1%, MI 3.4%, CO 3.4%, NY 2.9%, OH 2.8%, LA 2.6%, WI 2.6%, WA 2.5%, MN 2.5%.

**Live-mine counts by state**
- Stone: TX 424, PA 339, TN 236, MO 225, WI 207, OR 177, NY 174, OK 146, IA 127, NC 125.
- S&G: **MN 533**, MI 406, WI 373, TX 369, NY 325, ME 265, CA 238, CO 212, UT 196, AZ 173.

**Quarterly hours, 2026 vs 2025 (S20)**

| Canvass | Q1 | Q2 | Q3 |
|---|---|---|---|
| Stone | 34.48 vs 34.26 M h (+0.6%) | 38.37 vs 38.13 (+0.6%) | 38.78 vs 37.99 (**+2.1%**) |
| S&G | 14.54 vs 14.24 (+2.1%) | 18.17 vs 17.93 (+1.3%) | 18.52 vs 18.18 (+1.9%) |

**Size-class alignment (FACT, S16; DESIGN for use)**
- **USGS crushed stone, 2023:** the **15 operations ≥5 Mmt produce 7.3%** of tonnage, and the **397 operations ≥1 Mmt produce ~50.5%**.
- **MSHA:** the top **432 stone mines (10%) hold 53.4%** of hours.
- **USGS S&G:** **180 operations ≥1 Mmt produce 26.2%**.
- **MSHA:** the top **312 S&G mines (5%) hold 36.0%** of hours.
- The S&G hours curve is more concentrated than the S&G tonnage curve. That fits frac-sand and plant-heavy operations in the S&G canvass (trap T5) and dredges' high tons per hour.
- **Caveat (trap T1).** USGS estimates nonrespondents from MSHA employment and hours. The match is partly by construction. The twin needs **independent** checks: company 10-K division tonnage, state DOT and permit tonnage caps, and the twin's own trucks and loading.

#### 2.7.3 Tiering (DESIGN)

| Tier | Definition | Count (2025) | Share of hours | Representation |
|---|---|---|---|---|
| **A: Explicit named sites** | (i) every site of Vulcan, MLM, CRH (incl. Arcosa), Heidelberg, Amrize, Cemex, Knife River, Granite, QUIKRETE/Summit, Rogers, Luck, Mathy, NESL, Colas, CCI, Dolese, National Lime & Stone; (ii) any Stone mine >50k h; (iii) any S&G mine >25k h; (iv) every rail, water and ocean yard or terminal disclosed in 10-Ks | ≈1,400–1,700 sites (722 stone + 690 S&G by hours, plus majors' smaller sites and ~200–300 yards) | ≈65.6% of Stone hours; ≈54.3% of S&G hours | Full agent: reserves by product, plant capacity (t/h, shifts), product split, DOT approvals, stockpiles, fleet, cost curve, owner strategy |
| **B: Archetype agents** | Stone 10k–50k h (1,764 mines; 29.8% of hours) and S&G 2k–25k h (3,340 mines; 43.4%) not in Tier A | ≈5,100 | ≈30% Stone; ≈43% S&G | Parameterized archetypes (e.g., "rural limestone 0.3–1 Mmt/yr", "glacial S&G pit 0.1–0.5 Mmt/yr") at their MSHA lat/long; simplified pricing (follow the local leader plus a cost floor) |
| **C: Fringe** | Stone ≤10k h (1,838; 4.6%), S&G ≤2k h (2,212; 2.4%), all portable and intermittent operations without steady hours | ≈4,000 | ≈5–7% | County-level **fringe supply curve**: price-elastic tons at a reservation price (cost + markup). Captures portable crushers and contractor pits |
| **X: Excluded or adjacency** | Dimension stone (SIC 1411 etc.), industrial and frac sand (SIC 1446; Atlas, Iron Oak, etc.), cement and lime captive quarries | — | — | Excluded from aggregate supply. Cement/lime **limestone demand** treated as exogenous captive offtake (17% + 6% of crushed stone) |

**Capacity mapping (DESIGN)**
- `annual_tons_i = hours_i × tph_state,class`
- The seed for `tph` is 10.1 mt/h (stone) and 13.8 mt/h (S&G), national.
- Fit a state × class multiplier so that Σ tons = MIS state annual tonnage. Constrain the size distribution to the MYB size-class table.
- Override with disclosed numbers wherever they exist: Eagle's capacity table, Vulcan's division production, permits.
- **TARGET:** after fitting, the number of Tier A + B sites ≥1 Mmt/yr is within ±15% of the MYB count of 397 for stone (2023 basis), and their share of tonnage is within ±5 pp of 50.5%.

#### 2.7.4 Demand representation (DESIGN)

- **Spatial unit:** **county** (3,143), aggregated into **CBSA markets** for agents and reporting. Use customer counties for antitrust-style market sets (§2.4).
- **End-use buckets:**
  - highway and street (public; from DOT lettings and FHWA apportionments);
  - nonresidential (permits plus a spending proxy);
  - residential (Census BPS units × tons per unit prior);
  - other: railroad ballast, riprap, fill, agricultural lime, cement/lime captive (exogenous).
- **Priors:** MLM's 2025 mix (37% infrastructure / 22% residential / ~36% nonresidential, S4) and Vulcan's 40–55% public share (S1). Wide bands, because 59–74% of USGS end-use data is unspecified (trap T2).
- **Product granularity:** at minimum **clean coarse (DOT concrete/asphalt aggregate)**, **base (graded aggregate base)**, **fines and manufactured sand**, **riprap and fill**, **natural sand and gravel**. Price differentials come from a product-ladder prior, OPEN for calibration. DOT qualification is attached per product and state.
- **Delivery modes:** customer pickup (FOB), delivered by own fleet or third-party haulers, and yard-served (rail, barge, ocean).
- **Ready-mix and HMA nodes:** model them explicitly in Tier A metros, because the 2026 antitrust focus is there (90-minute ready-mix window).

#### 2.7.5 Backtests and calibration targets

| # | Backtest | Data | TARGET |
|---|---|---|---|
| B1 | National annual tonnage, stone and S&G | MCS/MIS 2019–2025 | ±3% each year (vintage-matched) |
| B2 | State annual tonnage, top 20 states | MIS / MYB | ±10% for each state with >30 Mmt; ±20% otherwise |
| B3 | State × quarter seasonality | MIS quarterly 2019–2026 | Q1 share ±3 pp in each of the top 20 states; Minnesota-type northern states reproduce Q1 <8% |
| B4 | State unit-value surface | MIS/MYB state values | Rank correlation ≥0.8 across the 30 largest states; NC/GA/VA/SC in the top 5; MO/IA/OK/MN in the bottom 6 |
| B5 | Majors' quarterly volumes | Vulcan and MLM 10-Q, 2019–2026 | Quarterly shipments ±5%; YoY sign correct ≥80% of quarters |
| B6 | Majors' ASP trajectories | Vulcan freight-adjusted ASP; MLM organic ASP | Annual growth ±2 pp; 2023→2025 level ±5% |
| B7 | Price index | PPI WPU1321, PCU212321212321, PCU212312212312 (monthly) | 12-month growth ±2 pp; turning points within 2 quarters |
| B8 | Diesel pass-through | EIA PADD diesel and Vulcan cost per ton ex-diesel | Q3-2026 cost +7% total / +3% ex-diesel reproduced within ±1.5 pp |
| B9 | MSHA activity | Quarterly hours by state | Simulated labor hours track MSHA state YoY ±5% |
| B10 | Antitrust replay | Cases 1, 3, 4, 5, 6 (§2.4) | All DOJ-named markets flagged |
| B11 | Great Lakes lane | LCA monthly limestone | Monthly seasonality and the 2026 YTD decline (−17.7%) within ±5 pp, given exogenous steel/cement demand |
| B12 | Labor | QCEW state employment, 2123 / 212312 / 212321 | ±20% by state (classification noise) |

### 2.8 Item 8: High-information local markets (40)

**How to read this table**
- "Key producers" are named only where a public source supports presence. Bare names are FACT[U] unless a source key is given.
- "Why high-info" says what the market teaches the twin.
- State statistics are 2025 MIS (S18).

| # | Market | Archetype | Key producers (evidence) | Public evidence | Why high-info for the twin |
|---|---|---|---|---|---|
| 1 | **Dallas–Fort Worth** | Rail-fed inland metro | MLM (TXI legacy; Midlothian cement went to QUIKRETE in 2026; S5), Vulcan (new Brannan DFW yard, S13), Arcosa→CRH (S9), Bridgeport-area quarries (S21) | DOJ MLM/TXI 2014: TxDOT-qualified, rail yards, North Troy OK quarry (S21); TX stone $18.75/mt | Canonical **quarry + rail-yard network** market. Tests B10. Lamar CO→DFW rail lane is new (HYPOTHESIS) |
| 2 | **Houston / Upper Texas Coast** | Deficit coastal metro | MLM, Vulcan, Arcosa→CRH (FACT[U]) | No local hard rock (FACT[U]); rail from Central TX and OK; Gulf ships | Rail-yard and ship-terminal competition; hurricane disruption |
| 3 | **Austin–San Antonio (I-35 / Comal)** | Fast-growth metro on a limestone platform | Vulcan (Comal permit fight, DR1:312), MLM (Beckmann quarry, San Antonio; DR2:160), Eagle (Central Texas limestone and gravel, 2,500 kst/yr capacity, S12) | Comal air-permit contest (FACT[U]) | **Greenfield permit risk**: a development quarry as a real option. Also a rail origin for Houston |
| 4 | **Oklahoma City / Tulsa** | Origin plus local | Dolese (DR1:37), MLM (Mill Creek; S21) | OK stone **$11.63/mt**; 12.8 mt/person (exporter) | Low-price origin feeding TX by rail; employee-owned private |
| 5 | **Atlanta** | Metro with county-quadrant submarkets | Vulcan, MLM (S1, S4) | DOJ 2007 (5 submarkets) and DOJ 2018 (Forsyth / north Fulton; "two of only three") (S21); GA stone **$28.40/mt** | Highest-price major metro; DOT-qualified scarcity on the urban fringe; tests B4 and B10 |
| 6 | **Charlotte** | Southeast growth metro | MLM (NC is #2 revenue state, S4), Vulcan (S1) | NC stone **$28.87/mt** (highest major state) | Granite geology (NAICS 212313 GA/NC/VA, S26); high price despite ample rock suggests haul and permit scarcity |
| 7 | **Raleigh–Durham** | Southeast growth metro | MLM, Vulcan, Wake Stone (FACT[U]) | NC stats above | Same as 6; independent private competitor |
| 8 | **Greensboro / Triad (Eden, Mount Airy)** | Acquired private quarries | Luck Stone (Ararat acquisition Oct-2021, DR1:322) | n/a | Quarry-by-quarry yield heterogeneity |
| 9 | **Northern Virginia / DC** | Urban-fringe traprock scarcity | Luck Stone (Bull Run, Fairfax; DR1:310), Vulcan (Northeast division includes VA and DC, S1), MLM (VA ops from QUIKRETE, S5) | VA stone **$26.86/mt** | Encroachment and permitting; autonomy pilot (DR1:249) |
| 10 | **Richmond VA** | Origin for Hampton Roads | Vulcan, Luck (FACT[U]) | DOJ 2007 remedy included a Richmond-area quarry (S21) | Barge origin |
| 11 | **South Hampton Roads (Norfolk / Chesapeake)** | No local rock; barge and rail yards | Vulcan (Florida Rock legacy), MLM (FACT[U]) | DOJ 2007 market; Chesapeake barge-fed yard divested (S21) | **Yard-only market**; tests barge-lane modeling |
| 12 | **Baltimore / Hagerstown (Washington County MD)** | Single-county DOT market | MLM (Bluegrass legacy), Beaver Creek buyer (OPEN) | DOJ 2018 with the MD AG (S21); MD S&G **$20.74/mt** | Interstate (MD/PA/WV) supply; state AG co-plaintiff |
| 13 | **Pennsylvania: Lehigh Valley / Philadelphia** | Dense older industrial metro | New Enterprise Stone & Lime (32 live stone mines, S19), Heidelberg (S19), others | PA stone **$22.54/mt**; PA = 6.5% of Stone hours (S20) | Many mid-size quarries; tests Tier B archetypes |
| 14 | **New York City / Long Island** | Water-served deficit metro | CRH (Tilcon; Stavola via Arcosa), others | NY 3.77 mt/person; Hudson barge (DR1:316) | **Barge / urban terminal** logistics; congestion |
| 15 | **Central New Jersey** | Traprock plus HMA | CRH (Tilcon + Stavola), HMA buyers per the NJ consent decree | NJ AG consent: 5 HMA plants (S22); NJ stone **$23.04/mt**; 2.95 mt/person | **State-AG downstream remedy (2026)**; tests the HMA layer |
| 16 | **Hartford CT** | Vertical aggregate→HMA | CRH (Tilcon/Oldcastle) | DOJ 1996: East Granby quarry plus asphalt plants (S21) | Long-run vertical integration |
| 17 | **Boston / eastern MA** | Deficit New England metro | Amrize (Aggregate Industries brand, FACT[U]), others | MA **2.94 mt/person**; stone $22.22/mt | Low-production, high-demand; ocean option (FACT[U]) |
| 18 | **Chicago** | Large Midwest metro, limestone and dolomite | Heidelberg (Thornton, DR1:320), Vulcan (Central division includes IL, S1), others | IL stone $14.46/mt | **End-of-life quarry repurposed (Thornton reservoir)**; low prices despite metro size |
| 19 | **Indianapolis** | Single-county historical market | MLM (Harding Street divested 1997, S21), Rogers Group (Indiana roots, DR2:162) | IN stone $14.00/mt | Historic antitrust market, testable on old footprints |
| 20 | **St. Louis** | River-hub origin and metro | MLM (New Frontier >8 Mst/yr acquired 2026-05-15, S5; MO ops from QUIKRETE, S5) | MO stone **$9.23/mt** (lowest major state); MO 16.1 mt/person | **Lowest-price large market**; river export origin; 2026 M&A |
| 21 | **Kansas City / Johnson County KS** | Limestone metro | QUIKRETE/Summit (Olathe, Louisburg from FTC 2018), MLM (KS ops from QUIKRETE 2026, S5), Eagle (KC plant **idle**, S12) | FTC CRH/Ash Grove (S21) | Ownership churn 2018→2026; an idle plant as latent capacity |
| 22 | **Omaha / Council Bluffs** | S&G river market | MLM (FTC 2018 remedy buyer) | FTC 2018 (S21); NE withheld | S&G-only metro; dredging |
| 23 | **Minneapolis–St Paul** | Glacial S&G, extreme seasonality | Amrize/Aggregate Industries, Knife River (FACT[U]); MN is an MLM top-10 state (S4) | MN S&G **$7.94/mt**; **Q1 = 3.7%** of annual; 533 live S&G mines | **Seasonality and fringe supply** (Tier C) stress test |
| 24 | **Detroit / Michigan + Great Lakes ports** | Lake-vessel origin | Lake-port quarries (FACT[U]) | LCA: Oct-2026 2.95 M tons; YTD −17.7% (S29); MI S&G $8.44/mt | **Great Lakes lane** (B11) with winter closure |
| 25 | **Ohio / Pittsburgh** | Multimodal private network | National Lime & Stone (DR1:324), others | OH 102 Mmt; stone $16.18/mt | River and rail yards of a private regional |
| 26 | **Nashville** | Southeast growth, limestone | Vulcan (TN is #4 revenue state, S1), Rogers Group (FACT[U]) | TN stone **$24.84/mt**; TN electricity 6.81¢ | High price plus low power cost: margin anchor |
| 27 | **Knoxville / Tri-Cities / Abingdon** | Appalachian valley | Blue Water Industries (DOJ 2018 buyer), Vulcan | DOJ 2018 (S21) | **Creation of a new regional by divestiture** |
| 28 | **Chattanooga** | Valley metro | Vulcan (FACT[U]) | DOJ 2007 (S21) | Small metro, few qualified sources |
| 29 | **Memphis / Shelby County** | River metro, HMA | CRH (APAC-Tennessee), Dunn Investment (buyer) | DOJ 2026 HMA case (S21) | **TDOT-approved HMA market (2026)** |
| 30 | **Southern West Virginia (Beckley / Bluefield)** | Rural, cross-border | Salem Stone (buyer), CRH | DOJ 2018 Pounding Mill (S21); >80% share | **Vertical foreclosure** test case |
| 31 | **Miami–Dade / South Florida** | Lake Belt wet limestone | Vulcan (South division, S1), others (FACT[U]) | Corps Lake Belt permits (DR1:318); FL stone $20.74/mt; **FL Q1 = 26.5%** (counter-seasonal) | Environmental permit constraint; Bahamas import lane |
| 32 | **Tampa / Brooksville / Gulf Florida** | Import-served | Vulcan (Florida), MLM (East/Gulf shipping, S4), Cemex (FACT[U]) | Calica offline (S3); MLM Bahamas contract expires 2026 (S4) | **Ocean-supply shock** scenario (Calica loss; contract renewal) |
| 33 | **Louisiana (New Orleans / Baton Rouge)** | Pure import / yard state | Vulcan (Southwest division includes LA, S1), MLM (Gulf rail, S4) | **0 quarries, 9 yards** (S16); LA = 2.6% of S&G hours (S20) | **Yard-only state**; river, rail and ocean competition |
| 34 | **Phoenix** | Desert S&G metro | Vulcan (AZ in top-10, S1), MLM (AZ in top-10, S4), CalPortland, Cemex (FACT[U]) | AZ S&G **$18.07/mt**; 51.3 Mmt | Riverbed S&G scarcity and depletion; high S&G price (MLM West S&G $20.70/st, S4) |
| 35 | **Tucson** | Desert S&G, few sources | Cemex (Rinker legacy) | DOJ 2007 Tucson aggregate (S21) | Small-number oligopoly |
| 36 | **Las Vegas** | Desert S&G boomtown | Local producers (FACT[U]) | NV S&G $10.45/mt; **MIS Q1-2026 +118%, Q2 +63%** (S18) | Data-quality stress test (USGS quarterly noise vs real boom; HYPOTHESIS) |
| 37 | **Salt Lake / Wasatch Front** | Mountain growth, S&G | Clyde Companies (40 live S&G mines, S19), CRH (Staker Parson, FACT[U]) | UT **14.35 mt/person**; S&G $16.04/mt | High per-capita growth market; family conglomerate competitor |
| 38 | **Denver / Front Range** | Mountain metro, S&G plus rail stone | MLM (CO is #3 revenue state, S4), Eagle (Northern Colorado S&G 1,700 kst/yr, S12), Vulcan (southern CO via Brannan, S13) | CO stone +33% YoY in Q2-2026 (S18) | New Vulcan entry; S&G-to-crushed-stone substitution |
| 39 | **Southern California (LA / Inland Empire)** | Deficit mega-metro | Vulcan (CA is #1 revenue state, S1), CalPortland, Granite (34 CA properties, S11), Cemex (FACT[U]) | CA 3.28 mt/person; S&G $18.80/mt; diesel $7.44; industrial power 24.2¢ | **High-cost, import-assisted** (BC/Orca); CGS permitted-reserve shortfall (OPEN: MS-52 not fetched) |
| 40 | **San Diego** | Ready-mix antitrust market | CalPortland/Taiheiyo, Holliday Rock (buyer), Vulcan (aggregates remain) | DOJ 2026 ready-mix (S21) | **90-minute ready-mix window**; seller kept aggregates, exited ready-mix |

**Reserve candidates.** **Hawaii** (the highest all-aggregates unit value at $29.02/mt; BC imports via Vulcan's CSL contract, S1) and the **SF Bay Area** and **Seattle–Portland** (CalPortland, Knife River; WA S&G $15.69/mt) are reserve candidates if any row above proves data-poor.

---

## 3. Implications for FrankenAggregates: DESIGN of the national twin

### 3.1 Scope

**In scope**
- Crushed stone for construction uses.
- Construction sand and gravel.
- Recycled concrete and asphalt as an optional supply class.
- Distribution yards and terminals.
- Rail, barge, Great Lakes and ocean lanes.
- Ready-mix and HMA plants as explicit customers or competitors in Tier A metros.

**Exogenous**
- Captive cement and lime limestone offtake: 17% + 6% of crushed stone (S14).
- Foreign import nodes, each with capacity and contract terms:
  - Orca/BC (Vulcan)
  - Freeport, Bahamas (Vulcan)
  - Bahamas (MLM; contract ends 2026)
  - Nova Scotia (MLM; contract ends 2027)
  - Puerto Cortés, Honduras
  - Calica, flagged *offline with arbitration optionality*
  - Vancouver BC (MLM)

**Out of scope:** dimension stone, industrial and frac sand, and cement manufacturing (except as aggregate customers).

**Units.** Keep metric tonnes canonical internally, matching USGS. Use typed quantities: Rust newtypes `Tonnes`, `ShortTons` and `UsdPerTonne`. Convert only at I/O boundaries. Show both units in every report. This prevents the 10.2% unit error (trap T9) and the $/mt vs $/st error.

**Clock.** Run a weekly operations tick. Report quarterly, aligned with MIS, the 10-Qs and QCEW. Run an annual reserve, permitting and capex cycle.

**Geometry**
- Demand nodes: the 3,143 counties, aggregated to CBSAs.
- Sites: MSHA lat/long, with one `site_id` per operation.
- Truck costs: road distances site↔county centroid (OSM, OPEN).
- Rail: the NTAD rail network. Water: the USACE waterway network (FACT[U]/OPEN).
- Yards: the majors' 10-K yard lists (Vulcan 107 sales yards; MLM 89 yards).

### 3.2 Agent tiers and size

- **Tier A:** ≈1,400–1,700 full agents (§2.7.3).
- **Tier B:** ≈5,100 archetype agents.
- **Tier C:** 3,143 county fringe curves.
- **Corporate layer:** ≈20 named corporate parents plus an "independent" pool. Ownership comes from an **as-of ledger** (§2.1.4), so a backtest of 2019 uses 2019 owners.
- **Gym agents.** Each gym agent runs one corporate parent: one of the majors, or a synthetic company assembled from Tier A/B sites.
- **Scoring baseline:** the public majors' unit economics:
  - Vulcan 2025 cash gross profit $11.33/st; Q3-2026 $11.95/st.
  - MLM Q3-2026 aggregates gross profit $512M on $1,662M revenue (30.8%).

### 3.3 Calibration pipeline, in order

1. **Ownership ledger.**
   - Input: MSHA controller/operator.
   - Overrides: Summit→QUIKRETE; QUIKRETE-exchange sites→MLM (2026-02-23); Lhoist→MLM (2026-08-21); Arcosa→CRH (2026-10-23); Brannan southern CO / DFW→Vulcan (2026-06-08); Vulcan CA ready-mix→CalPortland (2026-06-08).
2. **Supply capacity.** Map hours to capacity (§2.7.3). Fit per state × size class to MIS 2025 tonnage and the MYB size distribution. Override with disclosed capacities.
3. **Demand.** Build the county prior (§2.6) and fit it to MIS state × quarter.
   - For the 9 states not in the quarterly survey (S18 note 5: AL, AK, HI, IL, MA, MT, ND, RI, WI), fit annual totals only.
   - For the withheld states (DE, LA, NE), use MYB and neighbors.
4. **Costs.**
   - Diesel by PADD, weekly (S24), with on-road vs off-road treatment.
   - Industrial power by state, monthly (S25).
   - Labor by state, from the QCEW 2123/212312/212321 pay levels (S26).
   - Explosives, wear and tires from priors (OPEN: PPI series).
   - Royalties and depletion from 10-K reserve tables (Vulcan $14.30–$28.10/st price assumption; Granite $5–$40/st).
5. **Freight.** Truck time-plus-distance model (§2.5.3). Rail, barge and ocean priors with take-or-pay contract objects.
6. **Prices.** Site FOB price is set by the local leader and delivered-cost competition within the truck shed (≈16–27 extra miles erode a $4/st FOB gap). Then fit to the state unit-value surface (B4), the majors' ASP trajectories (B6) and PPI (B7).
7. **Validation.** Run B1–B12 (§2.7.5). Publish an error dashboard on every build, and gate releases on it.

### 3.4 Scenario library from verified 2025–26 events (DESIGN)

| Scenario | Shock | Anchors |
|---|---|---|
| **S-DIESEL-2026** | On-road diesel goes from $3.66 (2025 average) to $6.29 (Sep-2026); PADD spread $5.29–$7.44 | S24; Vulcan cost +7% / +3% ex-diesel (S2) |
| **S-CALICA** | Loss of a ~Gulf-scale import source (May-2022); 2026 arbitration outcome | S3; MCS import mix (S14) |
| **S-COA-RENEWAL** | MLM Bahamas (2026) and Nova Scotia (2027) take-or-pay contracts expire: renew at a higher rate, or lose capacity | S4 p.44 |
| **S-SWAP-2026** | MLM–QUIKRETE asset exchange: cement and ready-mix out, aggregates in | S5 |
| **S-ROLLUP** | CRH–Arcosa (EV ~$8.5B) with a state-AG HMA divestiture | S7, S22 |
| **S-EXIT-RMC** | Vulcan exits CA ready-mix but keeps aggregates; buyer faces a DOJ remedy | S3, S13, S21 |
| **S-LAKES-2026** | Great Lakes limestone −17.7% YTD | S29 |
| **S-NEWLANE** | A rail-served Colorado quarry feeds the DFW yard (Vulcan/Brannan) | S13 |
| **S-REGULATOR** | Replay of the DOJ cases (B10) | S21 |
| **S-DATA-NOISE** | USGS quarterly spikes (NV +118% in Q1-2026; MN +72% in Q2-2026); agents must not overfit public noise | S18 |

### 3.5 Honest-scoring implications

- **Score each agent on its own definitions.** Report freight-adjusted ASP and cash gross profit per short ton (the Vulcan definitions), plus delivered price per tonne. Never mix bases (traps T9, T10).
- **Separate internal transfers.** Integrated agents' internal use (≈35% at Knife River, S8) is valued at a transfer price. It is excluded from "market share" metrics, as CRH's annualized volumes are not (trap T7).
- **Score market power both ways.** A regulator agent penalizes or blocks acquisitions that create DOJ-style county-set concentration (§2.4). Pricing that relies on input foreclosure (Pounding Mill theory) is scored as an antitrust risk, not as pure profit.

---

## 4. Risks, traps and OPEN items

### 4.1 Traps

| ID | Trap | Consequence | Mitigation (DESIGN) |
|---|---|---|---|
| T1 | **USGS↔MSHA circularity.** USGS estimates nonrespondents from MSHA employment and hours | The hours↔tonnage fit looks better than it is | Validate with independent sources: 10-K division tonnage, permits, Vulcan/MLM quarterlies |
| T2 | **Unspecified end use:** 59% of crushed stone and 74% of S&G unspecified (MYB 2023) | False precision in end-use demand | Use end-use shares as wide priors; score only totals |
| T3 | **Series vintages and projected values.** 2025 S&G was 870 Mmt in MCS and 923 Mmt in MIS. MIS values are projected from MYB 2024. 2023 MYB S&G was ≈967 Mmt, and 2024 MCS was 880 Mmt | Backtests chase revisions | Data vintage ledger: always backtest against the vintage that was available at the simulated date, and against the final MYB |
| T4 | **Stone-canvass contamination**: cement and lime quarries (Carmeuse, Lhoist, cement majors) and dimension stone (Polycor; SIC 1411) | Overstated aggregate capacity and concentration | Filter by SIC, controller and co-located cement plants |
| T5 | **S&G-canvass contamination**: frac and industrial sand (Atlas, Iron Oak: 3.8% of S&G hours; SIC 1446) | TX/WI S&G supply overstated (TX hours share 18.3% vs tonnage share 10.8%) | Exclude by SIC and controller, plus a Permian/WI geo-filter |
| T6 | **MSHA controller lag**: Summit Materials LLC is still listed; Lhoist status unknown | Wrong ownership in backtests | As-of override ledger |
| T7 | **Company volume definitions**: CRH "annualized" volumes include internal use; Arcosa's ~42 Mst includes specialty materials and asphalt; Vulcan reports production (227.7) vs shipments (226.8); MLM reports reported vs organic | Market-share errors of ±10–20% | Store the definition with each number; never sum definitions |
| T8 | **QCEW classification**: integrated quarries may be coded to NAICS 3273 or 2373 | Labor under-counted | Use the MSHA hours route as an upper bound and QCEW as a lower bound |
| T9 | **Metric vs short tons**: a 10.2% error in tonnage and $/t | Systematic price and volume bias | Typed units (§3.1) |
| T10 | **Freight-inclusive vs freight-adjusted prices**: Knife River includes freight; Vulcan excludes it; MLM's reported ASP includes acquisition mix | Spurious price gaps of $1–6/st | Keep a basis tag on every price |
| T11 | **Production ≠ consumption** at state level | Per-capita demand mis-specified (MO 16 vs CA 3.3 mt/person) | Use FAF5 flows and long-haul lanes (OPEN) |
| T12 | **USGS quarterly noise**: NV +118%, MN +72%, MI −26% in Q2-2026 | Overfitting | Use annual totals as hard targets and quarterly as soft |
| T13 | **Diesel taxes**: on-road retail includes excise; off-road dyed diesel does not | Quarry fuel cost overstated by ~$0.24–0.70/gal (FACT[U] tax range) | State excise table (OPEN) |
| T14 | **PPI is an index**, not a price level; base periods were not retrieved | Level confusion | Use growth only |
| T15 | **DOJ markets are customer-county sets**; buyers are often not in the FR text | Mislabeling | Extract each CIS fully (OPEN O3) |
| T16 | **MIS coverage gaps**: 9 states are annual-only; DE, LA, NE are withheld | Missing quarterly targets | Mask those cells in B3 |

### 4.2 OPEN items, prioritized

1. **O1:** Amrize's ton unit (metric or short) and its aggregates volume. Also Heidelberg NA and Cemex USA volumes and site lists, which come from non-SEC disclosures.
2. **O2:** Rail economics. The STB Public Use Waybill (STCC 14) for revenue per ton-mile by distance band; AAR weekly "crushed stone, sand & gravel" carloads.
3. **O3:** The divestiture buyers in MLM/TXI, MLM/Bluegrass, Vulcan/Florida Rock, Cemex/Rinker, MLM/American Aggregates and Oldcastle/Tilcon. Also entry and share paragraphs from each CIS.
4. **O4:** Barge lanes and rates. USACE Waterborne Commerce limestone and S&G commodity flows; USDA AMS barge-rate indices as a proxy.
5. **O5:** Ocean landed costs. Census USA Trade HS 2517.10 / 2505 imports by customs district and country, 2019–2026, to confirm the post-Calica collapse of Mexico's share (HYPOTHESIS §2.3.4).
6. **O6:** The ATRI full report: per-hour costs and line items. Also vocational dump-truck rates: state DOT haul schedules and Davis-Bacon rates.
7. **O7:** FAF5 state-to-state tonnage for SCTG 11 and 12, to convert production to consumption.
8. **O8:** California Geological Survey MS-52 (permitted aggregate reserves vs 50-year demand). The fetch returned 404 at the guessed URL.
9. **O9:** Census CBSA and county Vintage-2025 population, and the BPS permits ingest.
10. **O10:** The LCA port-level tabular PDF (`lime1026.pdf`) and its unit (net tons).
11. **O11:** PPI base periods and titles. Series to add: explosives (e.g., PCU325920325920, FACT[U]), tires, and construction-machinery parts.
12. **O12:** MSHA controller status of the Lhoist and QUIKRETE-exchange sites; MSHA contractor hours.
13. **O13:** The MLM Bahamas contract-of-affreightment renewal (2026) and any Calica award or restart news.
14. **O14:** The USGS MYB 2024 final state tables, to bridge 2023→2025 and reconcile S&G (≈967 → 880 → 923 Mmt).
15. **O15:** State diesel excise rates (trap T13).

---

## 5. Evidence rows

Anchors use the §0.2 source keys (accessed 2026-11-28). "Derived" means arithmetic on the cited source.

| tmp-id | Statement | Anchor | Label |
|---|---|---|---|
| R8-001 | USGS MIS: 2025 U.S. crushed stone = 1,480 Mmt, $26.9B | S18 Table 1 | FACT |
| R8-002 | USGS MIS: 2025 construction S&G = 923 Mmt, $13.1B | S18 Table 3 | FACT |
| R8-003 | USGS MIS: 2025 construction aggregates = 2,400 Mmt, $40.0B | S18 Table 5 | FACT |
| R8-004 | MCS 2026: 2025 crushed stone ≈1.5 Bmt, ≈$27B | S14 | FACT |
| R8-005 | MCS 2026: 2025 construction S&G ≈870 Mmt, ≈$12.6B | S15; DR1:9 | FACT |
| R8-006 | 2025 crushed stone use: ~72% construction aggregate, 17% cement, 6% lime | S14 | FACT |
| R8-007 | ~1,400 crushed-stone companies; 3,500 quarries; >180 yards (2025) | S14 | FACT |
| R8-008 | ~3,400 S&G companies; 6,500 pits; >200 yards (2025) | S15 | FACT |
| R8-009 | Crushed-stone unit value $13.26/mt (2021) → $18.50e/mt (2025) | S14 | FACT |
| R8-010 | S&G unit value $10.52/mt (2021) → $14.50e/mt (2025) | S15 | FACT |
| R8-011 | 2025 crushed-stone imports ≈10 Mmt; 2021–24 Canada 42%, Mexico 23%, Bahamas 15%, Honduras 15% | S14 | FACT |
| R8-012 | 2025 S&G imports ≈4 Mmt; ~90% from Canada | S15 | FACT |
| R8-013 | Q2-2026 crushed stone 413 Mmt, +6.8% YoY | S18 Table 1 | FACT |
| R8-014 | Q2-2026 S&G 261 Mmt, +4.0% YoY | S18 Table 3 | FACT |
| R8-015 | MIS dollar values are based on 2024 MYB data (projected) | S18 footnote | FACT |
| R8-016 | MYB 2023: 915 Mmt (59%) of crushed stone had no end-use breakdown | S16 | FACT |
| R8-017 | MYB 2023: 716 Mmt (74%) of S&G end use unspecified | S17 | FACT |
| R8-018 | MYB 2023: 397 crushed-stone operations ≥1 Mmt produced ~50.5% of tonnage | S16 | FACT |
| R8-019 | MYB 2023: 15 crushed-stone operations ≥5 Mmt produced 7.3% | S16 | FACT |
| R8-020 | MYB 2023: 180 S&G operations ≥1 Mmt produced 26.2% | S17 | FACT |
| R8-021 | MYB 2023: Louisiana had 0 crushed-stone quarries and 9 yards | S16 | FACT |
| R8-022 | 2025 NC crushed stone 62.7 Mmt, $1.81B (= $28.87/mt) | S18 Table 2 (derived) | FACT |
| R8-023 | 2025 GA crushed stone 59.5 Mmt, $1.69B (= $28.40/mt) | S18 Table 2 (derived) | FACT |
| R8-024 | 2025 MO crushed stone 91.7 Mmt, $846M (= $9.23/mt) | S18 Table 2 (derived) | FACT |
| R8-025 | 2025 TX construction aggregates 292 Mmt, $5.23B | S18 Table 6 | FACT |
| R8-026 | 2025 CA construction aggregates 129 Mmt = 3.28 mt/person | S18 Table 6; S27 (derived) | FACT |
| R8-027 | 2025 MN S&G 49.1 Mmt at $7.94/mt; Q1 = 1.81 Mmt (3.7%) | S18 Table 4 (derived) | FACT |
| R8-028 | 2025 HI construction aggregates $29.02/mt (6.41 Mmt, $186M) | S18 Table 6 (derived) | FACT |
| R8-029 | 2025 MS crushed stone 2.18 Mmt at $49.54/mt | S18 Tables 2, 6 (derived) | FACT |
| R8-030 | MIS: AL, AK, HI, IL, MA, MT, ND, RI, WI not in the quarterly survey; DE, LA, NE withheld | S18 Table 6 notes | FACT |
| R8-031 | U.S. resident population July 1, 2025 = 341,784,857 | S27 | FACT |
| R8-032 | 2025 aggregates output per person = 7.02 mt (7.74 st) | S18 ÷ S27 (derived) | FACT |
| R8-033 | Construction-grade output per person ≈5.8 mt (6.4 st) | S14 share × S18 ÷ S27 | DESIGN |
| R8-034 | 2025 output per person: Pacific division 3.83 mt; West North Central 12.55 mt | S18 Table 5; S27 (derived) | FACT |
| R8-035 | 2025 output per person: NJ 2.95 mt, MA 2.94 mt, WY 36.35 mt | S18; S27 (derived) | FACT |
| R8-036 | MSHA live Stone mines 4,334 (2,882 active, 1,452 intermittent); 1,059 portable | S19 | FACT |
| R8-037 | MSHA live S&G mines 6,029 (2,399 active, 3,630 intermittent); 2,963 portable | S19 | FACT |
| R8-038 | MSHA active underground Stone mines = 108 | S19 | FACT |
| R8-039 | 2025 Stone operator hours 146.6 M across 4,324 mines; top 10% hold 53.4% | S20 | FACT |
| R8-040 | 2025 S&G operator hours 66.8 M across 6,242 mines; top 10% hold 51.7% | S20 | FACT |
| R8-041 | 2025 median operator hours per mine: Stone 13,929; S&G 4,081 | S20 | FACT |
| R8-042 | 134 Stone mines with >200k hours hold 29.6% of 2025 Stone hours | S20 | FACT |
| R8-043 | Q3-2026 Stone hours 38.78 M vs 37.99 M in Q3-2025 (+2.1%) | S20 | FACT |
| R8-044 | Q2-2026 Stone hours 38.37 M vs 38.13 M (+0.6%) | S20 | FACT |
| R8-045 | 2025 Stone-hours shares: Vulcan 8.0%, MLM 7.4%, CRH 6.9%, Heidelberg 5.0% | S19 + S20 | FACT |
| R8-046 | Atlas Energy Solutions + Iron Oak hold 3.8% of 2025 S&G hours (frac sand) | S19 + S20 | FACT |
| R8-047 | MSHA lists "Summit Materials LLC" as controller of 15 live Stone + 42 live S&G mines | S19 | FACT |
| R8-048 | MLM is controller of 240 live Stone mines; CRH 199; Vulcan 194 | S19 | FACT |
| R8-049 | Vulcan had 425 active aggregates facilities, 71 asphalt and 76 concrete at YE2025 | S1 Item 1 | FACT |
| R8-050 | Vulcan 2025 aggregates production 227.7 Mst (2024: 224.2; 2023: 236.0) | S1 Item 2 | FACT |
| R8-051 | Vulcan P&P reserves 16,555.7 Mst; 63% owned / 37% leased | S1 Item 2 | FACT |
| R8-052 | Vulcan shipments: ~80% truck direct, ~15% via rail/water yard, <5% direct rail/water | S1 Item 1; DR1:19 | FACT |
| R8-053 | Vulcan: railcar ≈4–5 truckloads; barge ≈65; vessel ≈2,500 | S1 Item 1 | FACT |
| R8-054 | Vulcan top-10 states = 90% of revenue (CA, TX, GA, TN, VA, NC, FL, AL, SC, AZ) | S1 Item 1 | FACT |
| R8-055 | Vulcan owns 88% of Orca (BC); a CSL Americas contract ships BC rock to CA and HI | S1 Item 1 | FACT |
| R8-056 | Vulcan freight-adjusted ASP: 2025 $21.98/st; 2024 $21.08; 2023 $19.02 | S1 MD&A | FACT |
| R8-057 | Vulcan 2025 cash gross profit $11.33/st | S1 MD&A | FACT |
| R8-058 | Vulcan 2025 freight and delivery revenue $1,215.2M (= $5.36/st on 226.8 Mst) | S1 (derived) | FACT |
| R8-059 | Vulcan Q3-2026 shipments 62.7 Mst, −3% YoY | S2 | FACT |
| R8-060 | Vulcan Q3-2026 freight-adjusted ASP $22.84/st, +4% YoY | S2 | FACT |
| R8-061 | Vulcan Q3-2026 cash gross profit $11.95/st | S2 | FACT |
| R8-062 | Vulcan Q3-2026 freight-adjusted cash cost $10.89/st, +7% (+3% ex-diesel) | S2 | FACT |
| R8-063 | Vulcan sold CA ready-mix + USVI aggregates/ready-mix in Q2-2026 for $722.1M | S3 | FACT |
| R8-064 | Vulcan 2026 acquisitions totaled $290.6M (CO and TX aggregates, CA asphalt, KY, TN) | S3 | FACT |
| R8-065 | Vulcan 2026-06-08: acquired Brannan's rail-connected Lamar, CO quarry and a DFW yard | S13 | FACT |
| R8-066 | Calica: NAFTA tribunal (Jul-2026) found a violation with negligible damages; ICSID claim filed Oct-2026 | S3 | FACT |
| R8-067 | MLM 2025 aggregates shipments 198.5 Mst (+3.8%); pricing +6.9% | S4 MD&A | FACT |
| R8-068 | MLM had 89 aggregates yards; rail network serves TX, the Southeast and the Gulf | S4 MD&A p.44 | FACT |
| R8-069 | MLM Bahamas contract of affreightment expires 2026; Nova Scotia 2027 (take-or-pay) | S4 MD&A p.44 | FACT |
| R8-070 | MLM 2024 ex-freight ASP: SW S&G $18.74/st vs SW stone $15.70; West S&G $20.70 vs stone $17.22 | S4 Item 2 | FACT |
| R8-071 | MLM–QUIKRETE exchange closed 2026-02-23: ~20 Mst/yr (VA, MO, KS, Vancouver) + $450M | S5 | FACT |
| R8-072 | MLM–Lhoist NA closed 2026-08-21: $7.0B cash + 10,953,543 shares (~$12.9B) | S5 | FACT |
| R8-073 | MLM acquired New Frontier Materials (St. Louis, >8 Mst/yr) 2026-05-15 | S5 | FACT |
| R8-074 | MLM Q3-2026 reported ASP $22.41/st (−3.6%); organic $23.48/st (+1.0%) | S5 | FACT |
| R8-075 | MLM Q3-2026 shipments 67.1 Mst (+15.9%); organic 57.3 Mst (−1.1%) | S5 | FACT |
| R8-076 | CRH completed the Arcosa acquisition 2026-10-23 at $150/share, EV ~$8.5B | S7 | FACT |
| R8-077 | CRH 2025 Americas annualized aggregates volume 231.1 Mst, including internal use | S6; DR1:21 | FACT |
| R8-078 | CRH U.S.: 736 quarries/pits; extraction 204.5 Mst in 2025 | S6 Item 2 | FACT |
| R8-079 | CRH U.S. reserves 18,344 million short tons (81% hard rock) | S6 Item 2 | FACT |
| R8-080 | Arcosa 2025 production 33.3 Mst; ~42 Mst shipped incl. specialty and asphalt (>80% aggregates) | S9 Item 2 | FACT |
| R8-081 | Knife River: 208 active aggregates sites; 32.5 Mst sold in 2025; ~35% internal use | S8 | FACT |
| R8-082 | Knife River 2025 ASP incl. freight: crushed stone $21.55/st, S&G $14.39/st | S8 | FACT |
| R8-083 | Amrize: 467 aggregates operations; reserves from 376 pits and quarries | S10 Item 2 | FACT |
| R8-084 | Granite 2025 aggregates production 22.8 Mst; reserve price assumption $5–$40/st | S11 Item 2 | FACT |
| R8-085 | Eagle: Central Texas aggregates capacity 2,500 kst/yr; Kansas City plant not operating | S12 Item 1 | FACT |
| R8-086 | DOJ MLM/TXI: divest North Troy quarry (Mill Creek, OK) plus Dallas and Frisco rail yards | S21 FR 2014-15959 | FACT |
| R8-087 | TXI CIS: quarry-to-yard rail hauls of 100–200 miles; yards take 75–100-car unit trains | S21 FR 2014-15959 | FACT |
| R8-088 | DOJ Vulcan/Florida Rock: markets in Atlanta (submarkets), Chattanooga, South Hampton Roads | S21 FR 07-5902 | FACT |
| R8-089 | DOJ MLM/Bluegrass: Forsyth/N Fulton GA and Washington Co. MD; Beaver Creek quarry divested | S21 FR 2018-09458 | FACT |
| R8-090 | DOJ CRH/Pounding Mill: 4 WV counties; >80% share; Pounding Mill quarry → Salem Stone | S21 FR 2018-14192 | FACT |
| R8-091 | DOJ Vulcan/Aggregates USA: Knoxville, Tri-Cities, Abingdon → Blue Water Industries | S21 FR 2018-00578 | FACT |
| R8-092 | DOJ 2026 CRH (APAC-TN)/Standard: Shelby County TDOT HMA; Tuggle Rd and Millington → Dunn | S21 FR 2026-16850 | FACT |
| R8-093 | DOJ 2026 Taiheiyo/CalPortland: San Diego ready-mix; 3 plants → Holliday Rock | S21 FR 2026-11658 | FACT |
| R8-094 | Taiheiyo CIS: ready-mix delivery window ~90 minutes, often ~30 minutes of driving | S21 FR 2026-11658 | FACT |
| R8-095 | NJ AG v. CRH & Arcosa, D.N.J. 2:26-cv-13625 (filed 2026-10-20): 5 HMA plants divested | S22 | FACT |
| R8-096 | FTC CRH/Ash Grove: Omaha S&G → MLM; Johnson Co. KS quarries → Summit | S21 FR 2018-13190 | FACT |
| R8-097 | PPI WPU1321 Oct-2026 = 562.372 (P), +6.1% YoY | S23 | FACT |
| R8-098 | PPI PCU212321212321 (construction S&G) Oct-2026 +7.5% YoY | S23 | FACT |
| R8-099 | PPI PCU327320327320 (ready-mix) Oct-2026 +2.4% YoY | S23 | FACT |
| R8-100 | PPI PCU324121324121 (asphalt paving mixture) Oct-2026 +7.8% YoY | S23 | FACT |
| R8-101 | U.S. on-highway diesel: 2025 average $3.660/gal; Sep-2026 average $6.291/gal | S24 | FACT |
| R8-102 | Diesel 2026-11-23: U.S. $5.695; Gulf Coast $5.294; California $7.436 per gal | S24 | FACT |
| R8-103 | Industrial electricity Sep-2026: U.S. 9.52¢/kWh; TN 6.81¢; CA 24.17¢ | S25 | FACT |
| R8-104 | QCEW 2025 NAICS 2123: 103,242 jobs; average annual pay $88,990 | S26 | FACT |
| R8-105 | QCEW 2025 NAICS 212321: 32,072 jobs; $87,720 | S26 | FACT |
| R8-106 | ATRI (2025 data): $2.336/mile all-in; $1.854/mile ex-fuel | S28 | FACT |
| R8-107 | Truck ≈$0.19 per ton-mile one-way at 25 st payload with empty return | S28 (derived) | DESIGN |
| R8-108 | Aggregate haul cost $0.15–$0.25 per ton-mile one-way | DR2:144 | FACT[U] |
| R8-109 | LCA: Oct-2026 Lakes limestone 2.95 M tons (−7.8%); YTD 18.8 M tons (−17.7%) | S29 | FACT |
| R8-110 | QUIKRETE–Summit closed 2025-02-10 at ~$11.5B EV | DR2:81 | FACT[U] |
| R8-111 | Arcosa at announcement: 109 quarries and yards, 19 terminals, ~35 Mst 2025 shipments | DR1:23 | FACT[U] |
| R8-112 | USGS Q2-2026 +6.8% stone growth overstates activity (MSHA hours +0.6%); test with the next MIS revision | S18, S20 | HYPOTHESIS |
| R8-113 | Vulcan-implied diesel intensity ≈0.2 gal/st; test against EIA 2025 monthly and 10-K gallons | S2, S24 | HYPOTHESIS |
| R8-114 | TX S&G hours share (18.3%) exceeds tonnage share (10.8%) because of frac sand; test by excluding SIC 1446 and frac controllers | S18, S20 | HYPOTHESIS |
| R8-115 | Twin state unit-value rank correlation ≥0.8 across the 30 largest states | §2.7.5 B4 | TARGET |
| R8-116 | Amrize 10-K "tons": metric vs short basis unresolved | S10 | OPEN |

