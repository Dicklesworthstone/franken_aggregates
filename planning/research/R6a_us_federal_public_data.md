# R6a: U.S. federal and national geospatial public data for FrankenAggregates

**Catalogue, join design and traps for the "national aggregates digital twin" lane**

- Prepared: 2026-11-28. Every FACT below was checked on that date (access date 2026-11-28 for every URL unless stated).
- Scope: free, public, **federal or national** data for U.S. construction aggregates: crushed stone, construction sand and gravel, manufactured sand, recycled aggregates. Covers quarries, pits, plants, rail and barge terminals, sales yards, customers (ready-mix, asphalt) and local delivered-price markets. State agencies (mining and reclamation permits, DOT approved-source lists, bid tabs, parcels) and Canadian sources belong to the companion state/Canada report. They are only cross-referenced here as `→STATE`.
- Owner research cross-references: `DR1:line` = `deep-research-results-chatgpt.md`, `DR2:line` = `deep-research-results-chatgpt-jeprompt.md`, `PROMPT §25/§26` = `deep_research_prompt.md`.
- Method:
  - Direct fetches of official pages, APIs and bulk files. Small files were downloaded into an isolated scratch area and parsed, never executed: MSHA Mines, Controller/Operator History and Annual Employment files; the USGS MCS 2026 and MIS 2026 Q2 PDFs; the USGS Aggregates Time Series workbook; the USGS 2003 mine-plant file; EPA FRS state files for RI and VT; the BLM Public Land Statistics 2025; SEC Exhibit 95 tables.
  - Live API probes: NRCS Soil Data Access, OSM taginfo and Overpass, Overture STAC.
  - The SEC, DOJ/FTC, transport and Census/BLS/EIA clusters were verified on the same date by delegated research passes that fetched the cited official URLs. Their unverified items are labelled FACT[U].
  - The session's web-search quota ran out partway through. Remaining checks used direct fetches of known official URLs. Items that could not be re-checked are FACT[U] or OPEN.
- Labels:
  - **FACT**: verified, with URL and access date 2026-11-28.
  - **FACT[U]**: cited, but not verified today.
  - **DESIGN**: a proposed FrankenAggregates choice.
  - **HYPOTHESIS**: carries a named test.
  - **TARGET**: a goal value.
  - **OPEN**: an unresolved question.
  - Evidence-row IDs `E###` point to §5.
- Use codes (what a source does in the simulation):
  - **SUP**: supply nodes.
  - **CAP**: capacity / activity.
  - **PRD**: products / geology.
  - **OWN**: ownership.
  - **DEM**: demand nodes.
  - **NET**: transport network.
  - **CST**: costs.
  - **CAL**: calibration target.
  - **VAL**: validation / backtest target.
  - **CON**: constraint.

---

## 1. Executive summary: the decision-relevant findings

**What the federal record can and cannot do.** Free federal data can build a *complete, coordinate-located, ownership-dated registry of every MSHA-registered quarry and pit*, with labour hours by quarter. It can also supply state-by-quarter tonnage totals, a national multimodal network and county demand drivers. It **cannot** observe site-level tonnage, capacity, price, reserves or customer lists for any aggregates site in the country. Those must be modelled as latent variables, calibrated to state, regional and company aggregates, and graded for confidence.

1. **The supply spine is the MSHA Mines file** (FACT; E001–E008).
   - The weekly pipe-delimited `Mines.zip` (7.3 MB; last modified 2026-11-27) holds 92,143 mine IDs.
   - **10,363** are active or intermittent aggregates mine IDs: 4,334 in the Stone canvass and 6,029 in the Sand & Gravel canvass. Each carries a WGS84-style lat/long (88–89% at 5–6 decimals), county FIPS, primary/secondary SIC with suffix (limestone, granite, traprock, sandstone…), operator, controller, portable flag, shifts per day and free-text directions to the mine.
   - USGS counts 3,500 crushed-stone quarries and 6,500 construction sand & gravel pits for 2025 (FACT; E020).
2. **"Mine ID" is not "physical site."** 2,963 of the 6,029 active/intermittent S&G mine IDs (49%) and 1,059 of the 4,334 Stone IDs (24%) are flagged `PORTABLE_OPERATION=Y` (FACT; E006). Portable crushing and screening spreads get their own IDs and move between host sites. The model must treat them as capacity modules, not sites (DESIGN; §3).
3. **The MSHA employment/production files carry hours and headcount, not aggregates tonnage** (FACT; E010–E012).
   - 30 CFR 50.30(b) requires *coal* production only.
   - In `MinesProdYearly`, only 113 of 589,105 metal/nonmetal rows carry a non-zero "coal production" value.
   - This confirms the owner's warning (DR1:255; DR2:172; PROMPT §25).
4. **The hours are still the best free activity signal.** 2025 hours were 146.6 M for Stone-canvass mines and 66.8 M for S&G-canvass mines, across 10,566 reporting mine IDs (FACT, computed; E013).
   - Hours are extremely skewed. The top 10% of mines hold 53% (Stone) and 52% (S&G) of hours (FACT, computed; E014).
   - An hours-to-tons prior of about 11–12 t/h for crushed stone (the construction share of national tons ÷ 99.4 M crushed-SIC hours) and about 13 t/h for S&G follows from USGS national tons ÷ MSHA hours (HYPOTHESIS; E015). It must be fit by state and canvass, and it is circular with USGS (next point).
5. **USGS state tonnage is partly built from MSHA hours** (FACT; E021–E023). The NMIC "estimates production data for nonrespondents based on the Mine Safety and Health Administration worker hours" (FACT; E022).
   - In the 2022 state end-use table, "Unspecified, estimated" tonnage is **25% of crushed stone and 53% of construction S&G** nationally (FACT, computed; E024). Adding "Unspecified, reported" brings total unspecified end use to **58% and 75%** (FACT, computed; E024).
   - Consequences: agreement between an MSHA-hours model and USGS state totals is *not* independent confirmation, and state end-use splits are largely unobserved.
   - The MCS employment line itself comes from MSHA (MCS footnote 4; FACT; E020).
6. **USGS cadence** (FACT; E018–E019, E025–E027):
   - MCS 2026 covers 2025e.
   - The quarterly MIS reaches 2026 Q2 (released September 2026), with state × quarter tonnage and W-suppression.
   - Minerals Yearbook crushed stone has full chapters only through 2019, then tables-only releases for 2020–2023.
   - The Aggregates Time Series (state × type × end use) runs 1971–2023, with end use only for 2010–2022.
7. **Ownership is effective-dated in MSHA Controller/Operator History, but it lags** (FACT; E030–E033).
   - 57 active aggregates mine IDs still show **"Summit Materials LLC"** as controller about 21 months after Quikrete took Summit private (2025-02-10; FACT; E062).
   - By contrast, 31 of 32 Arcosa-related mines already show **CRH PLC**, about 5 weeks after the 2026-10-23 close (FACT; E031, E063).
   - The model needs an ownership layer that overrides MSHA with dated corporate events (DESIGN).
8. **SEC filings give no site-level reserves for any aggregates major** (FACT; E060–E070, E118–E121).
   - Vulcan, Martin Marietta, Knife River, CRH, Amrize, Arcosa and Eagle each state that no property is individually material and file no Exhibit 96. Only USLM (lime) and Titan America have Exhibit 96 reports.
   - S-K 1300 data are not XBRL-tagged (FACT; E066).
   - Regional reserve, production and price tables plus facility counts are the usable calibration targets.
9. **The hidden gem in SEC filings is Exhibit 95 (mine safety)** (FACT, computed; E067–E068). Its MSHA IDs match the MSHA Mines file at 100%:
   - Martin Marietta: 214 IDs.
   - CRH: 1,016 IDs.
   - Arcosa: 56 IDs.
   - Knife River: 47 IDs (hyphenated `SS-NNNNN` format).
   - Eagle: 17 IDs.
   - Vulcan's and Amrize's Exhibit 95 tables carry no IDs.
   - This gives a free, filer-attested ownership label for about 1,350 mine IDs.
10. **DOJ/FTC/state-AG merger records give the only official local-market definitions** (FACT; E071–E082; table §2.11). There are 14 actions from 1999 to 2026, including the **2026 NJ AG v. CRH/Arcosa** HMA consent judgment and the **2026 DOJ+California v. Taiheiyo/CalPortland** ready-mix decree.
    - Market definitions are DOT-qualified-product × metro/county ("Texas DOT-qualified aggregate, Dallas area").
    - The complaints give quantitative anchors: rail yards supplied from quarries "100 to 200 miles away"; a $50 M+ rail-quarry-plus-yard entry cost; 2–5-year entry; a Kansas City limestone quarry at "$3 to 4 million… approximately five years" (FACT; E073–E079).
11. **EPA FRS is not an aggregates census and carries no MSHA linkage** (FACT, computed; E040–E043).
    - In Rhode Island and Vermont state files, no `MSHA` program system appears.
    - Only 16 (RI) and 15 (VT) FRS registry IDs carry SIC 142x/144x, against 37 and 166 active/intermittent MSHA aggregates mines.
    - FRS coordinates are mostly geocoded addresses (RI: ≥17,000 of 28,787 program-GIS rows are address-matched).
    - Use FRS/ICIS-NPDES/ICIS-Air for *permits and plants*, joined to MSHA spatially.
12. **Stormwater (MSGP Sector J) records froze in 2026** (FACT; E044). EPA's 2021 MSGP expired 2026-02-28 and is administratively continued. A 2026 MSGP is "proposed". ECHO's industrial stormwater AIM dataset will not update "until the MSGP is reissued".
    - EPA's MSGP covers only non-delegated areas, so most state stormwater NOIs are `→STATE`.
13. **Ready-mix and asphalt plant locations have no national open census.**
    - HIFLD Open is gone: the DHS page (updated 2025-09-04) describes only HIFLD Secure behind a Login.gov/DUA wall, and the old open hub returns a 404 site status (FACT; E052–E053).
    - OSM holds only 774 + 98 U.S. concrete/asphalt plant features (FACT; E047), against 6,356 ready-mix establishments in CBP 2023 (FACT; E104).
    - Best free route: EPA NEI/EIS and ICIS-Air point sources (NAICS 327320/324121), plus CBP/QCEW county counts as control totals, plus OSM/Overture places (DESIGN).
14. **OSM quarry polygons are numerous but thinly attributed** (FACT; E046–E048).
    - The U.S. has 19,032 `landuse=quarry` ways and relations.
    - Only 15% carry `resource=*`, 18% `name=*` and 6% `operator=*`.
    - 24,361 of the 27,648 U.S. quarry *nodes* (88%) are GNIS imports of historic topographic-map features.
    - OSM is ODbL, which constrains redistribution of derived site tables (FACT; E049).
15. **The freight base year changed in 2026** (FACT; E083–E086).
    - FAF6 (released 2026-07-31) is benchmarked to the 2022 CFS, with 134 domestic zones. It is 2022-only, with no ton-miles yet.
    - FAF5.7.1 (132 zones, 2017 base) still carries 2018–2024 annual estimates, ton-miles and 2030–2050 forecasts.
    - The 2022 CFS (final tables 2025-06-26; microdata 2026-01-28) switched to **great-circle** distance. Its microdata keeps only 2-digit SCTG (11 natural sands; 12 gravel and crushed stone).
16. **The rail sample is masked** (FACT; E087–E089). The STB 2024 Public Use Waybill (latest; the 2025 file is not posted) masks contract revenue on about two-thirds of records and keeps full geography on only about 45–50% of records. STCC 14 (nonmetallic minerals) moved 162.6 Mt across 1.529 M carloads in 2024. Use URCS (2024) for costs.
17. **Barge data lag and are lumped** (FACT; E090–E091).
    - USACE WCSC codes are 4322 Limestone, 4331 Sand & Gravel and 4310 Building Stone.
    - CY2024 port data are partially posted, and CY2025 is targeted for December 2026.
    - The USACE Docks (Navigation Facilities) layer lists about 12,000 docks with a `COMMODITIES` field, updated 2026-11-19. It is the best free national inventory of water terminals.
18. **County economic statistics are sparse and gated** (FACT; E100–E105).
    - CBP 2023 is the latest; CBP 2024 is unreleased. Commerce DAO 216-26 (June 2026) set new disclosure-avoidance policy.
    - Census data queries now require an API key.
    - CBP county cells cover only 572 of 1,376 NAICS 212312 establishments.
    - 684 of 697 QCEW county rows for 212312 are suppressed, though establishment counts survive.
    - The 2022 Economic Census gives **national** product quantities: crushed limestone 775.96 M short tons at about $12.94/st; construction S&G 685.99 M st at about $11.13/st (FACT; E103).
19. **Cost shock in 2026** (FACT; E110–E113).
    - U.S. on-highway diesel was $5.695/gal on 2026-11-23, +$1.864 YoY. Diesel PPI WPU057303 was +115% YoY in October 2026.
    - The construction sand/gravel/crushed-stone PPI WPU1321 was +6.1% YoY, which confirms DR1:65.
    - BLS discontinued the granite (212313) and "other crushed stone" (212319) industry PPIs in 2025–2026. The limestone (212312) and S&G (212321) indexes continue.
20. **Federal land royalty anchor** (FACT; E055). BLM FY2025 mineral-materials production reports total 15.75 M cubic yards for $27.8 M across 2,436 contracts and permits, about $1.77/cy. This is the only free *in-place* (royalty-like) aggregate price series, valid for the West.
21. **Geology priors are free but coarse.**
    - SGMC (ver. 1.1, 2017) gives lithology for bedrock source rock (FACT; E035).
    - NRCS SSURGO national interpretations "ENG - Construction Materials; Sand Source / Gravel Source / Roadfill / Topsoil" rate soil components Good/Fair/Poor/Not rated. Data were refreshed through 2026-10-26 (FACT; E036–E038).
    - SSURGO describes only the upper ~2 m (FACT[U]). It flags near-surface S&G, not bedrock quarry rock.
22. **Pit and stockpile geometry is now nationally observable.**
    - 3DEP reports the first national lidar baseline complete as of 2026-09-30 (FACT; E034).
    - Annual NLCD Collection 1.2 is available (FACT; E039).
    - Together with Sentinel-2, HLS and NAIP, these allow footprint-change and bench-depth estimation. This gives physical *activity* evidence that is independent of MSHA and USGS (DESIGN).

**The 10 highest-value sources (ranked for FrankenAggregates M0):**

| Rank | Source | Role | Why |
|---|---|---|---|
| 1 | MSHA Mines + Controller/Operator History + Quarterly/Annual Employment (hours) | SUP, OWN, CAP | Complete registry with coordinates, effective-dated controller, quarterly hours |
| 2 | USGS MIS quarterly + Aggregates Time Series + MCS | CAL, VAL | State × quarter tonnage and unit values; the only national tonnage truth (with circularity) |
| 3 | SEC 10-K Item 1303 tables + Exhibit 95 MSHA-ID lists | OWN, CAL | Filer-attested mine lists; regional reserves, shipments and prices |
| 4 | DOJ/FTC/state-AG merger records | VAL, CON | Official local market definitions, competitor counts, entry costs |
| 5 | OSM + Overture + 3DEP lidar + Annual NLCD + Sentinel-2/NAIP | SUP, CAP, NET | Footprints, truck gates, depth/volume change |
| 6 | FAF5.7.1/FAF6 + 2022 CFS (tables + PUMS) | CAL, NET | SCTG 11/12 zone flows by mode; shipment-distance distributions |
| 7 | NTAD (NARN rail, NN/NHFN, USACE Docks, waterways) + NBI | NET, CON | Routable multimodal graph, terminals, posted bridges |
| 8 | EPA FRS/ECHO (ICIS-NPDES, ICIS-Air) + NEI 2023 | SUP, DEM | Permits, discharge points, RMC/HMA plant points |
| 9 | Census BPS + PEP + CBP/QCEW + 2022 Economic Census | DEM, CAL | County demand drivers; plant counts; national unit values |
| 10 | BLS PPI + EIA diesel/electricity + OEWS + STB URCS | CST | Escalation, fuel, power, wages, rail cost |

**The worst traps (detail in §4):** MSHA "production" is coal-only (T1). USGS tonnage is circular with MSHA hours (T2), and its end use is mostly "unspecified" (T3). Portable mine IDs are not sites (T4). The controller field lags deals (T5). FRS has no MSHA IDs (T8). OSM's GNIS quarry nodes are historic features (T9). Waybill revenue is masked (T10). CFS switched to great-circle distance and FAF changed base and zones (T11). CBP/QCEW cells are suppressed and Census now needs an API key (T14). Metric tons, short tons and cubic yards are all in play (T16). Diesel shifted regime in 2026 (T17). HIFLD Open and EJScreen are gone (T18). MSGP data are frozen (T19).

---

## 2. Source catalogue

Each entry gives:
- publisher and URL(s);
- coverage and granularity;
- latest vintage as of 2026-11 and cadence/lag;
- format and access;
- key fields and join keys;
- licence;
- suppression and biases;
- the simulation question it answers (use codes).

Unless noted, U.S. federal works are public domain (17 U.S.C. §105; FACT[U]).

### 2.1 MSHA (Department of Labor, Mine Safety and Health Administration)

The open-data page is https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp (FACT; E001). Files live at `https://arlweb.msha.gov/OpenGovernmentData/DataSets/<name>.zip`. Each is pipe-delimited (`|`) with a header row, quoted strings and CRLF line ends. Definitions are in `<name>_Definition_File.txt`. "These files are updated every Friday afternoon." The 2026-11-27 build carries a Last-Modified header of 09:07 GMT on that date (FACT; E001–E002). There is a data.gov mirror, and PUDL archives on Zenodo (FACT[U]). MDRS (interactive) is at https://www.msha.gov/data-and-reports/mine-data-retrieval-system; it has a Friday 10 pm ET maintenance window and the contact mshadata@dol.gov (FACT).

**MSHA Mines (`Mines.zip` → `Mines.txt`; 7.3 MB zipped, 38 MB unzipped).**
- **Coverage:** mines since 1970, 92,143 rows: 56,405 metal/nonmetal (M) and 35,738 coal (C) (FACT; E002).
- **Fields (59):**
  - Identity and status: `MINE_ID` (7 characters, PK; the first 2 digits are the BOM state code), `CURRENT_MINE_NAME`, `COAL_METAL_IND`, `CURRENT_MINE_TYPE` (Facility/Surface/Underground), `CURRENT_MINE_STATUS` (Abandoned, Abandoned and Sealed, Active, Intermittent, New Mine, NonProducing, Temporarily Idled), `CURRENT_STATUS_DT`.
  - Ownership: `CURRENT_CONTROLLER_ID/NAME`, `CURRENT_OPERATOR_ID/NAME`, `CURRENT_CONTROLLER_BEGIN_DT`, `COMPANY_TYPE`.
  - Location: `STATE`, `FIPS_CNTY_CD`, `LATITUDE`, `LONGITUDE` (format 2.6/3.6; datum not stated), `DIRECTIONS_TO_MINE` (300 characters), `NEAREST_TOWN`.
  - Commodity: `PRIMARY_SIC_CD` (6 characters = 4-digit SIC + 2-digit suffix), `PRIMARY_SIC`, `SECONDARY_SIC_CD`, `PRIMARY_CANVASS` (Coal / SandAndGravel / Stone / Nonmetal / Metal).
  - Operations: `PORTABLE_OPERATION`, `DAYS_PER_WEEK`, `HOURS_PER_SHIFT`, `PROD_SHIFTS_PER_DAY`, `MAINT_SHIFTS_PER_DAY`, `NO_EMPLOYEES`, `MULTIPLE_PITS`, `NO_TAILING_PONDS`.
- **Aggregates universe (2026-11-27 build), FACT, computed (E003–E008):**
  - Stone canvass: 2,882 Active + 1,452 Intermittent = 4,334. By primary SIC:
    - 142200 Crushed/Broken Limestone NEC: 1,906
    - 142900 Crushed/Broken Stone NEC: 904
    - 142300 Granite: 316
    - 142902 Sandstone: 150
    - 142904 Traprock: 94
    - 142905 Basalt: 28
    - 142903 Slate: 14
    - 142901 Marble: 10
    - 142907 Quartzite: 9
    - Dimension stone 1411xx: 736
    - 324100 Cement: 97
    - 327400 Lime: 70
  - S&G canvass: 2,399 Active + 3,630 Intermittent = 6,029. By primary SIC: 144200 Construction S&G 5,572; 144201 Sand, Common 457.
  - Industrial sand (1446) sits in the Nonmetal canvass.
  - Temporarily Idled: Stone 149, S&G 443.
  - Mine types: Stone 4,064 Surface / 162 Facility / 108 Underground; S&G 6,006 Surface / 23 Facility.
  - Coordinate precision of 5–6 decimals: Stone 3,852 of 4,334; S&G 5,277 of 6,029. Coarse (≤2 decimals, roughly ±1 km): 99 and 141. Missing: 13 and 45.
  - Median `NO_EMPLOYEES`: Stone 6 (p90 30); S&G 3 (p90 10).
  - Controllers: 4,828 distinct across 10,363 IDs. The top 10 hold 15.7% of IDs. Leading Stone controllers are Martin Marietta 240, CRH 199, Vulcan 194, Heidelberg 122, Rogers Group 74, Amrize 45. Leading S&G controllers are CRH 221, Knife River 90, Martin Marietta 76.
- **Licence:** public domain.
- **Biases:**
  - Status is self-reported on Mine Information Forms.
  - "Intermittent" covers seasonal pits.
  - Coordinates may be a pit centroid, plant or office.
  - Datum is unstated.
  - The SIC is the *mine's primary commodity*, not its product slate.
  - Captive cement/lime quarries sit in the Stone canvass.
- **Answers:** SUP (registry, coordinates); PRD (rock type via SIC suffix); OWN (current controller/operator); CAP (shifts, crew size).

**Controller/Operator History (`ControllerOperatorHistory.zip`; 4.5 MB).**
- **Content:** 170,606 rows with `CONTROLLER_ID/NAME/START_DT/END_DT/TYPE`, `MINE_ID`, `MINE_STATUS`, `OPERATOR_ID/NAME/START_DT/END_DT` (FACT; E030). For aggregates mines, 85,294 rows. Controller starts on aggregates mines: 1,505 in 2025 and 823 in 2026 to date (FACT, computed; E032).
- **Answers:** OWN with effective dates; acquisition event detection; VAL of M&A timelines.
- **Biases:**
  - Overlapping and open-ended intervals. Example: mine 3304195 lists both "CRH PLC 03/01/2000–(open)" and "CRH PLC 06/16/2003–(open)" alongside later operators (FACT; E033).
  - Name variants ("Legacy Vulcan Corp (Form:Vulcan Materials Co)" 516 rows; "Martin Marietta Materials Inc et al").
  - Lag after deals (§1 item 7).

**Employment/Production, quarterly and yearly (`MinesProdQuarterly.zip` 54 MB; `MinesProdYearly.zip` 7.1 MB).**
- **Form:** MSHA Form 7000-2 (OMB 1219-0007, Feb 2025 revision), due 15 days after quarter end (FACT; E010).
- **Coverage:** since 2000.
- **Grain:** mine × subunit × quarter. Subunit 03 strip/quarry/open pit; 06 dredge; 12 other surface; 17 independent shop/yard; 30 mill/prep plant; 99 office.
- **Fields:** quarterly `AVG_EMPLOYEE_CNT`, `HOURS_WORKED`, `COAL_PRODUCTION`; yearly `ANNUAL_HRS`, `ANNUAL_COAL_PROD`, `AVG_ANNUAL_EMPL` (FACT; E011).
- **Trap:** data-file headers differ from the definition files (`CURR_MINE_NM`, `STATE_ABBR`, `CALENDAR_YR`, `C_M_IND` versus `MINE_NAME`, `STATE`, `CAL_YR`, `COAL_METAL_IND`) (FACT; E011).
- **Lag:** in the 2026-11-27 build, the median ratio of 2026 to 2025 hours per mine-subunit is 0.75. This implies data through 2026 Q3, about 8 weeks after quarter end (HYPOTHESIS; test: read `MinesProdQuarterly` max `CAL_QTR` for 2026).
- **Answers:** CAP (activity, seasonality, shifts); CAL (hours → tons); VAL (closures and openings).

**Contractor Employment/Production (`ContractorProdQuarterly.zip`, `ContractorProdYearly.zip`; since 2000).** Contractor hours are by contractor ID, not mine (FACT; E001). Use them for contract-crushing and haul-contractor intensity (CAP). Bias: they are not tied to sites.

**Accidents (`Accidents.zip`), Inspections (`Inspections.zip`, excludes CAVs), Violations (`Violations.zip`, excludes vacated), Assessed Violations, Contested Violations, 107(a) Orders, Civil Penalty Dockets, Conferences, Address of Record, Area/Noise/Personal Health Samples (since 2000).** All are keyed on `MINE_ID` (FACT; E001). They are used for:
- operating-status corroboration (an inspection in the last 6 months means the site is alive);
- safety-cost and penalty calibration (CST);
- silica sampling after the 2024 respirable crystalline silica rule (metal/nonmetal compliance date 2026-04-08 per DR1:95; FACT[U]).

Bias: the inspection cadence is statutory. Mine Act §103(a) requires surface mines to be inspected at least twice a year (FACT[U]), so inspections indicate jurisdiction rather than output.

### 2.2 USGS (National Minerals Information Center and Core Science)

**Mineral Commodity Summaries 2026.** https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf and …/mcs2026-sand-gravel.pdf. The construction S&G file is `-sand-gravel`, not `-sand-gravel-construction` (FACT; E018).
- **Content:** national, annual, 2021–2025e (FACT; E019–E020):
  - Crushed stone 1.5 Bt worth $27 B; 1,400 companies, 3,500 quarries, more than 180 yards; 72% construction aggregate, 17% cement, 6% lime. Rock types 70% limestone/dolomite, 14% granite, 6% traprock. Unit value $18.50/t (2025e).
  - Construction S&G 870 Mt worth $12.6 B; 3,400 companies, 6,500 pits, more than 200 yards. End use 42% PCC aggregate, 20% road base, 12% fill, 9% asphalt. Unit value $14.50/t.
  - Ten-state shares: 56% (stone) and 54% (S&G).
- **Cadence:** each January; the 2025 figures are estimates.
- **Bias:** employment comes from MSHA (footnote 4). The 2024 S&G figure fell to 880 Mt from 967 Mt in 2023, a −9% step (OPEN: method change or real).
- **Answers:** CAL (national scale), PRD (rock shares).

**Mineral Industry Surveys, quarterly ("Crushed Stone and Sand and Gravel in the Second Quarter 2026").** Index at https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information. Files `mis-2026q2-conagg.pdf/.xlsx` are on the d9-wret S3 bucket (FACT; E025).
- **Latest:** Q2 2026, dated September 2026: crushed stone 413 Mt in Q2 (+6.8% YoY); S&G 261 Mt (+4.0%); total 674 Mt (+5.7%). Estimates were made for 41 states (FACT; E026).
- **Tables:** by Census division and by state × quarter (thousand metric tons), with W (withheld) cells, e.g. Delaware, Louisiana and Nebraska stone.
- **Method:** "a limited number of producing companies" report voluntarily (FACT; E026). The latest release supersedes prior quarters.
- **Answers:** CAL/VAL (state × quarter seasonality and growth). This is the best holdout target for the hours-to-tons model, subject to circularity.

**Minerals Yearbook (crushed stone; construction S&G).** Full crushed-stone chapters run through 2019. 2020, 2021, 2022 and 2023 are "tables-only" xlsx releases (e.g. `myb1-2023-stonec-ert.xlsx`) (FACT; E027).
- **Answers:** CAL (state × use × rock-type detail).
- **Bias:** multi-year lag; W suppression.

**USGS Aggregates Time Series by State, Type and End Use.** https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use, file `USGS_Aggregates_Data-1971-2023.xlsx` (1.46 MB, posted 2025-04-03) (FACT; E021).
- **Structure:** 19,879 rows, with Table Number, Year, State, Region, Division, Commodity, Data Description, Quantity (t), Total Value, Unit Value (FACT; E023):
  - Table 1: national, 2000–2023.
  - Table 2: state totals, 1971–2023.
  - Table 3: type of stone × state, 2010–2023.
  - Table 4: major end use × state, 2010–2022.
- **Suppression:** 1,912 quantity cells are "W". W shares are 21% in Table 3 and 10% in Table 4.
- **Page text:** 1,322 companies, 3,531 quarries and 389 yards (stone) and 3,100 companies, 6,324 pits and 319 yards (S&G) in 2023 (FACT; E022).
- **Answers:** CAL (state long-run tons per capita; rock-type mix by state); VAL (backtests 2010–2023).

**Legacy "Active Mines and Mineral Plants in the US" (mineplant).** https://mrdata.usgs.gov/mineplant/; `mineplant-csv.zip` last modified 2011.
- **Content:** a snapshot of operations "considered active in 2003": 6,785 points, including 2,829 Sand and Gravel and 2,190 Crushed Stone, with company, county and lat/long (FACT; E028).
- **Answers:** historical VAL (2003 site survival); name/alias seeds.
- **Successor:** the new 2026 "Mines, smelters, refineries, and recycling facilities in the United States" (DOI 10.5066/P1BUPUAM, published 2026-08-19; over 800 facilities, over 60 commodities, critical-minerals focus) does not say it covers aggregates (FACT; E029). OPEN: check its commodity list.

**MRDS.** https://mrdata.usgs.gov/mrds/. "As of 2011, USGS has ceased systematic updates to MRDS." `mrds-csv.zip` is 23 MB, last modified 2022-08-23 (FACT; E034a). Use only for historic deposit names and coordinates (PRD). It is biased toward metals, with many unlocated or duplicated records.

**USMIN prospect- and mine-related features** (from historical topographic maps; https://www.usgs.gov/data/consolidated-prospect-and-mine-related-features-us-geological-survey-75-and-15-minute; FACT[U]). These are points and polygons for "gravel pit", "quarry" and similar labels on 1:24k/1:62.5k topo maps. They are historic, not current. OSM imported them via GNIS (see §2.13). Answers: historic SUP and abandoned-pit priors.

**State Geologic Map Compilation (SGMC).** Horton, San Juan and Stoeser 2017, ver. 1.1, https://doi.org/10.5066/F7WH2N65; per-state zips and WMS/WFS at https://mrdata.usgs.gov/geology/state/ (FACT; E035).
- **Content:** conterminous U.S. polygons with consistent lithology (`GENERALIZE`, `LITH1–5`), age and unit links. Source scales are mostly 1:100k–1:1M (FACT[U]).
- **Answers:** PRD (bedrock lithology at a quarry and around it, i.e. candidate expansion and greenfield rock).
- **Bias:** state-boundary faults; overburden is not represented.

**NGMDB** (National Geologic Map Database; https://ngmdb.usgs.gov/; FACT[U]). Larger-scale geologic maps and GeMS-format databases for local refinement.

**USGS aggregate-resource method studies.** These are Langer's Bulletin 1594 *Natural Aggregates of the Conterminous United States* (1988), whose Plate 2 maps potential crushed-stone source areas (shapefile available), and Open-File Report 2011-1119 *Aggregate Resource Availability in the Conterminous United States* (FACT[U], from a pre-quota search result).
- A USGS 1994 report states that "no methodology exists for systematically describing and evaluating potential sources of natural aggregate" (FACT[U]).
- Answers: PRD priors at national scale only.

**3DEP lidar.** https://www.usgs.gov/3d-elevation-program. USGS shows "completion of the first-ever national baseline of consistent high-resolution elevation data… as of September 30, 2026." A Seamless 1 m DEM (S1M) product is advertised (FACT; E034).
- **Access:** TNM Download, AWS (USGS 3DEP Entwine/COPC), OpenTopography (FACT[U]).
- **Answers:** CAP (pit and bench geometry, excavated volume between epochs, stockpile volumes where flights are recent); NET (haul-road grades).
- **Bias:** acquisition years vary by project (2010s–2026). One epoch per area is typical, so volume change needs a second epoch or photogrammetry.

**3D Hydrography Program (3DHP; successor to NHD/NHDPlus HR).** https://www.usgs.gov/3d-hydrography-program. An "updated 3DHP data service" is announced (FACT). The forestry R6 reports that NHD was retired in 2023 (FACT[U]). Answers: CON (stream and wetland buffers, dewatering); NET (navigable reach context).

**Annual NLCD.** https://www.usgs.gov/centers/eros/science/annual-national-land-cover-database. "Annual NLCD Collection 1.2 is available now"; 30 m CONUS, annual since 1985 (FACT; E039). Class 31 "Barren Land (Rock/Sand/Clay)" includes quarries and gravel pits (FACT[U]). Answers: SUP/CAP (footprint emergence and expansion year), VAL.

### 2.3 EPA

**Facility Registry Service (FRS).**
- **State combined files:** `https://ordsext.epa.gov/FLA/www3/state_files/state_combined_<st>.zip`; national 1.37 GB, last modified 2026-11-04 (FACT; E040). There is also the ECHO `frs_downloads.zip` (376 MB; weekly; FACT; E041).
- **Files per state:** `FACILITY_FILE`, `PROGRAM_FILE`, `PROGRAM_GIS_FILE`, `SIC_FILE`, `NAICS_FILE`, `ENVIRONMENTAL_INTEREST_FILE`, `ORGANIZATION_FILE`, `ALTERNATIVE_NAME_FILE`, `CONTACT_FILE`, `MAILING_ADDRESS_FILE`, `SUPP_INTEREST_FILE` (FACT; E042).
- **Keys:** `REGISTRY_ID`, plus `PGM_SYS_ACRNM` + `PGM_SYS_ID` (NPDES, ICIS, AIR, EIS, RCRAINFO, OSHA-OIS, TRIS…). The FACILITY_FILE also carries `LATITUDE83`, `LONGITUDE83`, `COLLECT_DESC`, `ACCURACY_VALUE`, `HUC_CODE` and `CENSUS_BLOCK_CODE`. SIC and NAICS are held *per program record*.
- **Findings:**
  - No `MSHA` program in the RI or VT files. OSHA-OIS is present.
  - SIC 142x/144x appears on only 16 (RI) and 15 (VT) registry IDs (FACT, computed; E043).
  - In RI, ≥17,000 of 28,787 program-GIS rows are address-matched geocodes (FACT, computed; E043).
- **Licence:** public domain.
- **Answers:** SUP corroboration; permit-ID crosswalk; RMC/HMA plant discovery (NAICS 327320/324121 on EIS/AIR/TRIS records).

**ECHO Exporter and program datasets.** https://echo.epa.gov/tools/data-downloads (page updated 2026-11-20). Contents (FACT; E041):
- `echo_exporter.zip` (392 MB; weekly; one row per facility, 130+ fields; column dictionary dated 2025-07-16)
- `npdes_downloads.zip` (ICIS-NPDES; weekly)
- `npdes_outfalls_layer.zip` (discharge points)
- `npdes_limits.zip`
- DMRs by fiscal year to FY2026
- `ICIS-AIR_downloads.zip` (weekly)
- `POLL_RPT_COMBINED_EMISSIONS.zip` (NEI/GHGRP/TRI facility emissions)
- `npdes_master_general_permits.zip`

ICIS-NPDES uses NPDES IDs. State general-permit stormwater coverages look like `RIR000…` (FACT; E043). Answers: CON (discharge permits, dewatering, effluent limits under 40 CFR 436 mineral-mining guidelines, FACT[U]); SUP (outfall coordinates near pits); status corroboration.

**Multi-Sector General Permit (MSGP), Sector J (mineral mining; SIC 14xx, FACT[U]).** https://www.epa.gov/npdes/stormwater-discharges-industrial-activities (FACT; E044).
- The 2021 MSGP expired 2026-02-28 and is administratively continued under APA §558(c) / 40 CFR 122.6. A 2026 MSGP is proposed.
- NOIs: NeT-MSGP via CDX; public search at https://permitsearch.epa.gov/epermit-search/ui/search (responds HTTP 200 on 2026-11-28; FACT).
- EPA is the permitting authority only in a few states, most territories and Indian country (FACT; E044). The state list (MA, NH, NM, DC, plus federal facilities in some states) is FACT[U].
- The AIM dataset is frozen at its 2026-04-23 update (FACT; E041).
- Answers: SUP corroboration in non-delegated areas only; elsewhere `→STATE`.

**Air: ICIS-Air, EIS/NEI.** NEI's "Get Data" menu offers the 2023 NEI (FACT; E050). Point-source facility records with NAICS 212312/212321 (quarry crushers and screens under NSPS OOO), 327320 and 324121 (FACT[U]). Answers: DEM (RMC and HMA plant point locations; the best national free proxy); SUP (crushing plants). Bias: minor-source registrations vary by state; portable plants are registered to an owner, not a site.

**EJScreen.** https://www.epa.gov/ejscreen returns 404 and ejscreen.epa.gov is unreachable. The PEDP mirror https://pedp-ejscreen.azurewebsites.net/ responds (FACT; E051). Answers: CON (community-opposition risk proxies). Use the archived 2024 vintage only, with provenance.

### 2.4 Census Bureau

**County Business Patterns / ZIP Code Business Patterns.**
- **Access:** https://www.census.gov/programs-surveys/cbp.html; bulk `https://www2.census.gov/programs-surveys/cbp/datasets/2023/` (`cbp23co.zip`, `zbp23detail.zip`); API `api.census.gov/data/2023/cbp` (FACT; E100).
- **Latest:** 2023, released 2025-06-26. CBP 2024 is unreleased (FACT; E100).
- **Policy:** "All data queries… now require an API key" (FACT; E101). Commerce DAO 216-26 (June 2026) reframed disclosure avoidance away from noise infusion (FACT; E102). That this delays CBP 2024 is a HYPOTHESIS; test: Census release calendar.
- **Fields:** ESTAB, EMP, PAYANN with `_N` noise flags G/H/J; EMPSZES; LFO; 2017-NAICS basis.
- **NAICS 2022 changes:** none to 212312, 212313, 212319, 212321, 327320 or 324121. 2022 merged 212324+212325 into 212323 and 212391–399 into 212390 (FACT; E105).
- **County coverage:** 212312 is in 142 counties with 572 establishments, against 1,376 nationally; 77 of the 142 county cells carry flag J (≥5% noise). 212321 is 1,216 of 2,282; 327320 is 4,415 of 6,356 (FACT, computed; E104).
- **ZBP:** establishment counts by size class only (FACT; https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html).
- **Answers:** DEM (RMC/HMA plant counts by county); SUP control totals.

**2022 Economic Census (Mining, Manufacturing).** https://www2.census.gov/programs-surveys/economic-census/data/2022/sector21/ (`EC2221BASIC`), product file `sector00/EC2200NAPCSINDPRD.zip` (2026-04-23) (FACT; E103).
- **Basic table:** US and state only; establishments, receipts, employment, hours, capex, fuel/electricity, royalties. 212312: 1,278 establishments, $10.585 B. 212321: 1,981 establishments, $8.268 B.
- **Product quantities (US):**
  - crushed limestone: 775.96 M st, $10.044 B
  - construction S&G: 685.99 M st, $7.633 B
  - granite: 195.36 M st
  - other crushed stone: 205.52 M st
  - ready-mix: 382.54 M cubic yards, about $110/cy
- **Answers:** CAL (national unit values in short tons; cost structure).
- **Bias:** no county data; NAPCS products cross industries (327320 establishments also ship sand and gravel). Aggregate by product code.

**Nonemployer Statistics 2024** (released 2026-09-29; county; 2022 NAICS; FACT; https://www.census.gov/newsroom/press-releases/2026/2024-nonemployer-statistics.html). Answers: DEM/CST (owner-operator haulers).

**Construction Spending (VIP).** National monthly only; September 2026 total $2,186.1 B SAAR; public highway $149.2 B (FACT; E108). State data are annual state-and-local totals with no highway split. Answers: DEM trend (national).

**Building Permits Survey.** https://www2.census.gov/econ/bps/County/ (`coYYMMc.txt` monthly, `coYYYYa.txt` annual). October 2026 was posted 2026-11-25; annual 2025 exists. Place-level files move to a combined national file from 2027-02-24 (FACT; E109). Answers: DEM (county residential leading indicator).

**Population Estimates (Vintage 2025; county totals 2026-03-26)**; national projections only (2023 series) (FACT; https://www.census.gov/programs-surveys/popproj.html). Answers: DEM. County projections are `→STATE` demographers.

**2022 Commodity Flow Survey.**
- **Releases:** final tables 2025-06-26; subarea estimates (329 subareas; truck and parcel only) 2025-09-26; PUMS 2026-01-28 (FACT; E085).
- **PUMS** (`cfs_2022_pums.zip`, 680 MB): 37,576,546 records. Only 2-digit SCTG, great-circle `SHIPMT_DIST_GC`, no `QUARTER`, and industry collapsed to 7 sectors (FACT; E086).
- **Tables:** CF2200 GAS09 (commodity × mode × distance band), GAS06, GAS17 (O×D×commodity×mode).
- **Scope:** construction establishments and contractor-owned pits are out of scope (FACT; E085).
- **Answers:** CAL (SCTG 11/12 shipment-distance distribution by mode → delivered-cost decay).

**AIES 2024** (replaces ASM; released 2026-09-03). 327320 US: $51.31 B shipments, 91,143 employees. 324121: $18.98 B. State detail only down to 4-digit (3273) (FACT; E107a). Answers: CST/DEM (RMC and HMA cost structures).

**VIUS 2021 PUF.** https://www.census.gov/data/datasets/2021/econ/vius/2021-vius-puf.html. `BTYPE` 12 = Dump; `PRIMPROD` 32 = gravel/crushed stone, 35 = natural sands; trip-distance shares; `LE_WEIGHTBR` (rerouted around bridge limits) (FACT; E097). Answers: CST/NET (dump-truck payload, empty-backhaul, haul-length distributions).

**Census international trade (API `timeseries/intltrade/imports/hs`, key required) and USITC DataWeb (account with Login.gov MFA required, including API).**
- HTS 2517.10.00.15 pebbles and gravel; .20 limestone; .55 other crushed stone; 2505.10 silica sand (exclude: industrial); 2505.90 other natural sand. All in metric tons and duty-free (FACT; E099).
- MCS import sources 2021–24: stone from Canada 42%, Mexico 23%, The Bahamas 15%, Honduras 15%; S&G 90% Canada (FACT; E020).
- Answers: SUP (coastal import terminals by customs district).

### 2.5 BLS, BEA, EIA

**BLS PPI** (API v1 keyless at `api.bls.gov/publicAPI/v1/timeseries/data/`; www.bls.gov returns 403 to scripts) (FACT; E110). October 2026, preliminary:

| Series | Description | Oct 2026 | YoY |
|---|---|---|---|
| WPU1321 | Construction sand, gravel and crushed stone | 562.372 | +6.1% |
| PCU212321212321 | Construction S&G mining | — | +7.5% |
| PCU212312212312 | Crushed limestone | — | +5.5% |
| WPU1333 / PCU327320327320 | Ready-mix concrete | — | +2.4% |
| PCU324121324121 | Asphalt paving mixtures | — | +7.8% |
| WPU0581 | Asphalt | — | +28.3% |
| WPU057303 | No. 2 diesel | 643.175 | +115.2% |

- **Discontinued:** the industry PPIs 21231, 212311, 212313 and 212319 (with October 2025 data) and commodity 132101213 (granite) (FACT; E111).
- **Answers:** CST/CAL (escalation); VAL (price-path backtests).
- **Bias:** a January step; four-month revisions.

**QCEW** (`https://data.bls.gov/cew/data/api/{yr}/{q}/industry/{naics}.csv`; latest 2026 Q1; Q2 due 2026-12-02). In county × 6-digit, 684 of 697 rows for 212312 are suppressed, but establishment counts are kept (FACT; E112). Answers: SUP/DEM control counts by county.

**OEWS May 2025** (released 2026-05-15). NAICS 212300 heavy truck drivers (53-3032): 9,690 employed, mean wage $56,070. Crushing/grinding operators (51-9021): 2,570, mean $59,980 (FACT; E113). Answers: CST (labour rates).

**BEA county GDP (CAGDP2; 2024 data released 2026-02-05; 2025 data due 2026-12-02).** Mining is aggregated with oil and gas, so it is useless for aggregates supply (FACT; https://www.bea.gov/data/gdp/gdp-county-metro-and-other-areas). Answers: DEM context only.

**EIA.**
- Weekly on-highway diesel by PADD (API v2 `/v2/petroleum/pri/gnd/data/`, product EPD2D; DEMO_KEY works). Week of 2026-11-23: U.S. $5.695, Gulf Coast $5.294, California $7.436 (FACT; E115).
- Electric Power Monthly Table 5.6.A: U.S. industrial 9.52 ¢/kWh in September 2026 (FACT; E116).
- EIA-861 2025 final data released 2026-10-07 (FACT; E116).
- Tariff structures: OpenEI URDB (NREL; key; 500-record cap) (FACT; E116).
- Answers: CST (haul fuel by PADD; plant power by state and utility).

### 2.6 FHWA, BTS, DOT

**Freight Analysis Framework.**
- **FAF6** (ROSA P https://rosap.ntl.bts.gov/view/dot/92758; tool https://faf.ornl.gov/faf6/dtt_total.aspx): released 2026-07-31; 2022 only; tons and value; 134 domestic + 8 foreign zones; `tmiles` "planned" (FACT; E083–E084).
- **FAF5.7.1** (https://faf.ornl.gov/faf5/; `FAF5.7.1.zip`): 2017 base; final annual estimates 2018–2023 and preliminary 2024 (revised 2025-08-15); forecasts 2030–2050 with scenarios; 132 zones; tons, value, current value, ton-miles (FACT; E083).
- **Fields:** `fr_orig, dms_orig, dms_dest, fr_dest, fr_inmode, dms_mode, fr_outmode, sctg2, trade_type, tons, value, current_value, tmiles`.
- **Codes:** SCTG 11 Natural Sands; 12 Gravel and Crushed Stone (excludes dolomite and slate) (FACT; E084).
- **Network:** FAF5 highway network links (487,394) and truck assignments for 2017, 2022 and 2050 (FACT; E084).
- **Licence:** public domain.
- **Answers:** CAL (inter-zone aggregate flows by mode); DEM (zone consumption = inflow + intrazone).
- **Bias:** modelled, not observed; SCTG 11/12 flows are dominated by intrazone truck moves.

**NTAD** (https://geodata.bts.gov/; ArcGIS feature services). Layers (FACT; E093–E095):
- `NTAD_North_American_Rail_Network_Lines`: 302,774 links, edited 2026-10-20. Fields `FRAARCID`, `RROWNER1-3`, `TRKRGHTS1-9`, `TRACKS`, `STRACNET`.
- `..._Nodes`: 250,204.
- `NTAD_Rail_Yards`.
- `NTAD_National_Network`: the STAA large-truck network, 478,999 segments, edited 2025-04-07.
- `NTAD_National_Highway_Freight_Network`: edited 2026-05-13.
- USACE-hosted `Waterway_Networks`, `Link_Tonnages` (CY2023; 9 commodity groups), `Principal_Ports` (CY2023), `Locks`, and `Docks`. Docks has about 12k facilities with `COMMODITIES`, `RAILWAY_NOTE`, `HIGHWAY_NOTE` and depths; edited 2026-11-19.
- `NTAD_Intermodal_Freight_Facilities_*`: there is **no bulk/aggregate transload layer**.

Cadence is quarterly NTAD releases; licence is CC0/public domain. Answers: NET (routable rail/water/truck graph, terminals, Class I ownership); SUP (candidate rail-served quarries and water terminals).

**National Bridge Inventory.**
- The 2025 file (624,193 bridges) is FACT[U]; the page errored.
- The NTAD copy uses legacy items `OPEN_CLOSED_POSTED_041`, `POSTING_EVAL_070`, `OPERATING_RATING_064` (FACT; E096).
- SNBI: first submittals were 2026-03-15 in JSON. Posting fields `B.PS.01`, `B.EP.01–04`, load ratings `B.LR.01–08`. 2026–27 data are hybrid (FACT; E096).
- Answers: CON/NET (posted-bridge detours for 80,000-lb dump trucks).

**HPMS 2024 spatial** (data.transportation.gov `42um-tgh5`; published 2025-11-12). Fields `aadt`, `aadt_single_unit`, `aadt_combination`, `nn`, `nhfn` (FACT; https://data.transportation.gov/api/views/42um-tgh5.json). Answers: NET (congestion and truck-volume proxies for urban haul-speed penalties).

**Highway Statistics** (2024 edition; FACT[U]); **NHCCI 2.0** (`r94d-n4f9`; 2026 Q1 = 3.1348 with 2003 Q1 = 1; includes a "Base-Stone" component; about 2-quarter lag) (FACT; E096b). Answers: CAL/CST (highway cost escalation; base-stone price movement).

**Federal truck size and weight** (23 CFR 658.17): 80,000 lb gross; 20,000 lb single axle; 34,000 lb tandem; bridge formula W = 500(LN/(N−1) + 12N + 36) (FACT; E098). State non-Interstate limits and permits for heavier dump trucks are `→STATE`. Answers: CST (payload per truck).

**FMCSA Company Census** (data.transportation.gov `az4n-8mr2`; updated 2026-11-28). Fields include `crgo_bldgmat`, `crgo_construct`, `crgo_drybulk`, `power_units`, `phy_cnty`; there is no dump-body field. The file contains personal contact data, so drop those columns (FACT; https://data.transportation.gov/api/views/az4n-8mr2/columns.json). Answers: CST/SUP (hauler capacity by county).

### 2.7 Surface Transportation Board

**Public Use Waybill Sample.** https://www.stb.gov/reports-data/waybill/
- **Latest:** 2024 (zip 68 MB, posted 2026-04-30); 2025 returns 404 (FACT; E087).
- **Format:** 247-byte fixed-width; 5-digit STCC; origin/termination BEA area (2006 definitions); expansion factors (FACT; E088).
- **Sampling:** 1/5 for 1–15 cars; 1/4 for 16–60; 1/3 for 61–100; 1/2 for 101+.
- **Masking:** contract revenue masking on about 2/3 of records. The "three-FSAC rule" leaves about 45–50% of records with full geography (FACT; E088–E089).
- **STCC 14 in 2024:** 45,045 sampled waybills, 1.529 M carloads, 162.6 M tons, $3.38 B (FACT; E088).
- **Sub-codes:** 142xx crushed stone, 14411 sand, 14412 gravel (FACT[U]).
- **Answers:** CAL (rail length of haul and car type for stone); VAL (rail share).

**URCS** (2024 worktables; Phase III program `STBRailroadCostProgram_2006-2024.xlsm`) and **R-1** annual reports for 2025 (https://www.stb.gov/reports-data/economic-data/annual-report-financial-data/) (FACT; E089a). Answers: CST (variable cost per car-mile, unit-train cost).

### 2.8 U.S. Army Corps of Engineers

**Waterborne Commerce Statistics Center.**
- **Access:** https://ndc.ops.usace.army.mil/wcsc/webpub/. Years 2000–2024; CY2024 port JSON live; CY2024 manuscript and O-D files incomplete as of September 2026; CY2025 targeted for December 2026 (FACT; E090–E091).
- **Codes:** group 43 "Sand, Gravel, Stone, Rock, Limestone, Soil, Dredged Material"; 4310 Building Stone; 4322 Limestone; 4331 Sand & Gravel; 4335 Waterway Improvement Material; also 48 Slag and 52 Cement/Concrete/Lime (FACT; E090).
- **Answers:** CAL (barge-borne aggregates by port and waterway); SUP (river terminals).
- **Bias:** domestic movements are aggregated. Link tonnages lump commodities into 9 groups. Monthly indicators changed method in January 2026 (FACT; E091).

**Lock Performance Monitoring (Corps Locks hub)** https://ndc.ops.usace.army.mil/ords/f?p=108:1:::::: offers a monthly tonnage report (2021–2026, updated daily), an annual commodity report (2016–2025) and web services (FACT). Answers: CAL/VAL (seasonal barge flows; lock-closure shocks).

**Navigation Facilities (formerly Master Docks Plus; "Docks" layer)**: see §2.6. **Dredging Information System** https://ndc.ops.usace.army.mil/dis/ responds; contents not reviewed (FACT). This matters for dredged-sand competition (OPEN). USACE Regulatory (Section 404/10 permits for pit expansions into waters) is ORM2/RIBITS: FACT[U] and `→STATE` for public notices.

### 2.9 NOAA, FEMA, USDA, Interior land and marine agencies

**NOAA NCEI.**
- GHCN-Daily (https://www.ncei.noaa.gov/pub/data/ghcn/daily/; `ghcnd-stations.txt`, `ghcnd_all.tar.gz`).
- U.S. Climate Normals 1991–2020 (https://www.ncei.noaa.gov/products/land-based-station/us-climate-normals).
- Storm Events Database, now at https://www.ncei.noaa.gov/access/storm-events-database/; bulk CSVs `StormEvents_details-ftp_v1.0_d2026_c20261119.csv.gz` exist (FACT; E056).
- Billion-Dollar Disasters was retired in 2025 with 1980–2024 kept (FACT[U]; forestry R6).
- Answers: CAP/CON (workable days from precipitation, freezing and snow thresholds; weather shocks; seasonal shipments).

**FEMA NFHL.** ArcGIS REST https://hazards.fema.gov/arcgis/rest/services/public/NFHL/MapServer responds; MSC portal live (FACT). Answers: CON (floodway pits; plant siting; terminal flood risk). Bias: unmapped and old panels.

**USDA NRCS SSURGO / gSSURGO / gNATSGO via Soil Data Access.**
- `https://sdmdataaccess.sc.egov.usda.gov/Tabular/post.rest` accepts SQL; the latest `sacatalog.saverest` is 2026-10-26 (FACT; E036).
- National interpretations (`cointerp.mrulename`): "ENG - Construction Materials; Sand Source", "…; Gravel Source", "…; Roadfill", "…; Topsoil", plus state variants such as (MN), (OH), (NY) and "ENG - Source of Caliche (TX)" (FACT; E037).
- Classes (`interphrc`): Good / Fair / Poor / Not rated. Example: in Anoka County MN (MN003), Gravel Source components are Fair 6, Poor 146, Not rated 150 (FACT; E038).
- Answers: PRD (sand and gravel prospectivity at map-unit scale); CON (prime farmland, hydric soils).
- Bias: assessed to about 2 m depth (FACT[U]); component-level percentages; heavy SQL aggregates time out, so use per-area queries or gSSURGO bulk.

**BLM.**
- MLRS (https://mlrs.blm.gov/s/; mineral materials cases: sales contracts, free-use permits, community pits, material sites) is a live JavaScript application. Bulk GIS of mineral-materials cases: OPEN (BLM GBP hub https://gbp-blm-egis.hub.arcgis.com/ responds) (FACT).
- Public Land Statistics 2025 (https://www.blm.gov/sites/default/files/docs/2026-08/BLM-Public-Land-Statistics-2025.pdf), Table 3-20 "Disposition of Mineral Materials, FY2025", by state × material (sand and gravel, stone, clay…) × method (non-exclusive and exclusive sales, free use). Production reports total 2,436 contracts, 15,754,983 cy and $27,813,250; quantities are converted to cubic yards (FACT; E055).
- Answers: CST (royalty / in-place value in the West); SUP (federal pits).

**USDA Forest Service mineral materials.** No national public site dataset was found (OPEN; FACT[U] that FS administers common-variety sales under 36 CFR 228 Subpart C).

**BOEM Marine Minerals Information System.** https://mmis.boem.gov/ (linked from https://www.boem.gov/marine-minerals) (FACT). Offshore sand resource and borrow-area data. Relevant to beach nourishment and coastal fill, not to concrete aggregate (DESIGN: CON/SUP only for coastal fill scenarios).

### 2.10 SEC EDGAR

**APIs.**
- `data.sec.gov/submissions/CIK##########.json`, `/api/xbrl/companyfacts/…`, `/api/xbrl/frames/{taxonomy}/{tag}/{unit}/{period}.json`; nightly bulk `companyfacts.zip` and `submissions.zip`.
- Full-text search covers filings since 2001, including exhibits (`efts.sec.gov/LATEST/search-index?q=…&forms=…`).
- Limit: 10 requests/second, with a declared User-Agent; a request with no User-Agent gets 403 (FACT; E064–E065).

**S-K 1300.** Release 33-10570 (2018-10-31; 83 FR 66344). Compliance from fiscal years beginning on or after 2021-01-01 (FACT; E066).
- Item 1303 requires a map, 3-year production and summary tables by commodity and geography.
- Item 1304 location "accurate to within one mile" applies only to *material* properties.
- XBRL is not required for S-K 1300 (FACT; E066).

**Company disclosures (latest 10-K, all FACT; E060–E070, E118–E121):**

| Filer | Exhibit 96 | Reserve/production granularity | Facility counts | Exhibit 95 MSHA IDs |
|---|---|---|---|---|
| Vulcan (FY25; filed 2026-02-19) | none | 7 divisions × stone/S&G × proven/probable; production by division; owned 10.5 vs leased 6.1 Bt | 425 active aggregates facilities; 248 producing (204 stone, 44 S&G), 107 sales yards, 66 recycle/landfill; 71 asphalt, 76 concrete | none (61 rows, name + state) |
| Martin Marietta (FY25; 2026-02-19) | none | 4 divisions × crushed/S&G; ASP per division; ~85 years | 400 quarries/mines/yards in 28 states; 89 yards; 13 underground; 67 RMC; 45 HMA | 214 IDs, 100% match; 213 controller = MLM |
| Knife River (FY25; 2026-02-20) | none | 3 regions with site counts 71/35/102 | 208 aggregates sites; 135 RMC; 55 HMA; 14 states | 47 IDs (`SS-NNNNN`), 100% match |
| CRH (FY25; 2026-02-18) | none | US aggregates 18,344 Mt; 736 US pits/quarries; 88 years; extraction 204.5 Mt (2025) | 3,961 locations | 1,016 IDs, 100% match; 625 now Abandoned |
| Amrize (FY25; 2026-02-18) | none | US 3,573 Mt; 147 US sites; 58 years | 467 aggregates ops; 273 RMC; 50 HMA; 18 cement plants; 143 terminals | none |
| Arcosa (FY25; 2026-02-27; acquired by CRH 2026-10-23 at $150/share) | none | Texas / other / specialty | 52 natural aggregates ops + 11 specialty | 56 IDs, 100% match; 48 now CRH |
| Eagle (FY to 3/2026; 2026-05-19) | none | by named location (6 aggregates areas); 205.7 Mt | XBRL `exp:ReadymixPlants` 25, `exp:AggregatesProcessingPlants` 7 | 17 IDs, 100% match |
| US Lime & Minerals | 96.1–96.4 (4 lime properties) | per property, with years of life | — | — |
| Summit (last 10-K FY23; private since 2025-02-10) | none | segment | facility counts **by state** (S&G 107, hard rock 125, cement 11, RMC 92, HMA 29) | — |
| Titan America (F-1, 2025) | 96.1 Pennsuco FL, 96.2 Roanoke VA, with coordinates | per property | — | — |

Q3 2026 prices:
- Vulcan freight-adjusted aggregates price: $22.84/t (DR2:15 confirmed).
- Martin Marietta reported ASP: **$22.41/t**, not the $23.48 in DR2:15. Organic ASP was +1.0%, which implies about $23.47 (FACT; E069–E070).

Answers: OWN (attested mine lists); CAL (regional reserves, shipments, price per ton); VAL (company-region shipment backtests).

### 2.11 DOJ, FTC and state-AG merger enforcement (local market definitions)

Search entry points: FTC https://www.ftc.gov/legal-library/browse/cases-proceedings (FACT); DOJ case pages at `https://www.justice.gov/atr/case/<slug>` load, but the DOJ index pages returned 403 (FACT; E071). All rows below are FACT (E071–E082) unless marked.

| # | Matter (agency; docket) | Dates | Product market | Geographic market | Divested assets → buyer |
|---|---|---|---|---|---|
| 1 | US v. Florida Rock / Harper Bros. (DOJ; M.D. Fla. 99-516-CIV-J-20A) | complaint 1999-05-26; FJ 1999-10-13 | aggregate for asphalt concrete and ready mix (FDOT/ASTM) | SW Florida: Charlotte, Lee, Collier, south Sarasota | Alico Road quarry; Palmdale sand mine → OPEN |
| 2 | US v. Cemex & Rinker (DOJ; D.D.C. 1:07-cv-00640) | amended complaint 2007-05-02; FJ 2007-08-31 | DOT-spec aggregate; ready mix; block | aggregate: Tucson; RMC: 5 FL metros + Flagstaff, Tucson | Ina and Green Valley aggregate plants; 31 RMC; 6 block plants → OPEN |
| 3 | US v. Vulcan & Florida Rock (DOJ; D.D.C. 1:07-cv-02044) | complaint 2007-11-13; FJ 2008-04-28 | coarse aggregate | NW/W/SW/S/SE Atlanta; Columbus GA; Chattanooga; South Hampton Roads | 6 GA/TN quarries → Martin Marietta (swap); Richmond quarry and Gilmerton yard → OPEN |
| 4 | US & Texas v. Martin Marietta & TXI (DOJ; D.D.C. 1:14-cv-01079) | 2014-06-26; FJ 2014-09-30 | Texas DOT-qualified aggregate | Dallas area | North Troy quarry (Mill Creek OK) + Dallas and Frisco rail yards → Vulcan (FACT[U]) |
| 5 | US & Tennessee v. Vulcan / Aggregates USA (DOJ; D.D.C. 1:17-cv-02761) | 2017-12-22; FJ 2018-04-06 | TDOT- and VDOT-qualified coarse aggregate | Knoxville; Tri-Cities TN; Abingdon VA | 14 quarries, a plant, 2 yards → Blue Water Industries |
| 6 | US & Maryland v. Martin Marietta / Bluegrass (DOJ; D.D.C. 1:18-cv-00973) | 2018-04-25; FJ OPEN | GDOT- / MDOT-qualified aggregate | Forsyth / North Fulton GA; Washington County MD | Forsyth quarry lease → Midsouth Paving; Beaver Creek → Laurel Sand & Gravel |
| 7 | US v. CRH / Pounding Mill (DOJ; D.D.C. 1:18-cv-01473) | 2018-06-22; FJ 2018-11-28 | WVDOT aggregate; WVDOT asphalt (vertical theory) | Wyoming, Raleigh, Mercer, Summers Counties WV | Rocky Gap quarry (VA) → Salem Stone. WV AG objected and sued separately (Kanawha Co. 17-C-41) |
| 8 | In re CRH / Ash Grove (FTC; C-4653) | proposed 2018-06-14; final 2018-08-03 | cement; S&G; crushed limestone | Montana; Omaha/Council Bluffs; Johnson County KS | Trident cement → GCC; Omaha S&G → Martin Marietta; Olathe and Louisburg quarries + HMA → Summit |
| 9 | In re Cemex / RMC (FTC; C-4131) | 2005 | ready mix (order defines aggregates) | Tucson | 5 RMC plants → CalPortland |
| 10 | In re Lafarge / Blue Circle (FTC; C-4014) | 2001 | cement; lime (no aggregates) | Great Lakes; Syracuse | cement → Votorantim |
| 11 | In re Holcim / Lafarge (FTC; C-4519) | 2015 | portland and slag cement (no aggregates) | 12 regional | cement plants and terminals |
| 12 | FTC v. Heidelberg / Lehigh–Keystone (FTC; Docket 9402) | 2021, abandoned (FACT[U]) | cement | E. PA / W. NJ | — |
| 13 | US & California v. Taiheiyo / CalPortland (buying Vulcan CA ready mix) (DOJ; D.D.C. 1:26-cv-01783) | 2026-05-21; CIS 2026-06-05; FJ OPEN | ready-mix concrete | San Diego County | Escondido, Oceanside, Lakeside plants + 15 trucks → Holliday Rock; Vulcan aggregate supply contract up to 12 months + 180 days |
| 14 | NJ AG v. CRH & Arcosa (state; D.N.J. 2:26-cv-13625) | 2026-10-20; approved 2026-10-22 | NJDOT-approved HMA | Mercer, Hunterdon, Somerset, Middlesex, Monmouth | 5 HMA plants → acquirer TBD. DOJ referral reported only by a law firm (FACT[U]; consistent with DR1:226) |

No public action was found (FACT[U] absences, not proven negatives) for Vulcan/CalMat (1999), Hanson/Pioneer (2000), Martin Marietta/Lehigh West (2021), Vulcan/U.S. Concrete (2021), Quikrete/Summit (HSR waiting period expired 2025-01-07; FACT), Vulcan/Wake Stone (2024), Knife River/Strata (2025), Heidelberg/Giant (2025), Amrize/PB Materials (2026), or the Martin Marietta–Quikrete exchange (closed 2026-02-23; FACT).

Answers: VAL (named markets with 2–4 qualified competitors; the simulator's market-power layer must reproduce these); CON (DOT qualification; vertical foreclosure); CST (entry cost and time).

### 2.12 Federal spending

**USAspending.gov API** (`/api/v2/search/spending_by_award/`; keyless; awards since FY2008) (FACT; E117). FHWA program 20.205 money flows to state DOTs with a null county. Project-level highway demand is therefore `→STATE` DOT lettings.

**SAM.gov / FPDS:** FPDS ezSearch was decommissioned 2026-02-24. The SAM Contract Awards API needs a Login.gov account (FACT; E117).

Answers: DEM (federal construction, e.g. military, USACE and federal buildings, NAICS 236/237) by place of performance.

### 2.13 Open geospatial and plant-location sources

**OpenStreetMap** (ODbL 1.0).
- Taginfo (data to 2026-11-28): 255,481 `landuse=quarry` objects worldwide; `resource=aggregate` 17,368, `sand` 4,527, `gravel` 3,038, `limestone` 2,209; `product=concrete` 716 (FACT; E046).
- Overpass (U.S., base 2026-11-28):
  - 19,032 quarry ways and relations; with `resource` 2,927; with `operator` 1,104; with `name` 3,410.
  - 27,648 quarry nodes, of which 24,361 carry `gnis:feature_id`.
  - `industrial~concrete|asphalt`: 774; `man_made=works`+`product~concrete|asphalt`: 98 (FACT; E047–E048).
- Answers: SUP (footprints, haul roads, gates via `highway=service` crossing quarry boundaries); NET (local roads).
- Licence: ODbL share-alike applies to derived *databases* (FACT; E049).

**Overture Maps.** Latest release 2026-11-18.0, schema v2.0.0. Next releases 2026-12-16 and 2027-01-20 (FACT; E049a). Licences: Base, Buildings and Transportation are ODbL (OSM-derived); Places is CDLA Permissive 2.0 (Meta, Microsoft) (FACT; E049b). Answers: DEM (business places such as concrete suppliers and contractors); SUP (place names at quarries). Whether the places taxonomy has quarry or concrete categories is OPEN.

**Microsoft USBuildingFootprints** (GitHub; last pushed 2024-11-07; ODbL per README, FACT[U]; repository existence FACT). Answers: scale-house and plant-building detection; residential encroachment (CON).

**Imagery.**
- NAIP: 2025 acquisition complete; 2026 partial (FACT[U] via forestry R6, verified 2026-11-27).
- Sentinel-2: 10 m; Copernicus free licence with attribution (FACT[U]).
- Landsat Collection 2 and HLS v2.0 (FACT[U]).
- Answers: CAP/VAL (footprint change detection; new-pit emergence; stockpile presence).

**HIFLD.** https://www.dhs.gov/gmo/hifld (updated 2025-09-04) describes only HIFLD Secure (GII account plus DUA via Login.gov). The open hub `hifld-geoplatform.opendata.arcgis.com` returns an ArcGIS Hub "status 404" site object (FACT; E052–E053). Former open layers must be sourced from origin agencies (NTAD, USGS, EPA). The 2003 USGS mine-plant file was the origin of HIFLD's mines layer (FACT[U]).

**Industry plant lists.**
- NRMCA (https://www.nrmca.org/ responds) runs plant certification. Its public certified-plant list and terms are FACT[U].
- NAPA and state asphalt associations publish member plant lists of uneven completeness (FACT[U]).
- Treat these as VAL samples, not censuses (DESIGN).

---

## 3. Join and entity-resolution design: the physical-site spine

Every element in this section is a **DESIGN** unless it is labelled otherwise. The aim is the asset database of PROMPT §26: physical sites kept distinct from legal entities, registrations, permits and offices, with ownership preserved as effective-dated intervals.

### 3.1 Entity model

| Entity | Key | Source(s) | Notes |
|---|---|---|---|
| `PhysicalSite` | `site_id` (internal, stable) | derived | Types: quarry, pit, dredge, plant-only, sales yard, rail terminal, water terminal, recycle yard, RMC plant, HMA plant, cement/lime plant. Geometry: footprint polygon(s), plant point, truck gates, rail/water access points. Status intervals. |
| `Registration` | `msha_mine_id` | MSHA Mines | Many registrations map to one site over time. `PORTABLE_OPERATION=Y` registrations become `EquipmentSpread` entities with `hosted_at(site_id, start, end)` intervals. |
| `RegistryRecord` | `frs_registry_id` | EPA FRS | Carries the program-ID crosswalk (NPDES, ICIS, AIR, EIS, TRIS, OSHA-OIS). |
| `Permit` | `(authority, permit_id)` | ICIS-NPDES; MSGP NOI; EIS/ICIS-Air; BLM MLRS serial; USACE 404; state mining permit (`→STATE`) | Effective dates; permitted acreage and throughput where public; conditions such as hours, blasting and truck routes (`→STATE`). |
| `Parcel` | `(county_fips, apn, vintage)` | `→STATE` county GIS | Owner of record versus operator; leases are rarely recorded. |
| `MapFeature` | `(osm_type, osm_id, version)`; Overture GERS ID; building ID | OSM, Overture, Microsoft | Licence tag per feature (ODbL versus CDLA versus public domain). |
| `LegalEntity` | MSHA `OPERATOR_ID`; SEC CIK; state corporate ID (`→STATE`) | MSHA, EDGAR | The operator is the legal entity. |
| `Controller` / `Parent` | MSHA `CONTROLLER_ID` → canonical parent | MSHA history, SEC Exhibits 21/95 | Alias table needed (§3.4). |
| `OwnershipInterval` | `(site_id, entity_id, role, start, end)` | MSHA history, SEC 8-K, DOJ final judgments | Roles: owner, operator, controller, lessor, lessee. Each interval carries source and confidence. |
| `Observation` | `(site_id, metric, period, value, unit, source, label)` | MSHA hours, imagery change, USGS state totals (allocated) | Units fixed per metric (§4 T16). |

### 3.2 Link rules and confidence grades

| Link | Method | Grade if matched | Evidence today |
|---|---|---|---|
| MSHA ID ↔ SEC Exhibit 95 | exact ID after normalising `SS-NNNNN` → `SSNNNNN` | **A** | 100% of 214 / 1,016 / 56 / 47 / 17 IDs matched (FACT; E067–E068) |
| MSHA ID ↔ MSHA history | exact | A | same file family |
| FRS registry ↔ program IDs | FRS `PROGRAM_FILE` | A | (FACT; E042) |
| MSHA ↔ FRS / ICIS-NPDES / ICIS-Air | spatial ≤1.5 km, same county, SIC 142x/144x or NAICS 21231x/212321, and name or operator token similarity (Jaro-Winkler ≥0.85 on normalised names) | B if all hold; C if spatial + SIC only | no MSHA program in FRS (FACT; E043) |
| MSHA point ↔ OSM quarry polygon | point-in-polygon, or ≤250 m to the boundary with no competing polygon | B; A if OSM `operator`/`name` matches | 19,032 U.S. polygons (FACT; E047) |
| OSM polygon ↔ imagery footprint | NLCD class 31 and Sentinel-2 bare-soil mask overlap ≥50% | B (existence), C (extent) | (DESIGN) |
| Site ↔ parcel | footprint overlay, largest-overlap parcels (`→STATE`) | B | — |
| Site ↔ DOJ divested asset | name + county + buyer, from final judgment text | A for named quarries/yards | (FACT; E072–E082) |
| Site ↔ USACE dock | ≤1 km, `COMMODITIES` contains stone/sand/gravel/limestone | B | (FACT; E095) |
| Site ↔ rail | NARN link ≤500 m plus an OSM `railway=spur/siding` inside or touching the footprint | B; C without a spur | (FACT; E093) |

Grades:
- **A:** deterministic key.
- **B:** two independent agreeing signals.
- **C:** one signal.
- **D:** county-level only, or MSHA coordinates with ≤2 decimals (240 IDs; FACT; E007).
- **E:** unresolved.

HYPOTHESIS: these thresholds give ≥95% precision for grade B. Test: hand-label 200 MSHA aggregates IDs across GA, TX, MN and PA against NAIP imagery, OSM and company web pages, then measure precision and recall per rule.

### 3.3 Physical-site clustering

1. **Fixed registrations.** Non-portable MSHA IDs that fall in the same OSM quarry polygon, or within 500 m, *and* share a controller form one `PhysicalSite` with multiple registrations. Examples are a quarry plus a separately registered mill or a sand plant. This implements DR1:306, "multiple MSHA IDs or permits at one operation should map to one site_id".
2. **Facility-type IDs.** Stone has 162 and S&G has 23 (FACT; E003–E004). These are plants without a pit. Cluster them to the nearest pit with the same controller within 3 km (grade C). Otherwise model them as stand-alone processing or yard sites.
3. **Portable spreads.** 2,963 S&G and 1,059 Stone IDs (FACT; E006).
   - Attach to a host site when the portable's coordinates fall inside a host polygon with the same controller, or when `DIRECTIONS_TO_MINE` names a host pit.
   - Otherwise keep them as county-level floating crushing capacity.
   - Hosting intervals are the portable's status intervals.
   - HYPOTHESIS: most portable S&G IDs are seasonal contractor or county-road pits. Test: share of portable IDs with `COMPANY_TYPE` = Sole Proprietor, or with a government controller, versus fixed IDs.
4. **Yards and terminals are mostly absent from MSHA.** In 2025 only 3 aggregates mine IDs reported subunit 17, "independent shops or yards" (FACT; E017). That MSHA does not cover off-site distribution yards is FACT[U]. Build them from the following, treating the company and USGS counts as control totals and the locations as OPEN:
   - USACE Docks (FACT; E095);
   - NTAD rail yards and NARN sidings;
   - OSM `landuse=industrial` with aggregate names;
   - SEC counts (Vulcan 107 sales yards; Martin Marietta 89 yards; FACT; E060–E061);
   - USGS counts (389 stone and 319 S&G yards in 2023; FACT; E022).
5. **Abandoned registrations.** Keep abandoned registrations, such as the 625 abandoned IDs in CRH's Exhibit 95 (FACT; E068), as historic sites. They serve as reserve-exhaustion and closure-rate evidence and as reclamation-option priors.

### 3.4 Effective-dated ownership

- **Alias table.** Map controller-name variants to canonical parents. Examples: "Legacy Vulcan Corp (Form:Vulcan Materials Co)" (516 history rows) → Vulcan; "Martin Marietta Materials Inc et al" → Martin Marietta; "CRH PLC et al" and "Trap Rock Industries Inc; CRH PLC" → CRH with a JV flag (FACT; E030). Each alias row carries a source and a reviewer.
- **Interval normalisation.** Within each mine, collapse duplicate open intervals for the same canonical parent to the earliest start. Where open intervals exist for *different* parents, flag a conflict, as at mine 3304195 (FACT; E033).
- **Corporate-event override.** For each acquisition close date taken from an SEC 8-K, re-parent every mine whose controller was the target at that date, whatever MSHA shows later.
  - Summit → Quikrete, 2025-02-10: 57 MSHA aggregates IDs still show Summit (FACT; E062).
  - Arcosa → CRH, 2026-10-23: 31 of 32 already show CRH (FACT; E031, E063).
  - Martin Marietta ↔ Quikrete asset exchange, closed 2026-02-23 (FACT[U] via the DOJ pass).
- **Divestiture events.** DOJ final judgments name assets and buyers. Model each as a point event at final judgment or closing, for example North Troy quarry → Vulcan in 2014 (FACT[U]) and Rocky Gap → Salem Stone in 2018 (FACT; E076).
- **Lag model.** Store `msha_controller_lag_days` per event as a calibration target for an "ownership observability" noise model in the gym. The two observations so far bracket it: under 35 days and over 640 days.

### 3.5 Truck gates and access

1. Candidate gates are points where OSM `highway=*` ways cross the quarry polygon boundary. Rank them by road class (prefer ≥ `tertiary` connection within 2 km).
2. Boost a candidate when a small building footprint (Microsoft/Overture) sits within 100 m inside the boundary on that road; this is the likely scale house.
3. Cross-check with `DIRECTIONS_TO_MINE`, which is populated for 4,333 of 4,334 Stone and all 6,029 S&G active/intermittent IDs (FACT; computed from E002 file). Parse road names and distances from the nearest town.
4. Check NBI posted bridges and the NN/NHFN networks on the first 10 km of the route, which flags restricted gates (FACT; E094, E096).
5. Never use office or mailing addresses (`AddressofRecord`, FRS mailing) as delivery origins. This follows PROMPT §26.
6. TARGET: at least 90% of active fixed Stone sites with an A or B gate by M1, audited on a 200-site sample.

### 3.6 Building the national supply-node inventory

1. **Seed.** Take every MSHA ID with canvass Stone or S&G and status Active, Intermittent, Temporarily Idled or NonProducing: 4,334 + 6,029 active/intermittent, plus 592 temporarily idled and 19 non-producing (FACT; E003–E004).
   - Tag dimension stone (1411xx) and cement/lime (3241/3274) as non-aggregate. Keep them as competing land and rock users and as captive limestone.
2. **Cluster** into `PhysicalSite`s (§3.3). Attach OSM, Overture and imagery footprints. Grade every link (§3.2).
3. **Products.**
   - Start from the SIC suffix (limestone, granite, traprock, sandstone, basalt…) and SGMC lithology at the footprint.
   - For pits, add SSURGO Sand/Gravel Source ratings around the footprint (FACT; E037–E038).
   - Add state DOT approved-source lists (`→STATE`) for qualification.
   - The product slate (clean stone, base, screenings, manufactured sand, concrete sand) is a latent mix with priors by rock type (DESIGN). USGS end-use shares by state are too "unspecified" to pin it (FACT; E024).
4. **Activity → tons.**
   - Use MSHA quarterly hours by subunit: pit (03), mill (30), dredge (06), office (99).
   - Prior throughput per hour: crushed SICs 1422/1423/1429 logged 99.4 M hours in 2025 across 3,410 IDs; S&G logged 66.8 M hours (FACT, computed; E013). National construction tons ÷ hours gives about 11–12 t/h for crushed stone and about 13 t/h for S&G (HYPOTHESIS; E015).
   - Fit state × canvass × size-class multipliers so that state sums reproduce USGS MIS quarterly state totals. Hold out 2025–2026 quarters for validation, knowing the targets are partly hours-derived (§4 T2).
   - Second, independent check: imagery and lidar excavated-volume change × density (HYPOTHESIS; test on 30 sites with two 3DEP epochs).
5. **Capacity.** TARGET ranges: annual tons at 1.3–2.0× observed peak-quarter run-rate (DESIGN prior). Bound them with shift structure (`PROD_SHIFTS_PER_DAY`, `HOURS_PER_SHIFT`, `DAYS_PER_WEEK`) and with permitted limits from `→STATE` permits. Never treat permitted capacity as shipments (PROMPT §25).
6. **Ownership.** Effective-dated, per §3.4. Override public-company mines with Exhibit 95 lists and close them against the SEC facility counts (e.g. Martin Marietta's 400 sites; Knife River's 208).
7. **Access.** Gates (§3.5); rail (NARN plus spur); water (USACE Docks); posted bridges (NBI); urban congestion (HPMS AADT and truck AADT).
8. **Reserves.** Unknown at site level (§4 T12). Use priors from SEC regional reserve-to-production ratios: CRH U.S. 88 years, Amrize 58 years, Martin Marietta about 85 years (FACT; E061, E119–E120). Scale them by footprint headroom (parcel minus disturbed area) and lithology thickness (DESIGN).
9. **Coverage report.** Publish counts by state × grade with the MSHA universe as the denominator. Do not present a partial map as a census (PROMPT §26).

### 3.7 Building the county-level demand model

1. **Demand nodes.**
   - RMC and HMA plants come from EIS/NEI and ICIS-Air NAICS 327320/324121 points plus OSM/Overture places. Control them to CBP 2023 and QCEW county establishment counts; QCEW counts survive suppression (FACT; E104, E112).
   - Precast and block plants come from NAICS 327331/327390 on the same route (FACT[U]).
   - Highway projects come from `→STATE` DOT lettings and from FHWA apportionments (Highway Statistics).
2. **Drivers, county × month.**
   - Permitted housing units and values (BPS county files; FACT; E109).
   - Population and growth (PEP Vintage 2025).
   - Nonresidential activity proxied by permits value, QCEW construction employment and VIP national nonresidential trends (FACT; E108).
   - Highway spending, state-allocated (`→STATE`).
   - Federal awards (USAspending, place of performance).
3. **Intensity.** Fit tons per unit driver at state level against the USGS state totals for 1971–2023 and MIS 2025–2026 (FACT; E021, E026). Example: tons per new housing unit, per $ of highway outlay and per capita for maintenance. Downscale to counties with the driver shares. Hold out 2019–2023 states for backtest.
4. **Spatial balance.**
   - Treat state "sold or used" totals as production, not consumption.
   - Convert production to consumption with FAF5.7.1 (2018–2024) and FAF6 (2022) SCTG 11/12 inter-zone flows by mode (FACT; E083–E084), WCSC barge flows (codes 4322/4331; FACT; E090), PUWS STCC 142/144 rail lanes (FACT; E088) and imports by customs district (FACT; E099).
5. **Delivered-cost catchments.**
   - Truck cost per ton-mile from EIA PADD diesel (weekly; FACT; E115), OEWS driver wages (FACT; E113), VIUS dump-truck payload and empty-backhaul shares (FACT; E097) and 23 CFR 658.17 payload limits (FACT; E098). Urban congestion penalties from HPMS.
   - Rail cost from URCS (FACT; E089a). Barge cost: OPEN.
   - Calibrate distance decay to the 2022 CFS SCTG 11/12 distance bands (great-circle; FACT; E086). Validate against DOJ market statements: rail yards fed from 100–200 miles; WV customers effectively limited to 3 qualified sources; "more than a few miles" makes freight significant (FACT; E073, E075–E076).
6. **Prices.**
   - State unit values from the USGS series (FACT; E021) and the national 2022 Economic Census unit values in short tons (FACT; E103), escalated with WPU1321 and the 212312/212321 PPIs (FACT; E110).
   - Company ASPs are portfolio averages (FACT; E069–E070).
   - DOT bid tabs include freight, placement and margin (`→STATE`; PROMPT §25).

### 3.8 Minimal data dictionary (core columns)

| Table.column | Type | Source | Label policy |
|---|---|---|---|
| `site.site_id` | text (ULID) | internal | DESIGN |
| `site.type` | enum | derived | grade A–E |
| `site.footprint` | multipolygon (EPSG:4326) + `footprint_src` | OSM / imagery / parcel | licence tag |
| `site.gate[]` | point + `gate_grade` | §3.5 | grade |
| `registration.msha_mine_id` | char(7) | MSHA | FACT |
| `registration.portable` | bool | MSHA | FACT |
| `registration.sic6`, `canvass` | text | MSHA | FACT |
| `ownership.parent_id`, `role`, `start`, `end`, `src`, `grade` | — | MSHA / SEC / DOJ | effective-dated |
| `permit.authority`, `permit_id`, `type`, `start`, `end`, `limits_json` | — | EPA / state / BLM | FACT/FACT[U] |
| `obs.hours_q` | int (hours) | MSHA quarterly | FACT |
| `obs.tons_q_est` | float (metric t) + CI | model | HYPOTHESIS |
| `obs.capacity_tpy` | range (metric t) | model | TARGET range |
| `obs.reserve_t` | range or NULL | model | unknown → NULL, never 0 |
| `access.rail`, `water`, `truck_net` | struct | NTAD / USACE | grade |
| `src.snapshot` | date + file hash | every ingest | — |

### 3.9 Maintenance and change detection

| Cadence | Task |
|---|---|
| Weekly (after Friday) | Diff MSHA Mines and Controller History: new IDs, status flips, controller changes. Each change opens a review event. |
| Quarterly | Ingest MSHA hours (expect about 8-week lag; E016); USGS MIS (about 3-month lag; E026); NTAD release. |
| Monthly | Overture release (E049a); OSM planet diff for `landuse=quarry` edits. |
| Annually | SEC 10-K and Exhibit 95 lists (February–May); CBP, QCEW, BPS annual; FAF, CFS, WCSC, PUWS releases. |
| Continuous | DOJ/FTC/NAAG case pages. |

All raw snapshots are stored immutably with hashes (DESIGN). Conflicts are resolved in this order: deterministic key, then filer-attested, then regulator-recorded, then imagery-observed, then community map. Every disagreement is logged rather than overwritten.

---

## 4. Traps and OPEN questions

### 4.1 Traps

- **T1. MSHA "production" is coal.** 30 CFR 50.30(b) asks only coal operators for production (FACT; E010). 113 of 589,105 metal/nonmetal annual rows carry non-zero values (FACT; E012). Never read `COAL_PRODUCTION` as aggregate tons (DR1:255; PROMPT §25).
- **T2. USGS tonnage is not independent of MSHA hours.**
  - Nonrespondents are estimated "based on the Mine Safety and Health Administration worker hours" (FACT; E021).
  - In 2022, "Unspecified, estimated" tonnage was 25% of crushed stone and 53% of construction S&G (FACT; E024).
  - MCS employment is MSHA data (FACT; E020).
  - Rule: an MSHA-hours model "confirmed" by USGS state totals has passed a consistency check, not a validation. Validation needs imagery, lidar, SEC or FAF evidence.
- **T3. End use is mostly unobserved.** In 2022, 58% of crushed stone and 75% of S&G tonnage had unspecified end use in the state table (FACT; E024). The 2025 MCS end-use shares (42/20/12/9 for S&G) are national survey-respondent shares (FACT; E020).
- **T4. Mine ID ≠ site.** About 49% of active/intermittent S&G IDs and 24% of Stone IDs are portable (FACT; E006). "Facility" type IDs are plants. One quarry may carry several IDs.
- **T5. The controller field lags deals and is noisy.**
  - Summit still appears 21 months after the Quikrete close; Arcosa shows CRH within 5 weeks (FACT; E031, E062).
  - Overlapping intervals and name variants are common (FACT; E030, E033).
- **T6. Header and format quirks in MSHA files.**
  - File headers differ from the definition files (FACT; E011).
  - Files are pipe-delimited with quotes and CRLF, and need latin-1 decoding (FACT; E002).
  - Coordinates have no stated datum. About 240 active aggregates IDs have ≤2-decimal coordinates (FACT; E007).
- **T7. The "Stone" canvass is not "crushed stone."** It includes 736 dimension-stone IDs, 97 cement and 70 lime (FACT; E005). USGS crushed-stone totals include 17% cement and 6% lime use (FACT; E019).
- **T8. FRS is not a mine census.** It carries no MSHA linkage, has thin SIC coverage and mostly geocoded address points (FACT; E043). FRS coordinates often point at offices or road frontage.
- **T9. OSM legacy imports.** 88% of U.S. quarry nodes are GNIS imports of historic topo features (FACT; E048). Most polygons lack resource, operator and name tags (FACT; E047). ODbL share-alike applies to derived databases (FACT; E049).
- **T10. Waybill revenue is masked and geography is withheld** (FACT; E088–E089). Use PUWS for lanes and length of haul, and URCS for cost. The 2024 PUWS also uses 2006 BEA areas.
- **T11. Freight frameworks changed base.**
  - FAF6 is 2022-only, with 134 zones and no ton-miles. FAF5.7.1 has a 2017 base with 132 zones (FACT; E083–E084).
  - CFS 2022 distance is great-circle where 2017 was routed (FACT; E086).
  - CFS excludes construction establishments and captive contractor pits (FACT; E085), so aggregates flows are undercounted.
  - SCTG 12 excludes dolomite and slate (FACT; E084).
- **T12. No site-level reserves from the SEC.** None of the aggregates majors has a material property or files Exhibit 96, and S-K 1300 is not in XBRL (FACT; E060–E066). Reserve tables are by division. Item 1304's one-mile location applies only to material properties.
- **T13. Company prices are not market prices.**
  - Vulcan's $22.84 is freight-adjusted; Martin Marietta's $22.41 is reported ASP (FACT; E069–E070).
  - The DR2:15 figure of $23.48 for Martin Marietta is not the reported ASP.
  - Mix, geography and freight treatment differ by company (DR2:15).
- **T14. County statistics are suppressed or missing.**
  - CBP county cells omit most NAICS 212312 establishments (572 of 1,376) (FACT; E104).
  - QCEW county 212312 rows are 98% suppressed (FACT; E112).
  - CBP 2024 is unreleased, and Census API keys are now required (FACT; E100–E101).
  - Rule: suppressed means unknown. Never impute 0 (PROMPT §28 standards).
- **T15. Discontinued price series.** The 212313 and 212319 PPIs were discontinued (FACT; E111). Use WPU1321 and the 212312 index as proxies, with a structural-break flag.
- **T16. Units.**

  | Source | Unit |
  |---|---|
  | USGS, HTS trade | metric tons |
  | Economic Census, most 10-Ks, PUWS | short tons |
  | BLM Public Land Statistics | cubic yards |
  | Ready-mix (Economic Census) | cubic yards |

  Store one canonical unit (metric t) and the original unit with a conversion factor (DESIGN).
- **T17. The diesel regime shift in 2026.** Retail diesel rose $1.864/gal YoY to $5.695, and the diesel PPI was up 115% (FACT; E110, E115). Freight decay fitted on 2017–2024 data will understate 2026 freight shares. Keep diesel as an explicit state variable.
- **T18. Retired or relocated platforms.**
  - HIFLD Open is gone (FACT; E052–E053).
  - EJScreen was removed from epa.gov (FACT; E051).
  - Storm Events moved (FACT; E056).
  - MRDS has been frozen since 2011 (FACT; E034a).
  - FPDS ezSearch was decommissioned (FACT; E117).
  - Rule: pin snapshot URLs and hashes.
- **T19. MSGP data are frozen** after the 2021 permit's expiry (FACT; E041, E044). EPA covers only non-delegated areas. Stormwater NOIs are not a national census.
- **T20. Bridge inventory schema change.** SNBI item codes replace legacy NBI items, and 2026–27 data are hybrid (FACT; E096). A crosswalk is required for posting status.
- **T21. Revisions.** MCS 2024 S&G was 880 Mt against 967 Mt in 2023 (FACT; E020). MIS revises prior quarters (FACT; E026). The PPI revises for 4 months (FACT; E110). Store the vintage with every number.
- **T22. Installed bid prices ≠ quarry prices.** DOT bid items bundle freight, placement and margin (PROMPT §25; `→STATE`).
- **T23. Permitted capacity, hours, stockpile imagery and equipment ratings are not shipments** (PROMPT §25). Imagery shows *presence and volume change*, not sales.
- **T24. Exhibit 95 lists include abandoned mines and omit some.** CRH's list has 625 abandoned IDs. Vulcan's and Amrize's lists carry no IDs (FACT; E067–E068). Do not treat Exhibit 95 as a complete active-site list.
- **T25. Industrial versus construction sand.** HTS 2505.10 and MSHA SIC 1446 (Nonmetal canvass) are industrial or frac sand. Exclude them from construction aggregates (FACT; E099; DR2:5).

### 4.2 OPEN questions

- **O1.** Exact 2026 quarter coverage and lag of `MinesProdQuarterly` (median-ratio inference E016). Read the file's max `CAL_QTR`.
- **O2.** Does the 2026 USGS "Mines, smelters, refineries…" release include any construction aggregates (E029)? Is a USGS aggregates site-level public layer planned?
- **O3.** Release dates for USGS MIS 2026 Q3 and for the 2024 Minerals Yearbook crushed-stone tables. Will the Aggregates Time Series be extended past 2023?
- **O4.** What caused the 2024 S&G step from 967 to 880 Mt in the MCS (E020): method change or real decline?
- **O5.** Exact MSHA jurisdiction over off-site sales yards and rail/barge terminals (MSHA–OSHA Interagency Agreement). Which yards appear as MSHA IDs?
- **O6.** Coordinate datum and capture method for MSHA lat/long (NAD27, NAD83 or WGS84; GPS or map).
- **O7.** The national share of FRS registry IDs with SIC 142x/144x compared with MSHA counts, measured beyond RI and VT. Run the national `SIC_FILE`.
- **O8.** EIS/NEI 2023 point-source completeness for NAICS 327320/324121 by state, compared with CBP counts.
- **O9.** Census API key procurement without personal data: an organisational key, or bulk-file-only pipelines (`www2.census.gov`).
- **O10.** When CBP 2024 will be released, and whether DAO 216-26 changes CBP cell publication rules.
- **O11.** FAF6 annual estimates (2023+), ton-miles and forecasts: release schedule. A FAF5↔FAF6 zone crosswalk.
- **O12.** CFS 2022 GAS09 SCTG 11/12 values (tons, ton-miles, average distance by mode). These were not extracted today.
- **O13.** USACE CY2024 full O-D files and CY2025 release. Whether public domestic data expose dock-level aggregates receipts.
- **O14.** A barge cost model: is there a free source of public barge rates for aggregates? USDA AMS grain barge rates are an analogue only (FACT[U]).
- **O15.** A 2026 public NBI release, and its format (legacy or SNBI JSON).
- **O16.** BLM MLRS bulk export of mineral-materials case geometry. Forest Service mineral-material site data.
- **O17.** Final judgment dates for Martin Marietta/Bluegrass and Taiheiyo/CalPortland. Buyers of Florida Rock/Harper, Cemex/Rinker and Vulcan/Florida Rock residual assets. Whether there was an Omaha 2018 divestiture to Martin Marietta of CRH or Ash Grove assets.
- **O18.** Whether Overture's places taxonomy has quarry, concrete or asphalt categories, and their recall against CBP.
- **O19.** Licence of NRMCA certified-plant and NAPA member lists for redistribution.
- **O20.** Fit of the hours→tons multipliers by state and size class, and their stability across the 2026 diesel shock (HYPOTHESIS E015).

---

## 5. Evidence rows

All anchors were accessed 2026-11-28 unless the row says otherwise. "Computed" means FrankenAggregates computed it from the downloaded file at the anchor.

| tmp-id | statement | anchor (URL + access date) | label |
|---|---|---|---|
| E001 | MSHA open data are pipe-delimited zipped text files with a header row, "updated every Friday afternoon". The list includes Mines, Controller/Operator History, quarterly and yearly employment/production, contractor files, accidents, inspections, violations, assessed violations and address of record. | https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp (2026-11-28) | FACT |
| E002 | `Mines.zip` is 7,323,049 bytes, last modified 2026-11-27 09:07 GMT, and holds 92,143 mine rows (56,405 metal/nonmetal; 35,738 coal). | https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip (2026-11-28; computed) | FACT |
| E003 | The MSHA Stone canvass has 2,882 Active and 1,452 Intermittent mine IDs (4,334). Of these, 162 are Facility type and 108 Underground. | same file (computed) | FACT |
| E004 | The MSHA SandAndGravel canvass has 2,399 Active and 3,630 Intermittent IDs (6,029): 5,572 SIC 144200 and 457 SIC 144201. 443 more are Temporarily Idled. | same file (computed) | FACT |
| E005 | Active/intermittent Stone IDs by primary SIC: 142200 limestone 1,906; 142900 NEC 904; 142300 granite 316; 142902 sandstone 150; 142904 traprock 94; dimension 1411xx 736; cement 97; lime 70. | same file (computed) | FACT |
| E006 | `PORTABLE_OPERATION=Y` applies to 2,963 of 6,029 active/intermittent S&G IDs and 1,059 of 4,334 Stone IDs. | same file (computed) | FACT |
| E007 | Latitude has 5–6 significant decimals for 3,852 of 4,334 Stone and 5,277 of 6,029 S&G IDs. 99 and 141 have ≤2 decimals; 13 and 45 have none. | same file (computed) | FACT |
| E008 | The 10,363 active/intermittent aggregates IDs have 4,828 distinct current controllers. The top 10 controllers hold 15.7% of IDs. Martin Marietta controls 240 Stone IDs, CRH 199, Vulcan 194. | same file (computed) | FACT |
| E010 | 30 CFR 50.30 requires Form 7000-2 within 15 days after each quarter, and says each coal-mine operator "shall report coal production". | https://www.law.cornell.edu/cfr/text/30/50.30 (2026-11-28) | FACT |
| E011 | The yearly employment definition names the field `ANNUAL_COAL_PRODUCTION`. The data file header uses `CURR_MINE_NM, STATE_ABBR, CALENDAR_YR, ANNUAL_HRS, ANNUAL_COAL_PROD, AVG_ANNUAL_EMPL, C_M_IND`. | https://arlweb.msha.gov/OpenGovernmentData/DataSets/MineSProdYearly_Definition_File.txt ; …/MinesProdYearly.zip (2026-11-28) | FACT |
| E012 | Only 113 of 589,105 metal/nonmetal rows in `MinesProdYearly` have a non-null, non-zero coal-production value. | https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdYearly.zip (computed) | FACT |
| E013 | 2025 MSHA hours: 10,566 aggregates IDs reported. Stone canvass 146.6 M h; S&G 66.8 M h. Crushed SICs 1422/1423/1429: 99.4 M h across 3,410 IDs. Cement 27.7 M h, lime 7.7 M h, dimension 11.8 M h. | same file (computed) | FACT |
| E014 | In 2025 the top 10% of Stone mine IDs held 53.4% of Stone hours and the top 10% of S&G IDs held 51.8%. Median per-ID hours were 13,929 (Stone) and 4,081 (S&G). | same file (computed) | FACT |
| E015 | Prior national throughput is about 11–12 t/h for crushed stone (construction-use share of 1.5 Bt ÷ 99.4 M h) and about 13 t/h for S&G (870 Mt ÷ 66.8 M h). Test: state-level fit against USGS MIS totals. | derived from E013, E019, E020 | HYPOTHESIS |
| E016 | The median 2026/2025 ratio of annual hours per mine-subunit is 0.75 (n = 19,833), which implies 2026 data run through Q3. Test: max `CAL_QTR` in `MinesProdQuarterly`. | MinesProdYearly.zip (computed) | HYPOTHESIS |
| E017 | In 2025 only 3 aggregates mine IDs reported subunit 17, "Independent shops or yards". 9,665 reported pit (03), 1,443 mill (30) and 616 dredge (06). | MinesProdYearly.zip (computed) | FACT |
| E018 | The USGS MCS 2026 construction sand and gravel file is `mcs2026-sand-gravel.pdf`; `…-sand-gravel-construction.pdf` returns 404. | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf (2026-11-28) | FACT |
| E019 | MCS 2026 crushed stone (2025e): 1.5 Bt, $27 B, about 1,400 companies, 3,500 quarries, more than 180 yards. Uses: 72% aggregate, 17% cement, 6% lime. Unit value $18.50/t. | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf (2026-11-28) | FACT |
| E020 | MCS 2026 construction S&G (2025e): 870 Mt, $12.6 B, 3,400 companies, 6,500 pits, more than 200 yards, $14.50/t. 2023 = 967 Mt, 2024e = 880 Mt. Employment "Source: Mine Safety and Health Administration". | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf (2026-11-28) | FACT |
| E021 | The USGS Aggregates Time Series (`USGS_Aggregates_Data-1971-2023.xlsx`, posted 2025-04-03) states that NMIC "estimates production data for nonrespondents based on the Mine Safety and Health Administration worker hours". | https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use (2026-11-28) | FACT |
| E022 | The same page reports for 2023: 1,322 companies, 3,531 quarries and 389 yards (crushed stone); 3,100 companies, 6,324 pits and 319 yards (construction S&G). | same URL | FACT |
| E023 | Time-series coverage: Table 2 state totals 1971–2023; Table 3 type × state 2010–2023; Table 4 end use × state 2010–2022. 1,912 cells are W. | same workbook (computed) | FACT |
| E024 | 2022 national end-use shares in Table 4. Crushed stone: unspecified-reported 33%, unspecified-estimated 25%. S&G: 22% and 53%. | same workbook (computed; W cells excluded) | FACT |
| E025 | The USGS crushed-stone page links the quarterly MIS files `mis-2026q1-conagg` and `mis-2026q2-conagg` (PDF and XLSX), and Minerals Yearbook 2020–2023 tables-only releases. | https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information (2026-11-28) | FACT |
| E026 | MIS Q2 2026 (dated September 2026): crushed stone 413 Mt (+6.8% YoY); S&G 261 Mt (+4.0%); total 674 Mt (+5.7%). The survey relies on "a limited number of producing companies" reporting voluntarily. | https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf (2026-11-28) | FACT |
| E027 | Full Minerals Yearbook crushed-stone chapters (PDF) run through 2019. 2020–2023 are "tables-only" xlsx releases. | crushed-stone statistics page (as E025) | FACT |
| E028 | The USGS mine-plant file (operations "considered active in 2003") has 6,785 points, including 2,829 Sand and Gravel and 2,190 Crushed Stone. The zip was last modified 2011. | https://mrdata.usgs.gov/mineplant/ (2026-11-28; computed) | FACT |
| E029 | The 2026 USGS release "Mines, smelters, refineries, and recycling facilities in the United States" (DOI 10.5066/P1BUPUAM; 2026-08-19) covers over 800 facilities and over 60 commodities. | https://www.usgs.gov/data/mines-smelters-refineries-and-recycling-facilities-united-states (2026-11-28) | FACT |
| E030 | MSHA Controller/Operator History has 170,606 rows with controller and operator start and end dates by mine; 85,294 rows are for aggregates mines. | https://arlweb.msha.gov/OpenGovernmentData/DataSets/ControllerOperatorHistory.zip (2026-11-28; computed) | FACT |
| E031 | Of the active/intermittent mines whose operator or controller names Arcosa, 31 show current controller CRH PLC and 1 shows Arcosa, Inc. | Mines.zip (computed) | FACT |
| E032 | Controller-interval starts on aggregates mines: 1,505 in 2025 and 823 in 2026 to date. | ControllerOperatorHistory.zip (computed) | FACT |
| E033 | Mine 3304195 (Petersburg) has concurrent open controller intervals: CRH PLC from 2000-03-01 and from 2003-06-16; Holcim Ltd from 2015-07-10; others. | ControllerOperatorHistory.zip (computed) | FACT |
| E034 | USGS shows "completion of the first-ever national baseline of consistent high-resolution elevation data… as of September 30, 2026". | https://www.usgs.gov/3d-elevation-program (2026-11-28) | FACT |
| E034a | MRDS: "As of 2011, USGS has ceased systematic updates to MRDS." `mrds-csv.zip` is 23 MB, last modified 2022-08-23. | https://mrdata.usgs.gov/mrds/ (2026-11-28) | FACT |
| E035 | SGMC is Horton et al. 2017, ver. 1.1, DOI 10.5066/F7WH2N65, with per-state zips and WMS/WFS. | https://mrdata.usgs.gov/geology/state/ (2026-11-28) | FACT |
| E036 | The latest NRCS SDA `sacatalog.saverest` is 2026-10-26 22:17. | https://sdmdataaccess.sc.egov.usda.gov/Tabular/post.rest (2026-11-28; query) | FACT |
| E037 | SSURGO national interpretations include "ENG - Construction Materials; Sand Source", "…; Gravel Source", "…; Roadfill" and "…; Topsoil", plus state variants and "ENG - Source of Caliche (TX)". | SDA query on `sainterp`/`cointerp` (2026-11-28) | FACT |
| E038 | In MN003 (Anoka Co.), "Gravel Source" component ratings at ruledepth 0 are Fair 6, Poor 146, Not rated 150. "Roadfill" ratings are Good 60, Fair 35, Poor 58, Not rated 149. | SDA query (2026-11-28) | FACT |
| E039 | USGS EROS: "Annual NLCD Collection 1.2 is available now", annual since 1985, at 30 m. | https://www.usgs.gov/centers/eros/science/annual-national-land-cover-database (2026-11-28) | FACT |
| E040 | The FRS national combined zip is 1,374,821,998 bytes, last modified 2026-11-04. The RI file is 6.2 MB. | https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip (HEAD, 2026-11-28) | FACT |
| E041 | ECHO downloads list the weekly ECHO Exporter (392 MB), FRS, ICIS-NPDES and ICIS-Air. The industrial stormwater AIM dataset is fixed at its 2026-04-23 update, with no updates "until the MSGP is reissued". The page was updated 2026-11-20. | https://echo.epa.gov/tools/data-downloads (2026-11-28) | FACT |
| E042 | FRS state files include FACILITY, PROGRAM, PROGRAM_GIS, SIC, NAICS, ENVIRONMENTAL_INTEREST and ORGANIZATION files, keyed on `REGISTRY_ID` and `PGM_SYS_ACRNM` + `PGM_SYS_ID`. | https://ordsext.epa.gov/FLA/www3/state_files/state_combined_ri.zip (2026-11-28) | FACT |
| E043 | The RI and VT FRS program files contain no MSHA program. Distinct registry IDs with SIC 142x/144x: RI 16, VT 15. MSHA active/intermittent aggregates IDs: RI 37, VT 166. About 17,000 of 28,787 RI program-GIS rows are address-matched geocodes. | state_combined_ri.zip, state_combined_vt.zip; Mines.zip (computed) | FACT |
| E044 | The 2021 MSGP expired 2026-02-28 and is administratively continued under APA 558(c) / 40 CFR 122.6. A "Proposed 2026 MSGP" is listed. | https://www.epa.gov/npdes/stormwater-discharges-industrial-activities (2026-11-28) | FACT |
| E046 | OSM taginfo (data to 2026-11-28): 255,481 `landuse=quarry` objects worldwide. `resource=aggregate` 17,368; `sand` 4,527; `gravel` 3,038; `limestone` 2,209. | https://taginfo.openstreetmap.org/api/4/tag/stats?key=landuse&value=quarry (2026-11-28) | FACT |
| E047 | Overpass U.S.: 19,032 quarry ways and relations. With `resource` 2,927; with `operator` 1,104; with `name` 3,410. `industrial~concrete\|asphalt` 774; `man_made=works`+`product~concrete\|asphalt` 98. | https://overpass-api.de/api/interpreter (query 2026-11-28; OSM base 2026-11-28T19:00Z) | FACT |
| E048 | 24,361 of 27,648 U.S. `landuse=quarry` nodes carry `gnis:feature_id`. | same (2026-11-28) | FACT |
| E049 | Overpass responses state that OSM data are "available under ODbL". | same (2026-11-28) | FACT |
| E049a | The latest Overture release is 2026-11-18.0, schema v2.0.0. The next scheduled release is 2026-12-16.0. | https://docs.overturemaps.org/release-calendar/ ; https://stac.overturemaps.org/catalog.json (2026-11-28) | FACT |
| E049b | Overture's Base theme is ODbL (© OSM contributors). Places data from Meta and Microsoft are CDLA Permissive 2.0. | https://docs.overturemaps.org/attribution/ (2026-11-28) | FACT |
| E050 | EPA's NEI page offers "2023 NEI" under Get Data. The page was last updated 2026-03-26. | https://www.epa.gov/air-emissions-inventories/national-emissions-inventory-nei (2026-11-28) | FACT |
| E051 | https://www.epa.gov/ejscreen returns 404. The PEDP mirror pedp-ejscreen.azurewebsites.net returns 200. | (2026-11-28) | FACT |
| E052 | The DHS HIFLD page (last updated 2025-09-04) describes HIFLD Secure. Access requires a GII account and an approved Data Use Agreement via Login.gov. | https://www.dhs.gov/gmo/hifld (2026-11-28) | FACT |
| E053 | hifld-geoplatform.opendata.arcgis.com serves an ArcGIS Hub shell with `"site":null,"status":404`. | https://hifld-geoplatform.opendata.arcgis.com/ (2026-11-28) | FACT |
| E055 | BLM Public Land Statistics 2025, Table 3-20 (FY2025) mineral-materials production reports: 2,436 contracts/permits, 15,754,983 cy, $27,813,250. Quantities are "converted… to cubic yards". | https://www.blm.gov/sites/default/files/docs/2026-08/BLM-Public-Land-Statistics-2025.pdf (2026-11-28) | FACT |
| E056 | NCEI Storm Events now resolves to /access/storm-events-database/. Bulk `StormEvents_details-ftp_v1.0_d2026_c20261119.csv.gz` exists. | https://www.ncei.noaa.gov/pub/data/swdi/stormevents/csvfiles/ (2026-11-28) | FACT |
| E060 | Vulcan FY25 10-K: no Exhibit 96; "no individual mining property is individually material"; 425 active aggregates facilities; 107 sales yards; 71 asphalt and 76 concrete facilities; reserves by 7 divisions. | https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/0001628280-26-009546-index.htm (2026-11-28) | FACT |
| E061 | Martin Marietta FY25 10-K: no Exhibit 96; 400 quarries, mines and yards in 28 states; 89 distribution yards; about 85 years of reserves; reserves by 4 divisions. | https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/0001193125-26-059193-index.htm (2026-11-28) | FACT |
| E062 | Quikrete closed its acquisition of Summit on 2025-02-10. In the 2026-11-27 MSHA build, 57 active/intermittent aggregates IDs still show controller "Summit Materials LLC". | https://www.sec.gov/Archives/edgar/data/1621563/000095010325001807/dp224739_8k.htm ; Mines.zip (computed) | FACT |
| E063 | Arcosa merged into a CRH Americas subsidiary on 2026-10-23 at $150.00 per share. | https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm (2026-11-28) | FACT |
| E064 | EDGAR APIs (submissions, companyconcept, companyfacts, frames) need no key. Bulk `companyfacts.zip` and `submissions.zip` are rebuilt nightly. | https://www.sec.gov/search-filings/edgar-application-programming-interfaces (2026-11-28) | FACT |
| E065 | EDGAR's maximum request rate is 10/second with a declared User-Agent. Full-text search covers filings since 2001, including exhibits. | https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data ; https://www.sec.gov/edgar/search/efts-faq.html (2026-11-28) | FACT |
| E066 | S-K 1300 was adopted in Release 33-10570 (2018-10-31), with compliance from fiscal years beginning on or after 2021-01-01. The final rules do not require XBRL for property disclosure. | https://www.govinfo.gov/content/pkg/FR-2018-12-26/html/2018-26337.htm (2026-11-28) | FACT |
| E067 | Martin Marietta's FY25 Exhibit 95 lists 214 distinct 7-digit MSHA IDs. All 214 match MSHA Mines, and 213 show controller Martin Marietta. | https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-ex95.htm ; Mines.zip (computed) | FACT |
| E068 | Exhibit 95 IDs matched to MSHA: CRH 1,016 (625 now Abandoned); Arcosa 56 (48 now CRH); Knife River 47 (`SS-NNNNN` format); Eagle 17. Vulcan and Amrize Exhibit 95 tables carry no IDs. | FY25 10-K Exhibit 95 files on EDGAR (as E060–E061, E118–E120) ; Mines.zip (computed) | FACT |
| E069 | Vulcan Q3 2026 freight-adjusted aggregates price was $22.84/ton (prior year $22.01). | https://www.sec.gov/Archives/edgar/data/1396009/000114036126041095/ef20084525_ex99-1.htm (2026-11-28) | FACT |
| E070 | Martin Marietta Q3 2026 aggregates ASP was $22.41/ton (prior year $23.24); organic ASP +1.0%; 67.1 Mt shipped. | https://www.sec.gov/Archives/edgar/data/916076/000119312526446178/mlm-ex99_1.htm (2026-11-28) | FACT |
| E071 | DOJ individual case pages (`/atr/case/<slug>`) load. The DOJ case-filing index pages returned 403 to automated fetch. The FTC case search is live. | https://www.ftc.gov/legal-library/browse/cases-proceedings (2026-11-28) | FACT |
| E072 | US v. Florida Rock / Harper Bros. (M.D. Fla. 99-516-CIV-J-20A): "aggregate used to manufacture asphalt concrete and ready mix concrete" in SW Florida. Markets "generally no larger than an urban area or a small region of a state". | https://www.justice.gov/d9/atr/case-documents/attachments/1999/05/26/2492.pdf (2026-11-28) | FACT |
| E073 | MM/TXI complaint: Dallas rail yards "typically are supplied by quarries that are 100 to 200 miles away" and "can handle 75- to 100-car unit trains". | https://www.justice.gov/atr/case-document/file/502356/dl (2026-11-28) | FACT |
| E074 | MM/TXI complaint: a new rail-served quarry plus a Dallas yard "could exceed $50 million". Locating a quarry "may take as long as four years". The market is TxDOT-qualified aggregate. | same | FACT |
| E075 | Vulcan/Aggregates USA: "for construction projects located more than a few miles from a quarry, transportation costs can become a significant portion of the total cost"; 14 quarries etc. went to Blue Water Industries. | https://www.govinfo.gov/content/pkg/FR-2018-01-16/html/2018-00578.htm (2026-11-28) | FACT |
| E076 | CRH/Pounding Mill: the merged firm supplied "well over 80 percent" of WVDOT aggregate. Entry "is likely to take two years or more". Rocky Gap went to Salem Stone. | https://www.govinfo.gov/content/pkg/FR-2018-07-02/html/2018-14192.htm (2026-11-28) | FACT |
| E077 | FTC CRH/Ash Grove analysis: a Kansas City limestone quarry "typically costs $3 to 4 million and takes approximately five years". "Johnson County has not approved a new quarry site in more than twenty-five years." | https://www.ftc.gov/system/files/documents/cases/1710230_crh_plc_analysis.pdf (2026-11-28) | FACT |
| E078 | Taiheiyo/CalPortland CIS (2026): viable ready-mix bidders are "often those with plants located within 30 minutes, and to a lesser extent 60 minutes". Vulcan must offer aggregate supply. | https://www.justice.gov/atr/media/1453206/dl (2026-11-28) | FACT |
| E079 | NJ AG v. CRH & Arcosa (D.N.J. 2:26-cv-13625; filed 2026-10-20): NJDOT-approved HMA in Mercer, Hunterdon, Somerset, Middlesex and Monmouth; combined share about 75%. | https://www.naag.org/wp-content/uploads/2026/11/NJ-Asphalt-Complaint.pdf (2026-11-28) | FACT |
| E080 | US v. Vulcan & Florida Rock (D.D.C. 1:07-cv-02044): coarse aggregate markets in Atlanta sectors, Columbus GA, Chattanooga and South Hampton Roads. FJ signed 2008-04-28. | https://www.justice.gov/atr/case/us-v-vulcan-materials-co-and-florida-rock-industries-inc (2026-11-28) | FACT |
| E081 | Cemex/Rinker CIS: "In metropolitan Tucson, the ready mix concrete plants are typically co-located with the aggregate pits to minimize transportation costs." | https://www.justice.gov/atr/case/us-v-cemex-and-rinker-group-ltd (2026-11-28) | FACT |
| E082 | MM/Bluegrass (D.D.C. 1:18-cv-00973): GDOT- and MDOT-qualified aggregate markets. Forsyth quarry lease → Midsouth Paving; Beaver Creek → Laurel Sand & Gravel. | https://www.justice.gov/atr/case/us-and-state-maryland-v-martin-marietta-materials-inc-et-al (2026-11-28) | FACT |
| E083 | The FAF5.7.1 tool offers years 2017–2024 and 2030–2050 with tons, value, current value and ton-miles. The FAF5 regions layer has 132 features. | https://faf.ornl.gov/faf5/dtt_total.aspx (2026-11-28) | FACT |
| E084 | FAF6 (published 2026-07-31; 2022 CFS benchmark) has 134 domestic and 8 foreign zones; `tmiles` is "planned for later FAF6 release". SCTG 12 = gravel and crushed stone, excluding dolomite and slate. | https://rosap.ntl.bts.gov/view/dot/92758 ; https://faf.ornl.gov/faf6/data/FAF6%20User%20Guide.pdf (2026-11-28) | FACT |
| E085 | 2022 CFS final estimates were released 2025-06-26 and subarea estimates (329 subareas) 2025-09-26. Construction establishments are out of scope. | https://www.census.gov/programs-surveys/cfs/updates/upcoming-releases2025.html (2026-11-28) | FACT |
| E086 | The 2022 CFS PUMS (released 2026-01-28) has 37,576,546 records with 2-digit SCTG, great-circle distance and no `QUARTER`. | https://www2.census.gov/programs-surveys/cfs/datasets/2022/cfs_2022_pums_users_guide.pdf (2026-11-28) | FACT |
| E087 | The STB Public Use Waybill Sample's latest year is 2024; the 2025 file URL returns 404. | https://www.stb.gov/reports-data/waybill/ (2026-11-28) | FACT |
| E088 | 2024 waybill reference: 247-byte records; sampling 1/5 to 1/2 by carload size; contract-revenue masking on about two-thirds of records. STCC 14: 1.529 M carloads, 162.6 M tons, $3.38 B. | https://www.stb.gov/wp-content/uploads/2024-STB-Waybill-Reference-Guide.pdf (2026-11-28) | FACT |
| E089 | The PUWS "three-FSAC rule" leaves about 45–50% of records with full geography. | https://www.stb.gov/wp-content/uploads/files/docs/waybill/Creation%20of%20the%20Public%20Use%20Waybill%20Sample.pdf (2026-11-28) | FACT |
| E089a | URCS 2024 files and the Phase III program `STBRailroadCostProgram_2006-2024.xlsm` are posted; R-1 annual reports are posted for 2025. | https://www.stb.gov/reports-data/uniform-rail-costing-system/ (2026-11-28) | FACT |
| E090 | WCSC commodity codes: group 43 (sand, gravel, stone, rock, limestone, soil, dredged material); 4310 Building Stone; 4322 Limestone; 4331 Sand & Gravel; 4335 Waterway Improvement Material. | https://ndc.ops.usace.army.mil/wcsc/webpub/data/year/2024/region/1/location/398/report/fiveYearCargoReport.json (2026-11-28) | FACT |
| E091 | Full CY2024 waterborne files were still missing in September 2026, CY2025 publications are targeted for December 2026, and the monthly indicator method changed in January 2026. Secondary source. | https://www.waterwaysjournal.net/2026/09/18/horizons-port-rankings-and-missing-data-keep-industry-guessing/ (2026-11-28) | FACT |
| E093 | NTAD North American Rail Network Lines has 302,774 features, last edited 2026-10-20, with fields FRAARCID, RROWNER1–3, TRKRGHTS1–9. | https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0 (2026-11-28) | FACT |
| E094 | NTAD National Network (STAA) has 478,999 segments (edited 2025-04-07). NHFN was edited 2026-05-13. | NTAD feature services (2026-11-28) | FACT |
| E095 | The USACE Docks layer (about 12k navigation facilities) has `COMMODITIES`, `RAILWAY_NOTE` and depth fields, last edited 2026-11-19. No NTAD bulk/aggregate transload layer exists. | https://services7.arcgis.com/n1YM8pTrFmm7L4hs/ArcGIS/rest/services/Docks/FeatureServer/0 (2026-11-28) | FACT |
| E096 | SNBI posting and load fields are B.PS.01, B.EP.01–04 and B.LR.01–08. First SNBI submittals were due 2026-03-15. | https://www.fhwa.dot.gov/bridge/snbi/snbi_march_2022_publication.pdf (2026-11-28) | FACT |
| E096b | NHCCI 2026 Q1 = 3.1348 (2003 Q1 = 1); the dataset was modified 2026-09-09. | https://data.transportation.gov/api/views/r94d-n4f9/rows.csv?accessType=DOWNLOAD (2026-11-28) | FACT |
| E097 | VIUS 2021 PUF codes: BTYPE 12 = Dump; PRIMPROD 32 = gravel/crushed stone, 35 = natural sands. | https://api.census.gov/data/2021/viuspuf/variables.json (2026-11-28) | FACT |
| E098 | 23 CFR 658.17: 80,000 lb gross, 20,000 lb single axle, 34,000 lb tandem; bridge formula W = 500(LN/(N−1)+12N+36). | https://www.law.cornell.edu/cfr/text/23/658.17 (2026-11-28) | FACT |
| E099 | HTS 2517.10.00.20 "Limestone, except pebbles and gravel" is measured in metric tons; 2505.90.00.00 is other natural sands; all are duty-free. | https://hts.usitc.gov/reststop/search?keyword=2517 (2026-11-28) | FACT |
| E100 | The CBP program page shows "Latest Data: 2023". The API catalog lists `cbp` only through 2023. | https://www.census.gov/programs-surveys/cbp.html ; https://api.census.gov/data.json (2026-11-28) | FACT |
| E101 | The Census CBP API page says all data queries now require an API key; keyless queries redirect to missing_key.html. | https://www.census.gov/data/developers/data-sets/cbp-zbp/cbp-api.html (2026-11-28) | FACT |
| E102 | Commerce DAO 216-26, "Disclosure Avoidance for Statistical Products", was released in June 2026. The Census director's blog (2026-08-17) explains that it moves away from noise infusion. | https://www.census.gov/newsroom/blogs/director/2026/08/understanding-the-new-disclosure-avoidance-policy.html (2026-11-28) | FACT |
| E103 | 2022 Economic Census U.S. product shipments: crushed limestone 775.96 M short tons for $10.044 B (about $12.94/st); construction S&G 685.99 M st for $7.633 B (about $11.13/st); ready-mix 382.54 M cy (about $110/cy). | https://www2.census.gov/programs-surveys/economic-census/data/2022/sector00/EC2200NAPCSINDPRD.zip (2026-11-28; computed) | FACT |
| E104 | CBP 2023 county file: NAICS 212312 appears in 142 counties covering 572 establishments, against 1,376 nationally. 212321: 1,216 of 2,282. 327320: 4,415 of 6,356. | https://www2.census.gov/programs-surveys/cbp/datasets/2023/ (2026-11-28; computed) | FACT |
| E105 | 2022 NAICS left 212312, 212313, 212319, 212321, 327320 and 324121 unchanged. It merged 212324+212325 into 212323 and 212391–212399 into 212390. | https://www.govinfo.gov/content/pkg/FR-2021-07-02/html/2021-14249.htm (2026-11-28) | FACT |
| E107a | AIES 2024 (released 2026-09-03): NAICS 327320 U.S. shipments $51.31 B, 91,143 employees. State tables stop at 4-digit (3273). | https://www2.census.gov/programs-surveys/aies/data/2024/ (2026-11-28) | FACT |
| E108 | September 2026 construction spending: $2,186.1 B SAAR total; public highway $149.2 B SAAR (released 2026-11-02). | https://www.census.gov/construction/c30/pdf/release.pdf (2026-11-28) | FACT |
| E109 | The Building Permits county monthly file `co2610c.txt` (October 2026) was posted 2026-11-25; annual `co2025a.txt` exists. | https://www2.census.gov/econ/bps/County/ (2026-11-28) | FACT |
| E110 | PPI WPU1321 (construction sand, gravel, crushed stone) was 562.372 in October 2026 (preliminary) against 530.068 a year earlier (+6.1%). Diesel WPU057303 was 643.175 against 298.930 (+115%). | https://api.bls.gov/publicAPI/v1/timeseries/data/ (WPU1321, WPU057303; 2026-11-28) | FACT |
| E111 | BLS discontinued industry PPIs 21231, 212311, 212313 and 212319 (last data October 2025) and commodity 132101213 (granite). | https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm (2026-11-28) | FACT |
| E112 | QCEW 2026 Q1, NAICS 212312: 684 of 697 county rows are not disclosed, but establishment counts are still published. | https://data.bls.gov/cew/data/api/2026/1/industry/212312.csv (2026-11-28) | FACT |
| E113 | OEWS May 2025, NAICS 212300: heavy truck drivers (53-3032) 9,690 employed, mean annual wage $56,070. | https://api.bls.gov/publicAPI/v1/timeseries/data/ (OEUN000000021230053303201/04; 2026-11-28) | FACT |
| E115 | EIA U.S. on-highway diesel for the week of 2026-11-23 was $5.695/gal, +$1.864 YoY. Gulf Coast $5.294; California $7.436. | https://www.eia.gov/petroleum/gasdiesel/ (2026-11-28) | FACT |
| E116 | EIA Electric Power Monthly Table 5.6.A: U.S. industrial price 9.52 ¢/kWh in September 2026 (released 2026-11-24). EIA-861 2025 final data were released 2026-10-07. | https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_5_6_a ; https://www.eia.gov/electricity/data/eia861/ (2026-11-28) | FACT |
| E117 | FPDS ezSearch was decommissioned 2026-02-24. The USAspending API works without a key. | https://content.govdelivery.com/accounts/USGSA/bulletins/408f942 ; https://api.usaspending.gov/api/v2/search/spending_by_award/ (2026-11-28) | FACT |
| E118 | Knife River FY25 10-K: "we do not have any individual sites that are material"; 208 active aggregates sites; 135 ready-mix and 55 asphalt plants. | https://www.sec.gov/Archives/edgar/data/1955520/000195552026000003/0001955520-26-000003-index.htm (2026-11-28) | FACT |
| E119 | CRH FY25 10-K: "None of CRH's mineral-bearing properties are individually material"; 736 U.S. aggregates quarries/pits; 88 years to depletion. | https://www.sec.gov/Archives/edgar/data/849395/000162828026009043/0001628280-26-009043-index.htm (2026-11-28) | FACT |
| E120 | Amrize FY25 10-K: none of its sites "deemed individually material"; 147 U.S. aggregates reserve sites; 58 years. Eagle FY26 reports reserves by named location (205.7 Mt). | https://www.sec.gov/Archives/edgar/data/2035989/000203598926000017/0002035989-26-000017-index.htm ; https://www.sec.gov/Archives/edgar/data/918646/000119312526230979/0001193125-26-230979-index.htm (2026-11-28) | FACT |
| E121 | Only USLM (Exhibits 96.1–96.4, lime) and Titan America (F-1 Exhibits 96.1 Pennsuco and 96.2 Roanoke, with coordinates) filed Exhibit 96 among the companies checked. EDGAR full-text search for "technical report summary" returns 0 hits for VMC, MLM, KNF, CRH, EXP, ACA, SUM and Amrize (2019–2026). | https://www.sec.gov/Archives/edgar/data/2035304/000119312525005308/d833037dex961.htm ; https://efts.sec.gov/LATEST/search-index?q=%22technical%20report%20summary%22 (2026-11-28) | FACT |

*Row count: 117.*

*Labelling note: rows E001–E121 marked FACT were fetched or computed on 2026-11-28, either directly or by a delegated research pass that fetched the same official URL on that date. Items in the catalogue marked FACT[U] carry no evidence row because they were not verified today.*
