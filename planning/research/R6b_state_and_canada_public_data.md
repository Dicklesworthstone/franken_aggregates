# R6b: Free public aggregates data at the U.S. state level and for Canada

**A catalogue for the FrankenAggregates public-data lane: supply nodes, permits and reserves, production tonnage, DOT qualification, bid prices, demand pipeline and validation targets**

- **Prepared:** 2026-11-28.
- **Scope:**
  - U.S. **state-level** sources: DOT source lists, rated-source catalogues, bid tabulations, state mining and reclamation permits, state geological surveys, state royalty and severance regimes, statewide parcels, and local hearing records.
  - **Canada:** federal and provincial sources.
  - **Cross-border and import-origin supply** into U.S. coastal and Great Lakes markets.
  - National U.S. sources (MSHA, USGS, Census, EPA FRS, BLM) are covered by another agent (R6a). They appear here only as join keys.
- **Method:**
  - Live verification by web search and fetch on 2026-11-28, plus small header-only downloads into a scratch sandbox.
  - Header-only means the first bytes of the NPRI CSVs and a few small XLS, XLSX and PDF files: PA DEP, Virginia Energy, Iowa DOT and KYTC.
  - Some files were parsed to count rows. Those counts are marked "(my count)" and are reproducible from the cited file.
  - A parallel sub-agent verified the western states (TX, CA, WA, OR, CO, AZ, NV, UT). Its fetched findings are carried as FACT and its search-only findings as FACT[U].
- **Limits on this pass:**
  - The session's shared web-search budget ran out repeatedly.
  - Several Southeast and Midwest DOT lists could therefore not be opened. They are carried as FACT[U] or OPEN with the program name, and listed in §4.3 for re-verification.
  - Three sites refused automated fetching (403): Colorado DRMS, FDOT MAC and ADOT.
- **Domain context:**
  - Owner research DR1 (`deep-research-results-chatgpt.md`) and DR2 (`deep-research-results-chatgpt-jeprompt.md`).
  - Lines are cited as `DR1:line`, e.g. DR1:261 on installed bid-price traps and DR1:255–257 on MSHA-hours ≠ tonnage.

**Labels**
- **FACT:** verified on 2026-11-28 from the cited URL; the evidence row gives the access date.
- **FACT[U]:** cited from a search snippet, owner research or prior knowledge, not opened today.
- **DESIGN:** a proposed modelling or ingestion choice.
- **HYPOTHESIS:** a testable claim; the test is named.
- **TARGET:** a quantitative goal for the gym or the twin.
- **OPEN:** unresolved.

`[E##]` points to §5, Evidence rows. Every number in this document carries a label or an `[E##]` anchor.

**Simulation-question codes**
- **SN:** supply-node universe (where the pits, quarries, yards and terminals are).
- **PR:** permits, permitted area and reserves.
- **PT:** production or shipment tonnage.
- **DQ:** DOT qualification and product quality test results.
- **BP:** bid and unit prices.
- **DP:** demand pipeline (lettings, projects, hearings).
- **VT:** held-out validation target.
- **PX:** parcels and land.
- **XB:** cross-border and import supply.

---

## 1. Executive summary

### 1.1 The most decision-relevant findings

1. **Several U.S. states publish permit-level annual production tonnage for free.** This is the most important finding of R6b, and it partly overturns the premise that U.S. quarry tonnage is unobservable (DR1:255).
   - **Virginia Energy** (Division of Mineral Mining) publishes `Production.xls`: tonnage, employees, hours and accidents for every permit, every year from 1986 to 2025, in 40 annual sheets [E79][E80].
     - Reporting year 2025 has 422 permit rows totalling 68.9 Mt (short tons presumed; OPEN) [E81].
   - **Pennsylvania DEP** publishes annual "Industrial Minerals" workbooks for 2012–2025.
     - Fields: permit, site, acres, production tons, mineral, explosives, employees, hours worked and accidents [E74][E75].
     - The 2025 statewide total is 103,945,203 tons from 898 reporting mines [E73].
   - **Oklahoma Department of Mines** publishes county × product tonnage every year.
     - The 2025 grand total is 89,110,302 tons, of which limestone is 47,873,858 [E88].
     - For at least 2018–2020 it published tonnage by county × product × company [E89].
   - Together these three states give a **true held-out validation set** for any MSHA-hours→tons model. VA and PA also carry hours, which allows direct calibration of tons per hour (FACT/DESIGN).

2. **NPRI does not publish facility production tonnage.** The hypothesis in the brief ("best facility-level production source in North America") is **refuted** for the public bulk data.
   - Pits and quarries must report when annual production is **≥500,000 t**, regardless of employee hours [E01][E02][E03].
   - The public bulk files contain releases, disposals, transfers and geolocations, with no production column [E04][E05].
   - Their value is therefore:
     - a **lower bound**: every reporting aggregate facility produced ≥500,000 t;
     - geocoded, NAICS-coded large pits and quarries: 124 aggregate-NAICS facilities filed for 2024–2025, 67 of them in Ontario [E06];
     - PM releases estimated with published emission factors, which may be invertible to throughput (HYPOTHESIS, §4.2).

3. **Canada's provincial totals are free, current and split into sand & gravel versus stone.**
   - NRCan/StatCan 2025p: Canada produced 238,786,221 t of sand and gravel and 147,031,995 t of stone [E08].
   - Ontario produced 100.4 Mt of sand and gravel and 70.0 Mt of stone [E08].
   - Some cells are suppressed with "x" [E08].
   - Data come from the Annual Mineral Production Survey (tables 16-10-0022-01/02), released 2026-02-25 [E07].

4. **Ontario is the best-instrumented aggregates jurisdiction in North America for free data.**
   - **ARA site layer:** 5,582 active authorized sites as polygons, with licensee, pit/quarry type, Class A/B or permit, licensed area and **maximum tonnage**, under the Open Government Licence – Ontario [E11][E12].
   - **TOARC production statistics, 1998–2025:**
     - by lower- and upper-tier municipality and MNR district [E14];
     - 2024 total 161.3 Mt [E15];
     - suppression rule: at least 3 clients per published cell [E16].
   - **Trap:** the TOARC PDF is marked "For internal use only" [E17].

5. **The most informative DOT qualification products carry real test data, with stable source IDs, often including out-of-state sources:**
   - **TxDOT AQMP rated-source catalogues**, BRSQC and CRSQC, June 30, 2026: LA abrasion, Mg soundness, Micro-Deval, acid insolubility and SAC class per source, keyed by producer code `DDCCCSS` [E37][E38].
   - **WSDOT Aggregate Source Approval:** 8,307 points, 368 active, with LA, degradation, ASR and expiry dates per use category [E57][E58].
   - **SCDOT QPL 2**, Sept 30, 2026: LA abrasion, absorption, specific gravity, soundness and sand equivalent, including NC, GA and VA sources [E87][E34].
   - **Iowa DOT IM T203**, Nov 4, 2026: 697 A-numbered sources with durability class (2/3/3i), friction type and PLSS location [E92].

6. **Out-of-state and foreign sources appear on DOT lists.** These are direct evidence of qualified cross-border flows:
   - **TxDOT** codes sources in Mexico, Arkansas, New Mexico and Oklahoma [E38].
   - **Caltrans APP** includes sources in Canada and Mexico [E32].
   - **INDOT CAPP** lists 176 producers, 27 of them outside Indiana [E91][E33].
   - **SCDOT** lists NC, GA and VA quarries [E34].
   - **ODOT Oklahoma** lists AR, CO, KS, MO and TX sources [E35].
   - DESIGN: treat a DOT list as the **edge set of the qualified-supply graph**, not as a node list.

7. **California's mine-level production is confidential by statute** (PRC 2207(g)), but California has the best free reserve-adequacy target in the country.
   - **CGS Map Sheet 52 (2026):**
     - 50-year demand of about 8.0 billion tons against about 7.2 billion tons of permitted reserves [E52];
     - 24 study areas, two of them with ≤10 years of supply [E52];
     - copyright "all rights reserved", so cite it and do not redistribute [E53].
   - **DMR All Mines** (CC BY): 1,976 mines with coordinates and SMARA IDs. The same IDs key the Caltrans APP list [E49][E47].

8. **Free, downloadable state permit point layers with coordinates exist for:**
   - Texas: TCEQ APO, 1,077 active registrations [E42]
   - North Carolina: DEMLR, 2,424 permits including hearing dates [E84]
   - New York: DEC, 5,050 mines [E95]
   - Missouri: LRIS, 737 sites and 1,473 boundary polygons [E94]
   - California: DMR [E49]
   - Virginia: DMM layers, dated 2023 [E83]
   - Pennsylvania: DEP industrial-mineral operations, 4,972 points [E77]
   - Washington: WGS surface-mining sites [E60]
   - Utah: DOGM map [E71]
   - DESIGN: these form the state backbone of the site spine, joined to MSHA by name, coordinates and commodity (none carry MSHA IDs).

9. **Installed bid prices are not quarry prices.** The trap is confirmed and has new mechanics.
   - TxDOT replaced its 12-month average-price documents with a 24-month Tableau dashboard [E40].
   - Caltrans Contract Cost Data has 3,476,161 records but no export [E48].
   - WSDOT UBA exports to Excel [E59]. ODOT Oregon publishes yearly ZIPs [E63].
   - All of these are installed prices, including haul, placement, mobilization and margin (DR1:261).
   - DESIGN: use them only for **delivered-installed price envelopes and demand quantities**, never as FOB calibration.

10. **The letting pipeline is observable at short horizon.** TxDOT's unofficial/official bid-item dashboard shows item quantities 42 to 22 days before letting, updated hourly [E40]. CEQAnet exposes quarry CUP, EIR and MND filings with APNs [E56]. Both are demand-pipeline (DP) feeds.

11. **Statewide parcel layers are uneven.**
    - Free statewide layers: Wisconsin V12 (about 3.56M records) [E103], Washington Parcels_2026 [E62], Texas StratMap (not all counties) [E46].
    - Opt-in only: Colorado [E72] and Utah [E109]. California has none [E108].
    - DESIGN: parcels are a Tier-2 enrichment only where they are free. Never plan on national parcel coverage.

12. **Royalty and fee regimes are tonnage proxies only where receipts are published.**
    - Florida Lake Belt mitigation fee: **5 cents per ton** since 2018, remitted monthly to DOR [E100].
    - Quebec municipal quarry/sand-pit duty: **$0.71 per tonne** for 2026 [E20] and $0.73 for 2027 [E21].
    - Whether collections are published at a usable grain is OPEN for both.

13. **Cross-border supply is real but thinly documented in public data.**
    - Great Lakes U.S.-flag limestone: 2.95 Mt in October 2026, 18.8 Mt year to date, down 17.7% [E31].
    - BC Orca Quarry (Vulcan) ships sand and gravel to the Bay Area [E30].
    - Mexico: the Legacy Vulcan v. Mexico ICSID award issued **2026-07-27**, and **Vulcan applied for partial annulment on 2026-11-23** [E29]. The Calica supply route to the U.S. Gulf therefore remains off for planning purposes (OPEN on the award content).

14. **Volatile endpoints are the norm.**
    - TxDOT `brsqc.pdf` returns 404; use the new path.
    - The WA DNR permit service returns 404.
    - The FHWA producer-links page returned a server error [E105].
    - GESTIM and SIGÉOM are offline until 2026-11-30 [E19][E22].
    - The AB 3098 list is available only by e-mail [E50].
    - DESIGN: every ingest must snapshot raw files with a hash and the fetch date.

15. **Free permit polygons, as opposed to points, are rare.**
    - Missouri LRIS: 1,473 boundaries [E94].
    - Ontario ARA: 5,582 polygons [E12].
    - BC Notice of Work permitted mine areas: 2,262 polygons with annual max tonnage [E25].
    - Pennsylvania historic surface industrial-mineral permits [E76].
    - Everywhere else, the permitted footprint must be inferred from acres plus parcels or imagery (DESIGN).

16. **The permitting pipeline and its failures are observable in places.**
    - NC DEMLR records carry hearing dates and outcomes (Pending 28, Denied 8, Withdrawn 66) [E84].
    - CEQAnet carries quarry MND/EIR/NOD filings [E56].
    - BC Notice of Work carries application, public-comment and start/end dates [E25].
    - Together these give a free empirical prior for p(approve) and time-to-permit in the gym's greenfield option (DR1:200–203).

17. **Most of Canada's site-level geology and tenure data is under open licences**, which matters for redistribution in the gym:
    - Quebec SIGÉOM "Granulats" CSV/SHP: CC BY 4.0 [E19].
    - BC NoW: OGL-BC [E24].
    - Ontario ARA: OGL-Ontario [E11].
    - NPRI: OGL-Canada [E04].
    - The U.S. state files that carry tonnage (VA, PA, OK) state no licence; treat them as public records and cite them (OPEN).

### 1.2 The ten highest-value state and provincial sources

| Rank | Source | Why it matters | Anchor |
|---|---|---|---|
| 1 | Virginia Energy DMM `Production.xls` + `ActivePermits.xls` | Permit-level tons, hours and employees, 1986–2025; acres by permit | [E79]–[E82] |
| 2 | PA DEP Industrial Minerals annual workbooks, 2012–2025 | Permit-level tons, acres, explosives and hours | [E73]–[E75] |
| 3 | Ontario ARA Aggregate Site Authorized + TOARC statistics | Polygons with max tonnage, plus municipal production 1998–2025 | [E11]–[E16] |
| 4 | TxDOT AQMP BRSQC/CRSQC + TCEQ APO | Quality-rated sources and the geocoded registration universe | [E37]–[E43] |
| 5 | Oklahoma DOM production reports | County × product (× company in some years) tonnage | [E88][E89] |
| 6 | WSDOT ASA layer and reports | Geocoded sources with test data and expiry | [E57][E58] |
| 7 | California DMR All Mines + Caltrans APP + CGS MS 52 | Mine universe, qualification and regional reserve/demand targets | [E47]–[E54] |
| 8 | Iowa DOT IM T203 | 697 sources with durability and friction classes | [E92] |
| 9 | NRCan/StatCan provincial production (2025p) | Provincial S&G vs stone, quantity and value | [E07][E08] |
| 10 | NC DEMLR permits + NCDOT supplier-facility GIS | Permits with hearing dates, plus a daily DOT-approved facility layer | [E84][E85] |

Honourable mentions:
- SCDOT QPL 2, for its test data [E87].
- NY DEC mines [E95].
- MO LRIS boundaries [E94].
- BC Notice of Work permitted mine areas, with max-tonnage fields [E25].
- Caltrans Contract Cost Data [E48].
- NPRI, for its lower bound and geocodes [E06].

### 1.3 The worst traps (detailed in §4)

1. **Installed bid price ≠ FOB quarry price** (DR1:261). Dashboards also average over quantity and region [E40][E48].
2. **Permit ≠ production ≠ capacity.**
   - Ontario `MAX_TONNAGE` is a licence ceiling, and some licences are "unlimited" [E12].
   - BC `PROPOSED_ANNUAL_MAX_TONNAGE` is also a ceiling [E25].
   - TCEQ standard-permit crushers are capped at 200 tph and 2,640 h [E44].
3. **Production rows repeat across permits of the same site** in PA DEP. Gettysburg Quarry and Gettysburg Quarry North both show 193,414 t [E75]. Naive summing double-counts.
4. **The NPRI threshold creates selection bias.** Only facilities at ≥500,000 t appear [E01].
5. **Confidentiality rules differ by source:**
   - CA PRC 2207(g): ≥3 operations per published aggregate [E51]
   - TOARC: ≥3 clients [E16]
   - StatCan/NRCan: "x" [E08]
6. **DOT qualification is source × product × time.**
   - WSDOT ASA blocks expire separately [E57].
   - Caltrans APP lasts up to 1 year [E47].
   - Iowa lists only sources tested within 10 years [E92].
   - The KY Aggregate Source Book is explicitly **not** the approved list [E93].
7. **"Cleared" is not "qualified."** ADOT's Cleared Material Sources list is an environmental clearance [E67].
8. **Exemptions hide whole classes of pits.**
   - TCEQ exempts public-works-only and captive pits [E43].
   - Nevada exempts aggregate pits from reclamation permits [E70].
9. **Units differ:**
   - Canada uses metric tonnes [E08].
   - PA, OK and VA report "tons", presumed short tons (OPEN).
   - Quebec duties are per tonne or per m³ [E20].
10. **Licence and terms traps:**
    - Map Sheet 52 is "all rights reserved" [E53].
    - TOARC is marked "internal use" [E17].
    - BC aggregate potential maps are "Access Only" [E26].
    - Texas StratMap has no explicit licence [E46].

---

## 2. Catalogue

### 2.0 Conventions and cross-cutting notes

**Entry template.** Each entry gives:
- **Pub/URL:** publisher and exact URL(s).
- **Cov:** coverage, grain, latest vintage and cadence.
- **Fmt:** format and access.
- **Keys:** key fields and join keys.
- **Terms:** licence or terms.
- **Bias:** suppression, exemptions and other biases.
- **Answers:** the simulation questions served, using the codes defined at the top.

**Join keys to the national site spine (DESIGN)**
- **No state or provincial source verified today carries the MSHA mine ID or the EPA FRS ID.**
  - The Nevada Mine Directory "mine ID" may be the MSHA ID (OPEN; West sub-agent).
  - Every state record therefore joins the spine by a **crosswalk** with this schema: `site_xref(site_id, source, source_key, source_vintage, match_method ∈ {exact_id, name+county, name+coords≤R, polygon_contains, manual}, match_score, valid_from, valid_to)`.
- The usable state keys are:
  - TCEQ RN/CN (link to TCEQ Central Registry and FRS, FACT[U])
  - SMARA Mine_ID `91-CC-NNNN`
  - TxDOT producer code `DDCCCSS`
  - WSDOT ASA `prefix-county-pit`
  - NC `PERMIT_NUMBER`
  - PA DEP permit number and eFACTS `SITE_ID`
  - Virginia DMM permit (e.g. `90322AB`)
  - MO `PERMIT_NO`
  - NY `MINEID`
  - Iowa DOT A-number `A01002`
  - KYTC `AGP000201`
  - SCDOT `SC237`
  - INDOT source code + Q-number
  - OK DOT producer code `m002303502`
  - Ontario `ALPS_ID`
  - BC `PERMIT_NO` / `MINE_NUMBER`
  - NPRI ID
- **Never collapse:**
  - several permits at one operation → one `site_id` (DR1:306);
  - the same company's quarry and its redistribution yard → separate nodes. The KYTC book and the Iowa T203 transload report list redistribution yards explicitly [E93][E92].

**The FHWA links page to state aggregate-producer lists is not reliable.**
- `https://www.fhwa.dot.gov/pavement/aggregates/producers.cfm` returned an FHWA "SERVER ERROR" page on 2026-11-28 [E105].
- It is still indexed by search engines.
- DESIGN: do not use it as a registry. Maintain our own `state_source_registry` with URL, hash and last-seen date.

**Federal cross-reference only.** BLM MLRS "Mineral Materials" (sales and free-use permits on federal land) is a national feature service, modified 2026-10-19 [E107]. It is the federal analogue of the state permit layers for the western states. R6a covers it.

---

### 2.1 Texas

**TX-1 · TxDOT AQMP Bituminous Rated Source Quality Catalog (BRSQC) · FACT**
- **Pub/URL:**
  - TxDOT Materials & Tests Division, Soils & Aggregates Section.
  - Current: `https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf`.
  - The old `.../mpl/brsqc.pdf` returns 404.
  - Archive pattern: `.../docs/mpl/archive/brsqc-MMDDYY.pdf`. Editions back to 2017 were seen in search (FACT[U]).
- **Cov:**
  - Statewide plus out-of-state; one row per source × material code.
  - Latest edition 2026-06-30; semiannual. Sources are sampled at least twice a year under Tex-499-A [E37].
- **Fmt:** PDF tables only, so rows must be extracted from the PDF (DESIGN: extract with a PDF table parser plus manual QA).
- **Keys:**
  - Source (producer), Facility (pit/quarry), Producer Code, Material Code.
  - Tests: HMA SAC, ST SAC, RSLA (LA abrasion), RSSHM/RSSST (Mg soundness), RSMD (Micro-Deval), RSAI (acid insoluble).
  - The legend also defines freeze-thaw, absorption and others [E37].
  - **Producer code `DDCCCSS`:** 2-digit TxDOT district + 3-digit county (alphabetical 001–254) + 2-digit sequence.
  - Out-of-state sources use district `00` with county codes 401 Mexico, 501 Arkansas, 503 New Mexico, 504 Oklahoma [E38].
- **Terms:** public; no licence stated (FACT[U], West sub-agent).
- **Bias:**
  - Ratings use only material supplied to TxDOT projects.
  - An asterisk means project testing is required.
  - There are no coordinates and no ASR class.
- **Answers:** DQ (source × product qualification with test values); SN (names the qualified subset); XB (Mexico and neighbouring-state sources).

**TX-2 · TxDOT AQMP Concrete Rated Source Quality Catalog (CRSQC) · FACT**
- **Pub/URL:** `https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf`. The Material Producer List hub page was updated 2026-10-01 [E39]: `https://www.txdot.gov/business/resources/materials/material-producer-list.html`.
- **Cov:** June 30, 2026 edition; semiannual [E38].
- **Keys:**
  - Tests: RSLA, RSSM, RSMD, CA-RSAI, CoTE (coefficient of thermal expansion), FA-RSAI.
  - Same producer code as TX-1. No ASR column [E38].
- **Bias:** ratings do not exempt a source from project QA. Natural aggregates are exempt from the FDMP/BABA text (FACT[U]).
- **Answers:** DQ for PCC; joins TX-1 on producer code.

**TX-3 · TxDOT bid-item averages, bid tabulations and upcoming-letting quantities · FACT**
- **Pub/URL:**
  - Hub: `https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html`.
  - Average-cost dashboard: `https://tableau.txdot.gov/views/BidItemAverageCost/BidItemAvgCostDashboard`. It covers 24 months, statewide or district, refreshes daily at 06:00, and replaced the 3- and 12-month "Average Low Bid Unit Price" documents [E40].
  - Upcoming items (unofficial 42–22 days before letting, official ≤21 days; hourly): `https://tableau.txdot.gov/views/OfficialandUnofficialBidItems4_8v2/OfficialUnofficialBidItems` [E40].
  - Bid tabs dashboard (24 months): `https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-tabulations-dashboard.html`. Pre-2025 archive: `https://www.dot.state.tx.us/business/bt.htm` [E41].
- **Fmt:** Tableau, exportable through the toolbar (FACT[U]). The old static HTML average pages are stale, last updated around August 2024 (FACT[U]).
- **Keys:** bid item code (e.g. flexible base, riprap, aggregate items), district, county, letting date, quantity, unit price, bidder rank.
- **Terms:** TxDOT says the dashboards are informational; the official record is ESBD and the proposal (FACT[U]).
- **Bias:** installed prices (DR1:261); quantity effects; unbalanced bids.
- **Answers:** BP (envelope of delivered-installed prices); DP (item quantities 3–6 weeks ahead).

**TX-4 · TCEQ Aggregate Production Operations (APO) registrations · FACT**
- **Pub/URL:**
  - Open dataset `https://data.texas.gov/api/views/9ixa-7k3m.json` (Socrata; CSV, JSON, GeoJSON, KML).
  - Program page `https://www.tceq.texas.gov/goto/apo`.
  - Search `https://www2.tceq.texas.gov/apo_dpa/`.
  - Companion "Aggregate Production Site Map" `https://data.texas.gov/dataset/Aggregate-Production-Site-Map/23n7-k2v6` (FACT[U]).
- **Cov:**
  - One row per registered extraction location: 1,077 rows, all ACTIVE.
  - Rows updated 2026-11-27 [E42].
  - Registration is renewed annually, at least 10 business days before extraction [E43].
- **Keys:**
  - registration, CN (customer), RN (regulated entity), site_name, county, site_latitude/longitude, material_type, area_disturbed (acres), registration and expiry dates [E42].
  - Material mix (top values): LIMESTONE 272; GRAVEL;SAND 196; SAND 165 [E42].
  - RN/CN link to TCEQ air and water permits and the Central Registry (FACT[U] for FRS linkage).
- **Fee tiers by disturbed acres:** $474 to $1,500 under 30 TAC 342 [E43].
- **Terms:** Texas open-data portal (OPEN: licence text not checked).
- **Bias:**
  - Material used exclusively on state or local public-works projects is exempt, as is captive or on-site use (cement, lime, lightweight aggregate).
  - DOT and county borrow pits are therefore under-represented [E43].
- **Answers:** SN (geocoded commercial universe); PR (disturbed acres). Not PT.

**TX-5 · TCEQ air authorizations for rock crushers · FACT**
- **Pub/URL:**
  - `https://www.tceq.texas.gov/permitting/air/newsourcereview/mechanical/permcrush.html`.
  - Pending-NSR report `https://www.tceq.texas.gov/assets/public/permitting/air/reports/applications/nsr-pending-permits.html` (FACT[U]).
- **Cov:** Permanent rock/concrete crusher Standard Permit: ≤200 tph, ≤2,640 operating hours per 12 months, setbacks of 200 ft and 440 yd [E44].
- **Answers:**
  - PR and capacity: the standard-permit ceiling is about 528,000 t/yr per crusher (DESIGN arithmetic: 200 × 2,640).
  - DP: the pending-NSR pipeline lists new crushers. Join on RN.

**TX-6 · Vulcan Comal County quarry (FM 3009/SH 46) · FACT[U]**
- **History:**
  - TCEQ granted the air permit in 2019.
  - The district court reversed it in 2021; the appellate court restored it in 2022.
  - The Edwards Aquifer WPAP was approved in July 2024 [E45].
  - No 2025–2026 operating status was found (OPEN).
- **Answers:** a calibration case for the permit→production lag of ≥7 years (DR1:97, DR1:312).

**TX-7 · TxGIO StratMap Land Parcels · FACT**
- **Pub/URL:**
  - `https://www.geographic.texas.gov/stratmap/land-parcels.html`.
  - Service `feature.geographic.texas.gov/arcgis/rest/services/Parcels/stratmap25_land_parcels_48/MapServer` (FACT[U]).
- **Cov:** Not all counties. TxGIO attempts an annual refresh from each appraisal district; the latest seen is 2025 [E46].
- **Terms:** free; no explicit licence [E46].
- **Answers:** PX: ownership and land use around TCEQ APO points; parcel polygons as a proxy for the permit footprint.

**TX-8 · State-land royalties (GLO, TPWD) · FACT[U]**
- The GLO Hard Minerals program leases state land for sand, gravel, caliche and limestone.
- TPWD permits sand and gravel in state riverbeds (Parks & Wildlife Code ch. 86).
- Shell is priced at $1.25/cu yd (31 TAC §69.121).
- No published sand-and-gravel royalty schedule was found (OPEN).
- **Answers:** a minor PR/BP input.

---

### 2.2 California

**CA-1 · Caltrans Aggregate Prequalification Program (APP) list · FACT**
- **Pub/URL:** program page `https://dot.ca.gov/programs/engineering-services/aggregate-prequalification-program`; list `https://mets.dot.ca.gov/aml/AggregatePrequalificationProgram.php?print=yes`.
- **Cov:** 40 sources, including non-SMARA sources in Canada and Mexico; updated 11/23/2026 [E47][E32].
- **Keys:**
  - SMARA # (or state/country), Mine Name, Mine Operator, Aggregate Size, QC/QA DIME Sample IDs, Authorization Expiration Date, BABA columns [E47].
  - Test values sit behind the DIME IDs.
- **Bias:**
  - Validity is up to 1 year.
  - The APP covers only the prequalified subset; ASR-innocuous listing is handled separately on the Authorized Materials List (FACT[U]).
- **Answers:** DQ; XB (BC and Mexico sources supplying California); joins DMR on SMARA Mine_ID.

**CA-2 · Caltrans Contract Cost Data · FACT**
- **Pub/URL:** `https://sv08data.dot.ca.gov/contractcost/` (mirror `d8data.dot.ca.gov/contractcost/`).
- **Cov:** 3,476,161 records, 1993–2026, latest bid open imported 11-03-2026, refreshed about every two weeks [E48].
- **Fmt:** query UI only. It returns average, weighted average and standard deviation, and an escalated price using the general Caltrans Construction Cost Index [E48].
- **Bias:**
  - Installed prices.
  - Escalation uses a general cost index, not an aggregate index.
  - No CSV export; would require scraping, so check the terms first (OPEN).
- **Answers:** BP envelope by district and item; DP when combined with "Bids Opened & Awarded" (FACT[U]).

**CA-3 · DOC Division of Mine Reclamation "All Mines" / Mines Online (MOL) · FACT**
- **Pub/URL:**
  - Viewer `https://maps.conservation.ca.gov/mol/index.html`.
  - REST `https://gis.conservation.ca.gov/server/rest/services/MOL/MOLMinesNoAB/MapServer/0`.
  - data.gov "DMR All Mines", last modified 2026-11-16, **CC BY** [E49].
- **Cov:**
  - 1,976 records [E49].
  - PriProduct: Sand and Gravel 1,079; Stone 107; Decomposed Granite 89; Rock 81; Limestone 46 [E49].
  - ReportYear 2025 for 996 records (FACT, West sub-agent count).
- **Keys:** Mine_ID (`91-CC-NNNN`), MineName, Latitude/Longitude, LAS (lead agency), ReportYear, Acres_Dist, MineStatus, Operator/Owner, Permit_Num, PermitAcre, PriProduct, FaceAmount (financial assurance) [E49].
- **Bias:** operator-reported coordinates, which DOC disclaims; no production.
- **Answers:** SN; PR (permitted and disturbed acres; financial assurance as a proxy for closure liability).

**CA-4 · AB 3098 Eligible List (SMGB) · FACT (access path only)**
- **Pub/URL:** page `https://www.conservation.ca.gov/smgb/Pages/AB-3098-List.aspx`. The list is obtained by request via `https://filerequest.conservation.ca.gov/RequestFile/79092` and is e-mailed "until updated to ADA standards" [E50].
- **Answers:** DQ/legal eligibility. Only listed mines may sell to state agencies (PCC 10295.5, FACT[U]). The current posting date is OPEN.

**CA-5 · SMARA annual reports: production is confidential · FACT**
- PRC 2207(g): production, reserves and depletion rate "may not be disclosed". Statistical aggregates must combine ≥3 operations [E51].
- **Answers:** a negative result for PT. Only lead-agency or region aggregates are possible; no current bulletin was found (OPEN).

**CA-6 · CGS Map Sheet 52 "Aggregate Sustainability in California" (2026 edition) · FACT**
- **Pub/URL:** Supplement `https://www.conservation.ca.gov/cgs/Documents/Publications/Map-Sheets/MS_052-Aggregate-Sustainability-2026-Supplement-a11y.pdf`; map `.../MS_052-Aggregate-Sustainability-2026-Map-a11y.pdf` (FACT[U]).
- **Edition history:** 2002, 2006, 2012, 2018 and 2026 (FACT[U] for the earlier editions).
- **Cov:**
  - Conditions as of 2024-01-01; 50-year demand from 2024 to 2073.
  - Statewide 50-year demand about 8.0 billion tons vs permitted reserves about 7.2 billion tons.
  - Historic consumption about 145 Mt/yr (1991–2023), or 4.1 t per capita per year [E52].
  - 24 study areas: 2 have ≤10 years of reserves, 7 have 11–20, 7 have more than 50 [E52].
- **Selected study areas (FACT [E52], West sub-agent extraction):**

  | Study area | Permitted reserves (Mt) | 50-yr demand (Mt) | Years |
  |---|---|---|---|
  | San Fernando Valley–Saugus Newhall | 9 | 754 | ≤10 |
  | San Bernardino | 133 | 636 | ≤10 |
  | Stockton–Lodi | 167 | 479 | 11–20 |
  | Palmdale | 120 | 537 | 11–20 |
  | Western San Diego | 224 | 374 | 21–30 |
  | South San Francisco | 478 | 651 | 31–40 |
  | Temescal Valley–Orange County | 861 | 836 | >50 |
  | Greater Sacramento | 1,480 | 1,026 | >50 |

- **Terms:** "All rights reserved; no reproduction without written consent" [E53]. Cite and derive; do not redistribute the PDF or maps.
- **Answers:** VT (regional reserve life and demand); PR; the P-C region geography for the twin's market partition. **TARGET:** the twin's 2024 reserve/demand ratios by study area within ±20% of MS 52 (DESIGN choice of tolerance).

**CA-7 · CGS Mineral Land Classification GIS · FACT**
- **Pub/URL:** `https://gis.conservation.ca.gov/server/rest/services/CGS/IW_MineralResourcesProgram/MapServer`.
- **Layers:** Petition Reports, Area Studies, County Studies, Production Areas, **Production-Consumption Regions**, MLC Reports, and an MLC link table [E54].
- MRZ zone polygons were not found in the service. They are on the plates of individual Special Reports (FACT[U]).
- **Answers:** resource maps; market partition.

**CA-8 · CGS California Non-Fuel Mineral Production (Bulletin B-233, 2023) · FACT**
- **Pub/URL:** `https://www.conservation.ca.gov/cgs/minerals/mineral-production`.
- **Cov:** latest edition is production year 2023, built from DMR and USGS data [E55]. Commodity and county tables were not checked (OPEN).
- **Answers:** VT (state totals).

**CA-9 · CEQAnet (Governor's Office of Land Use and Climate Innovation) · FACT**
- **Pub/URL:** `https://ceqanet.lci.ca.gov/`. Example project `https://ceqanet.lci.ca.gov/Project/2025041056`: Lynx Cat Mountain Quarry Expansion, from 48.2 to 161.7 acres, with APNs; MND received 4/21/2025; NOD received 7/25/2025 [E56].
- **Fmt:** per-project CSV via `/Search?Sch=<SCH>&OutputFormat=CSV`. Keyword search is very broad, and CSV export is limited to results under 10k [E56].
- **Answers:** DP and PR pipeline (expansions, new pits, reclamation-plan amendments) with APNs that join to county parcels.

**CA-10 · Parcels · FACT[U]**
- No free statewide parcel layer exists; options are county-by-county or commercial [E108].
- **Answers:** PX is county-only.

---

### 2.3 Florida

**FL-1 · FDOT State Materials Office: aggregate source approval and the MAC "Aggregate Sources" listing · FACT (link) / FACT[U] (content)**
- **Pub/URL:**
  - `https://www.fdot.gov/materials/quality/programs/materialsacceptance/documentation/aggregates.shtm` links "Aggregate Sources: a listing of sources with accepted quality control plans" at `https://mac.fdot.gov/smoreports` [E99].
  - That host returned **403** to automated fetching on 2026-11-28 [E99].
  - Mine approval instructions: `https://fdot.gov/materials/laboratory/geotechnical/aggregates/mineapproval.shtm` (FACT[U]).
- **Cov:** in-state, out-of-state and out-of-country mines and redistribution terminals (FACT[U]). FAC 14-103 defines mine Types I/II/III by distance from a District Materials Office (FACT[U], Cornell LII snippet).
- **Keys:** FDOT mine number. The format (e.g. `87-090`) is FACT[U]. Product codes are FACT[U].
- **Answers:** DQ; SN for terminals; XB (Bahamas, Mexico and Nova Scotia terminals are expected on the list: HYPOTHESIS. Test: export the MAC listing and look for out-of-country mine numbers).

**FL-2 · FDEP Mining & Mitigation Program · FACT**
- **Pub/URL:** `https://floridadep.gov/water/mining-mitigation`. Sub-pages cover limestone/shell/dolomite and clay/gravel/sand.
- **"All Florida mines" web map:** `https://fdep.maps.arcgis.com/home/webmap/viewer.html?webmap=5e9c6b6487234004a74471292fe2e415` [E101].
- **Jurisdiction:** water management districts permit borrow pits without on-site processing; FDEP handles the rest (ERP) [E101].
- **Answers:** SN and PR. The layer schema and whether it can be exported are OPEN; inspect the web map's operational layers next pass.

**FL-3 · Miami-Dade Lake Belt mitigation fee (F.S. 373.41492) · FACT**
- **Pub/URL:** `http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0300-0399/0373/Sections/0373.41492.html`.
- **Rate:** 5¢ per ton of limerock and sand extracted and sold, from 2018-01-01. The rate was 25¢ in 2016 and 15¢ in 2017. The 6¢ water-treatment fee expired 2018-07-01 [E100].
- **Collection:** collected by the miner and remitted to DOR by the 20th of the following month [E100].
- **HYPOTHESIS:** Lake Belt tons sold ≈ fee receipts ÷ $0.05. Test: find DOR or SFWMD Lake Belt trust-fund receipts by year, then compare to USGS Florida crushed-stone totals and the Lake Belt producers' disclosures.
- **Answers:** PT proxy for the single most important South Florida supply node (DR1:99, DR1:318).

**FL-4 · Florida statewide parcels (FDOR tax-roll GIS via the Florida Geographic Information Office) · FACT[U]**
- Annual statewide cadastral release (FACT[U]). The licence was not checked (OPEN).
- **Answers:** PX.

---

### 2.4 Georgia

**GA-1 · GDOT Qualified Products Lists for aggregates · FACT[U]**
- **Pub/URL:** QPL hub `https://dot.ga.gov/GDOT/pages/QPL.aspx`; aggregate-supplier guidance `https://www.dot.ga.gov/PartnerSmart/Materials/Documents/qplproducts/aggregatesupplier.pdf` [E104].
- **Structure:** an older SOP describes QPL 1 as fine aggregate sources (Section A standard, Section B temporary) and QPL 2 as coarse aggregate sources [E104].
- **Indirect FACT:** SCDOT QPL 2 reproduces GDOT test results for Georgia quarries (Heidelberg Athens and Monroe County) [E87].
- **Answers:** DQ. The current QPL files need a non-JS fetch (OPEN).

**GA-2 · GA EPD Surface Mining Unit (permits under the Georgia Surface Mining Act) · FACT[U]**
- No public permit GIS layer was found in the ArcGIS Online catalogue on 2026-11-28 (FACT: catalogue query returned 0).
- **Answers:** SN and PR; an open-records request is likely needed (OPEN).

**GA-3 · Parcels · FACT[U]**
- No free statewide layer; county assessors only.

---

### 2.5 North Carolina

**NC-1 · NC DEQ DEMLR Mining Permits (feature service) · FACT**
- **Pub/URL:**
  - `https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/NC_Mining_Permits/FeatureServer/0` (NCDEQ account).
  - Viewer `https://ncdenr.maps.arcgis.com/apps/View/index.html?appid=0e67f71c4a0d4deb8da73f1b42f4b577` [E84].
- **Cov:**
  - 2,424 permit records; latest `LAST_UPDATE_DATE` about 2026-01-28; `CALENDAR_YEAR` up to 2025 [E84].
  - Status: Released 1,523; Active 743; Withdrawn 66; Inactive 32; Pending 28; Revoked 24; Denied 8.
  - Commodity: Sand and Gravel 1,778; Crushed Stone 229 [E84].
- **Keys:**
  - PERMIT_NUMBER, permittee, LOCATION_NAME, county, LATITUDE/LONGITUDE, COMMODITY_CODE.
  - Acreage: TOTAL_ACRES_PERMITTED, BONDED_ACRES, BOND_AMOUNT, NEW_ACRES_AFFECTED_TOTAL, NEW_ACRES_RECLAIMED, ACRES_CURRENT_TOTAL.
  - Dates: ORIG_ISSUE_DATE, EXPIRATION_DATE, **HEARING_DATE**, DATE_DENIED, last inspection, NOV/NOD dates [E84].
- **Terms:** no licence text on the service (OPEN).
- **Bias:** points only. Production is not collected, but annual reclamation reports give acres affected.
- **Answers:** SN; PR (permitted and bonded acres; denied and withdrawn = failed-entry events); DP (hearing dates as a permitting-pipeline signal); VT (entry and exit history for the gym's permit-approval model).

**NC-2 · NCDOT approved supplier facilities (HiCAMS → GIS) · FACT**
- **Pub/URL:**
  - Metadata `https://xfer.services.ncdot.gov/gisdot/Metadata/MaterialsTest/NC%20Materials%20Supplier%20Facilities.pdf`.
  - Distributed through Go! NC (`https://ncdot.maps.arcgis.com/home/index.html`).
  - Producer lookup `https://apps.ncdot.gov/vendor/ApprovedProducts/Producer.aspx`, with facility types "Coarse Aggregate" and "Fine Aggregate" and Plant IDs such as "FA338" [E85][E86].
- **Cov:**
  - Facility points approved by the Materials & Tests Unit, including coarse and fine aggregate.
  - Updated the next day from HiCAMS; one record per inspection, so there are duplicates by location [E85].
- **Keys:** Plant ID, company, facility name and address, facility type, eligibility expiration, inspection fields [E85].
- **Bias:** NCDOT approval for aggregates also requires listing on the Aggregate Physical Properties List under the Aggregate QC/QA Program (FACT[U]; 2026 QC/QA manual seen in search).
- **Answers:** DQ (eligibility with expiry); SN for DOT-approved quarries and sales yards (NCDOT allows supply through approved sales yards, FACT[U]).

**NC-3 · NC statewide parcels (NC OneMap) · FACT[U]**
- `https://www.nconemap.gov/pages/parcels` rendered only a heading to the fetcher. The statewide parcel compilation is believed free (FACT[U]); cadence and licence are OPEN.
- **Answers:** PX.

**NC-4 · NCDOT bid averages / letting · FACT[U]**
- NCDOT publishes bid tabulations and item averages through Connect (FACT[U]). The URL was not verified (OPEN).

---

### 2.6 Pennsylvania

**PA-1 · PA DEP Bureau of Mining Programs: Industrial Minerals annual production reports (2012–2025) · FACT**
- **Pub/URL:**
  - Directory `https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/`, with year folders 2012–2025 [E74].
  - 2025 files (all dated 8/21/2026):
    - `2025IndustrialMineralsMines_ListedbyCounty.xlsx`/`.pdf`
    - `2025IndustrialMineralsOperatorsAddressInformation.xlsx`/`.pdf`
    - `2025IndustrialMineralsProductionSites_SummarybyCounty.pdf`
    - `2025IndustrialMineralsStatewideProductionSummary.pdf`/`.xls` [E74]
- **Cov:**
  - Statewide production 103,945,203 tons in 2025 vs 106,554,087 in 2024.
  - Total permitted acres 87,665.2.
  - Employees 5,418; hours worked 6,959,426.
  - **898 mines reporting production in 2025 vs 603 in 2024.** The increase is because small noncoal mines were added to reporting in 2025 [E73].
- **Keys (mines-by-county XLSX):** Company | Permit | Site Name | Permit Acres | Total Tons Production | Mineral (e.g. Limestone, Hornfels, Diabase, Sand & Gravel) | Explosives Used | Number of Employees | Hours Worked | Accidents (fatal/non-fatal) [E75].
- **Terms:** public DEP file share; no licence text (OPEN; treat as public record).
- **Bias and traps:**
  - (i) **Production is repeated across permits of the same site.** Gettysburg Quarry and Gettysburg Quarry North both show 193,414 t, and two Fairfield Quarry permits both show 722 t [E75]. DESIGN: dedupe on (company, site name, tons, hours) before summing.
  - (ii) The break in series in 2025 is due to the small-noncoal inclusion [E73].
  - (iii) "Industrial minerals" includes non-aggregate rock such as roofing granules (Specialty Granules Inc.). Filter by mineral and company.
  - (iv) Units are "tons", presumed short tons (OPEN).
- **Answers:** **PT** at permit/site level for 14 years; tons per hour and tons per employee (calibrates MSHA-hours models, DR1:255–257); explosives per ton (cost-model input); VT.

**PA-2 · PA DEP mining GIS (DistrictMiningOperations) and industrial-mineral operation points · FACT**
- **Pub/URL:**
  - `https://gis.dep.pa.gov/depgisprd/rest/services/DistrictMiningOperations`. It holds `DMO_MiningPermitsIndustrialMineralsSurfaceHistoric` (polygons) and `DMO_MiningPermitsIndustrialMineralUndergroundActive`. No active surface industrial-minerals permit service was listed [E76].
  - Points layer "Industrial Mineral Mining Operations": 4,972 points with eFACTS CLIENT_ID, SITE_ID, primary-facility fields and compliance status. It is hosted by a PA Department of Health ArcGIS account, a re-host of DEP data [E77].
  - DEP's own copy is believed to be on PASDA (FACT[U]).
- **Keys:** eFACTS SITE_ID/CLIENT_ID; permit number via the primary facility.
- **Answers:** SN, PR (historic surface permit polygons).
- **OPEN:** whether active surface industrial-minerals permit polygons are published (eMapPA was not checked).

**PA-3 · PennDOT Publication 34, Bulletin 14 "Aggregate Producers" · FACT[U]**
- **Pub/URL:** listed on PennDOT's "Construction Bulletins & Publication Information" page (`https://www.pa.gov/agencies/penndot/programs-and-doing-business/construction/construction-bulletins-and-publication-information.html`), with a "Bulletin 14 Supporting Information (PDF)" [E78]. The page body did not render to the fetcher.
- **Cov:** producers who have demonstrated the ability to meet specification for the listed type and source. "Listing … does not provide assurance" [E78].
- **Use beyond PennDOT:** DGS procurement requires Bulletin 14 sources (FACT[U]).
- **Keys:** PennDOT supplier/source code and skid-resistance level (SRL) class (FACT[U]).
- **Answers:** DQ (SRL is the key polish/friction attribute for surface courses).

**PA-4 · PennDOT ECMS bid results and item price history · FACT[U]**
- Exists per prior knowledge. The URL was not verified (OPEN).

**PA-5 · Parcels · FACT[U]**
- No statewide free parcel layer; county by county.

---

### 2.7 Ohio

**OH-1 · ODNR Division of Geological Survey, "Report on Ohio Mineral Industries" (annual) · FACT (2020 structure) / FACT[U] (2024 edition)**
- **Pub/URL:**
  - 2020 edition `https://dam.assets.ohio.gov/image/upload/ohiodnr.gov/documents/geology/IM1_2020_Wright_2021.pdf` (33 pp.).
  - Directories of operators and commodity summaries: "ohiodnr.gov/industrialminerals" per the report, but that short URL returned 404 on 2026-11-28 [E96].
  - The 2024 edition was reported released by news in November (FACT[U]) [E97].
- **Cov:**
  - County × use tables for limestone & dolomite, sand & gravel, sandstone/conglomerate, clay and shale; county employment.
  - 2020: limestone & dolomite production 67,199,822 t, sales 67,792,822 t; sand & gravel production 33,248,864 t, sales 32,556,986 t [E96].
  - **The production figures are estimates, because many operators do not know actual production** [E96].
- **Keys:** county; operator directories (company, commodity, county) as appendices or digital files [E96].
- **Bias:** no tonnage per operator in the main tables. County cells may be withheld (OPEN).
- **Answers:** PT at county × use, annually; VT.

**OH-2 · Ohio DOT certified aggregate suppliers (Supplement 1069/1072) · FACT**
- **Pub/URL:**
  - `https://www.dot.state.oh.us/Divisions/ConstructionMgt/Materials/Pages/CertifiedSuppliers.aspx`.
  - It links a CMS Portal report "Certified Aggregate": `https://cmsportal.dot.state.oh.us/Home/ViewExtReport?RptNme=CMSPortal%252fpublic%252f07000-MaterialsAndTesting-7015-CertifiedSuppliersAggregate&RptTitle=Certified%20Aggregate` [E98].
- **Keys:** ODOT supplier number (FACT[U]).
- **Answers:** DQ. The fields are not yet seen (OPEN).

**OH-3 · ODNR Division of Mineral Resources Management industrial-minerals permits · FACT[U]**
- Permits under ORC 1514 (FACT[U]). GIS availability is OPEN.

**OH-4 · Ohio severance tax on limestone/dolomite and sand/gravel (per ton) · FACT[U]**
- **HYPOTHESIS:** published severance receipts by mineral ÷ statutory rate = taxable tons. Test: locate the Ohio Dept. of Taxation severance data series and compare with OH-1.

---

### 2.8 Illinois · mostly FACT[U] in this pass

- **IL-1 · IDOT Bureau of Materials aggregate source and producer lists (AGCS / Qualified Producer List) · FACT[U].**
  - Freeze-thaw-rated sources.
  - **Answers:** DQ. URL OPEN.
- **IL-2 · IDNR Office of Mines and Minerals, Land Reclamation Division (Surface-Mined Land Conservation and Reclamation Act permits for aggregate) · FACT[U].**
  - **Answers:** SN, PR.
- **IL-3 · ISGS industrial-minerals directory and aggregate resource maps · FACT[U].**
- **IL-4 · Thornton Quarry / MWRD reservoir case (DR1:208) · FACT[U].** A post-mining real-estate option example.
- **Note:** the ArcGIS Online catalogue returned no Illinois mine or permit feature services on 2026-11-28 (FACT, catalogue query).

### 2.9 Indiana

**IN-1 · INDOT Certified Aggregate Producer Program (CAPP) list · FACT**
- **Pub/URL:** `https://www.in.gov/indot/doing-business-with-indot/files/apl03.pdf`.
- **Cov:**
  - Dated April 13, 2026 [E91].
  - Specification 917 and ITM 211; SiteManager material codes 904M00010 to 904M06950 [E91].
  - **176 certified producers: 149 in IN, 7 KY, 6 OH, 4 IL, 3 MI** (my count) [E91][E33].
- **Keys:** INDOT Source Code (e.g. `2410`, `AGG0151`), producer name, city/state, Q-number (e.g. `Q012184`) [E91].
- **Bias:** certification ≠ every product class. Ledge and class detail is in other lists (FACT[U]).
- **Answers:** DQ; XB (interstate supply into Indiana: Michigan, Kentucky and Illinois quarries); SN.

- **IN-2 · Indiana Geological and Water Survey mineral-industry directory/map; DNR Division of Reclamation (non-coal) · FACT[U].**
- **IN-3 · IndianaMap statewide parcels · FACT[U].** **Answers:** PX.

### 2.10 Missouri

**MO-1 · Missouri DNR Land Reclamation Program: effective mine sites and boundaries (via MSDIS) · FACT**
- **Pub/URL:**
  - `https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_LRIS_Effective_Mine_Sites/FeatureServer/0` (points).
  - `.../MO_LRIS_Effective_Mine_Boundaries/FeatureServer/0` (polygons).
  - Both modified 2026-11-02 [E94].
- **Cov:**
  - 737 site points and 1,473 boundary polygons [E94].
  - Commodity: Limestone 339; Sand and/or Gravel 249; Clay 123; Sandstone 10; Granite 7 [E94].
  - Site type: Open Pit 495; In-Stream <5000 188; In-Stream >5000 23 [E94].
- **Keys:** PERMIT_NO, OLD_PRMTNO, SITE_NAME/SITE_NO, ORG_NAME, COUNTY (polygons), COMMODITY, ACRES, EXPIRE, SITESTATUS, ORW (outstanding resource water), STRM_NAME [E94].
- **Answers:** SN; **PR with permit boundaries** (one of the few free state polygon layers); in-stream gravel mining as a distinct supply class.

- **MO-2 · MoDOT aggregate source lists and bid tabs/average prices · FACT[U].** URL OPEN.

### 2.11 Tennessee · FACT[U] in this pass

- **TN-1 · TDOT Qualified Products List (aggregate producers) · FACT[U].**
- **TN-2 · TDEC Division of Water Resources, Mining Section (non-coal surface-mining permits and dataviewers) · FACT[U].** No public feature service was found in the ArcGIS catalogue on 2026-11-28 (FACT, catalogue query).
- **TN-3 · County Mineral Extraction Tax (TCA 67-7-2xx), a per-ton county tax on sand, gravel and crushed stone · FACT[U].**
  - **HYPOTHESIS:** county receipts ÷ rate = county tons. Test: find county-reported collections (Comptroller or county budgets).
- **Indirect FACT:** a Tennessee quarry ("Blue Water Industries, Greenback Quarry") appears on SCDOT QPL 2 with ALDOT test results [E87].

### 2.12 Virginia

**VA-1 · Virginia Energy, Division of Mineral Mining (DMM): permit-level annual tonnage, 1986–2025 · FACT**
- **Pub/URL:**
  - Page `https://energy.virginia.gov/mineral-mining/mineralmining.shtml` [E79].
  - Production `https://energy.virginia.gov/mineral-mining/documents/DATA/Production.xls`.
  - Active permits `https://energy.virginia.gov/mineral-mining/documents/DATA/ActivePermits.xls`.
  - Contractors `.../ActiveContractors.xls`.
  - GIS `https://energy.virginia.gov/webmaps/MineralMining/` [E79].
- **Cov (Production.xls):**
  - Report "DMM REPORT TNPR.06: Comparison of Annually Reported Tonnage Data"; 40 sheets, one per year, from 1986 to 2025.
  - Last saved 2026-04-08 [E80].
  - 2025: 422 permit rows, 68,927,119 t total, 18 permits ≥1 Mt.
  - 2024: 424 rows, 71,438,883 t (my parse) [E81].
- **Keys (Production.xls):** COMPANY NAME | PERMIT (e.g. `90322AB`) | MINE NAME | COUNTY | TYPE (e.g. OP) | EMPLOYEES | Total Hours | # ACCIDS | TONNAGE [E80].
- **ActivePermits.xls:** "DMM REPORT PEPR.33", yearly sheets, last saved 2026-04-15. Fields: COUNTY | COMPANY | MINE NAME/NUMBER | PERMIT | COMMODITY | PERMITTED ACRES | DISTURBED ACRES | ACRES RECLAIMED THIS YR | ORIG PERMIT date [E82].
- **Terms:** public state file; no licence text (OPEN).
- **Bias:**
  - Covers all non-coal minerals; filter by commodity via ActivePermits (e.g. exclude Kimballton lime, kyanite and similar).
  - Tonnage definition (mined vs sold) and units are OPEN.
  - The old `.xls` (BIFF) format needs a parser.
- **Answers:**
  - **PT (40-year permit-level panel)**; tons per hour and tons per employee.
  - PR (acres permitted/disturbed/reclaimed).
  - VT (held out against MSHA-hours models).
  - Entry and exit timing (permit first and last appearance).
- **TARGET:** the twin's Virginia tonnage by county within ±10% of DMM totals for 2015–2025 (DESIGN tolerance).

**VA-2 · Virginia Mineral Mining Commodities (DMM ArcGIS) · FACT**
- **Pub/URL:** `https://services1.arcgis.com/svR4Fvpv5xPThQN4/arcgis/rest/services/Virginia_Mineral_Mining_Commodities_WFL1/FeatureServer`. Modified 2023-12-08, so it is stale relative to VA-1 [E83].
- **Layers:** Hardrock – Construction Aggregate (68), Sand/Gravel/Clay (226), Limestone (74), plus industrial minerals, gemstones, shale and dimension stone [E83].
- **Keys:** PePermit, operator (CiName), mine name, LoX/LoY [E83].
- **Answers:** SN coordinates that join VA-1 on permit.

- **VA-3 · VDOT Materials Division approved aggregate sources; VDOT bid tabs · FACT[U].** URL OPEN. Owner context: Luck Stone, northern Virginia (DR1:310).
- **VA-4 · VGIN statewide parcels · FACT[U].** **Answers:** PX.

### 2.13 Kentucky

**KY-1 · KYTC Division of Materials "Aggregate Source Book" · FACT**
- **Pub/URL:** `https://Transportation.ky.gov/Materials/Documents/AggregateSourceBook.pdf` (56 pp.). Dated September 14, 2026 [E93].
- **Cov:** by highway district (1–12) and type: limestone, sand & gravel, traprock, slag, siltstone, sandstone, quartzite, granite, expanded shale, silica sand, and **redistribution yards** [E93].
- **Keys:** SOURCE NUMBER (e.g. `AGP000201`), name and mailing address, directions, phone, superintendent, county, aggregate technician [E93].
- **Bias:** **explicitly not the approved list.** Only sources on the separate List of Approved Materials meet Sections 804.02/805.02 [E93].
- **Answers:** SN (including yards); DQ (requires joining the List of Approved Materials, FACT[U]; polish/friction classes are believed to be on it, FACT[U]).

- **KY-2 · KY Energy & Environment Cabinet, Division of Mine Permits (non-coal) · FACT[U].** Not found in the ArcGIS catalogue (FACT, catalogue query).
- **KY-3 · Natural-resource severance tax on limestone, sand and gravel (KRS 143A) · FACT[U].** **HYPOTHESIS:** published receipts by mineral or county are a tonnage proxy. Test: KY Dept. of Revenue annual report.

### 2.14 Arizona

- **AZ-1 · ADOT "Cleared Material Sources List" and "Commercial Material Sources with ADOT Environmental Clearance" · FACT[U] (PDF fetch 403).**
  - URL: `https://azdot.gov/sites/default/files/2024-07/ClearedMSList.pdf`, dated 2024-03-19 [E67].
  - **Trap:** this is environmental/cultural clearance, not quality qualification [E67].
  - **Answers:** SN, with some coordinates (FACT[U]).
- **AZ-2 · ADOT E2C2 Bid Item History · FACT[U] (403).**
  - URL: `https://apps.azdot.gov/e2c2/HistoricalPrice.aspx`. It carries the disclaimer "not intended to be a recommended unit price".
  - **Answers:** BP.
- **AZ-3 · Arizona State Mine Inspector "Approved Aggregate Reclamation Plans" · FACT[U].**
  - URL: `https://asmi.az.gov/sites/default/files/documents/files/Approved%20Reclamation%20Plans%202017%20ASMI%20Website.pdf`, dated Q1 2017. Fields: company, mine, county, legal location, approval date [E68]. Legal basis A.R.S. 27-1271 et seq.
  - **Answers:** SN, PR (stale).
- **AZ-4 · Arizona Geological Survey aggregate inventory and Directory of Active Mines · FACT/FACT[U].**
  - A.R.S. 27-112 requires an aggregate resource inventory (FACT[U]).
  - Resource map products: Phoenix database; DM-AM-1 Tucson–Nogales 2025 (FACT[U]).
  - Directory of Active Mines: FY2019 OFR-19-04 with XLS and KMZ (FACT, West sub-agent fetch). Later editions FACT[U].
  - **Answers:** resource maps, SN.
- **AZ-5 · Arizona State Land Department common-variety royalties · FACT[U].** Set by auction with an appraised floor. **Answers:** BP (royalty).

### 2.15 Colorado

- **CO-1 · CDOT Cost Data Book (2022–2026 full-year PDFs) · FACT.**
  - URL: `https://www.codot.gov/business/eema/costdatabook`; text versions e.g. `.../assets/2025costdatabook.txt` (FACT[U]) [E65].
  - Bid tabs archive `https://www.codot.gov/business/bidding/bid-tab-archives/2025` (FACT[U]).
  - **Answers:** BP.
- **CO-2 · Colorado DRMS permits (construction materials 110c/112c) · FACT[U] (site 403 to automated fetch).**
  - Laserfiche search by permit `M-YYYY-NNN`. DRMS refers production questions to counties [E66].
  - **Answers:** SN, PR. No state tonnage.
- **CO-3 · Colorado Geological Survey MS-17 "Nonmetallic mining and processing operations" · FACT.**
  - ArcGIS package (2022) built from the 1981/2002 inventories. Historical.
  - **Answers:** SN (historical seed).
- **CO-4 · Colorado Public Parcels (opt-in counties only) · FACT[U].**
  - URL: `https://gis.colorado.gov/Public/rest/services/Address_and_Parcel/Colorado_Public_Parcels/MapServer/0` [E72].
- **CO-5 · No CDOT approved aggregate-source list · FACT (West sub-agent).** CDOT's Approved Products List has no aggregate sources.
- **Market note:** Vulcan's 2026 acquisition of a southern Colorado rail-served quarry serves DFW (DR1:23, DR1:314). A CO→TX rail edge belongs in XB-domestic.

### 2.16 Minnesota

**MN-1 · MN DNR Aggregate Resource Mapping Program (ARMP) · FACT**
- **Pub/URL:**
  - `https://www.dnr.state.mn.us/lands_minerals/aggregate_maps/index.html`.
  - Completed-county downloads `https://www.dnr.state.mn.us/lands_minerals/aggregate_maps/completed/index.html`.
  - Aggregate Mapper app `https://gis.dnr.state.mn.us/arcgis/apps/experiencebuilder/experience/?id=4a52c593ee2a4b778768300cd62c8af6` [E102].
- **Cov:**
  - 24 counties completed plus parts of St. Louis and Lake; 4 underway; 25 requested.
  - The seven-county metro area was mapped by the MN Geological Survey.
  - Latest product: Yellow Medicine County, 2025-07-22 [E102].
- **Fmt:** GIS package plus a PDF map per county; free [E102].
- **Bias:** county coverage is patchy, and the program is funding-limited [E102].
- **Answers:** resource maps (sand & gravel and crushed-stone potential, with quality); pit surveys (SN).

- **MN-2 · MnDOT aggregate source information (ASIS) and pit maps · FACT[U].** `https://www.dot.state.mn.us/materials/aggregate.html` returned 404 [E110]. Re-locate (OPEN).
- **MN-3 · County aggregate material tax (Minn. Stat. 298.75), per cubic yard or ton, collected by counties · FACT[U].** **HYPOTHESIS:** county receipts are a tonnage proxy. Test: county auditor reports.
- **MN-4 · MnGeo statewide parcels (open counties only) · FACT[U].**

### 2.17 Wisconsin

- **WI-1 · Wisconsin Statewide Parcel Map (V12) · FACT.**
  - URL: `https://www.sco.wisc.edu/parcels/data/`.
  - V12 is about 3.56M records (1.6 GB), from 2026 source data with mostly 2025 tax roll. V13 is tentatively due 2027-06-30. Free; no named licence [E103].
  - Formats: statewide FGDB, plus county SHP/GDB and a REST service [E103].
  - **Answers:** PX (best free statewide parcels among priority states).
- **WI-2 · WisDOT approved aggregate sources report (`225-aggrpt.pdf`) · FACT[U].**
  - URL: `https://wisconsindot.gov/Documents/doing-bus/eng-consultants/cnslt-rsrces/tools/appr-prod/ap-current/225-aggrpt.pdf`. It exceeded the 10 MB fetch limit [E106].
  - **Answers:** DQ.
- **WI-3 · NR 135 nonmetallic mining reclamation (county-administered) · FACT[U].** WDNR annual program reports give acreage (FACT[U]). WisDOT also publishes nonmetallic-mine stormwater feature layers (FACT: ArcGIS catalogue, 2026-07-13).
  - **Answers:** PR.

### 2.18 Michigan · FACT[U]

- **MI-1 · MDOT aggregate source/inventory and Qualified Products · FACT[U].**
- **MI-2 · EGLE: sand-dune mining permits (Part 637). Aggregate pits are otherwise largely under local zoning (township SUP hearings) · FACT[U].**
- **Indirect FACT:** Michigan quarries supply Indiana (INDOT CAPP lists 3 MI producers, e.g. Edwardsburg and Niles) [E91]. Michigan's large lake quarries load self-unloaders; see the LCA data in §2.37 [E31].

### 2.19 New York

**NY-1 · NYSDEC Permitted and Reclaimed Mines · FACT**
- **Pub/URL:** `https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Permitted_and_Reclaimed_Mines/FeatureServer/0` (NYSDEC_PUB account, modified 2026-11-28) [E95].
- **Cov:**
  - 5,050 mines: status R (reclaimed) 3,388, A (active) 1,632, plus Q and E codes.
  - Commodity: Sand and Gravel 4,107; Bluestone 208; Clay 153; Shale 127; Limestone 111; Dolostone 26; Granite 23 [E95].
- **Keys:** MINEID, PERMITTEENAME, MINENAME, STATUS, ACRESAFFECTED, COMMODITY, RECLAMATIONTYPE, MODDATE, LINK (to the DEC mine record), DILMAP [E95].
- **Answers:** SN; PR (affected acres); exits (reclaimed mines are the closure history).

- **NY-2 · NYSDOT Approved List of Materials: fine/coarse aggregate sources · FACT[U].** The materials-bureau URL guessed today returned 404 [E110]. Re-locate (OPEN).
- **NY-3 · NYS tax parcels: public for a subset of counties · FACT[U].**

### 2.20 South Carolina

**SC-1 · SCDOT Qualified Products List 2: Qualified Coarse Aggregate Sources · FACT**
- **Pub/URL:** `https://info2.scdot.org/Materials/QualProd/2 QPL.pdf`. Dated September 30, 2026; 6 pp. [E87].
- **Cov:**
  - 126 distinct SCDOT source numbers (my count).
  - Source rows located in SC (42), NC (37), GA (7) and VA (2), where a state is shown [E87][E34].
  - Includes transfer yards, e.g. "Conrad Yelvington Dist., Hardeeville: transfer stockpiles from Martin Marietta Augusta and Camak quarries" [E87].
- **Keys and test values:** SCDOT No. (`SC237`), supplier/source name/location, LA abrasion loss % (B and C grading), absorption %, bulk dry/SSD/apparent specific gravity, Na-sulfate soundness loss at 5 cycles by size fraction, sand equivalent, notes (rock type: G granite, Gr gneiss, L limestone, LW lightweight, MFG-SS slag) [E87].
  - Values flagged "*NCDOT/GDOT/ALDOT result" are borrowed from other DOTs [E87].
- **Bias:** "for information only". BABA/source-of-production note [E87].
- **Answers:** **DQ with numeric test data**; XB-domestic (NC and GA rock into SC); SN (yards).

- **SC-2 · SC Department of Environmental Services (formerly DHEC) mining permits · FACT[U].** No public feature service was found (FACT, catalogue query). **Answers:** SN, PR.

### 2.21 Alabama · FACT[U]

- **AL-1 · ALDOT approved aggregate source lists (e.g. "List II-1/II-2") · FACT[U].**
- **AL-2 · Non-coal surface-mining regulation and county severance taxes on sand, gravel and limestone (local acts) · FACT[U].** Regulator and receipt publication are OPEN.
- **Indirect FACT:** ALDOT test results are quoted for at least one source on SCDOT QPL 2 [E87].

### 2.22 Iowa

**IA-1 · Iowa DOT Materials IM T203 "General Aggregate Source Information" · FACT**
- **Pub/URL:** current file `https://maple.iowadot.gov/files/t203.pdf` on MAPLE, dated November 04, 2026, 56 pp. The Electronic Reference Library stub points there [E92].
- **Cov:**
  - **697 distinct A-numbered sources** (my count). Only sources sampled or tested within the last ten years are listed [E92].
  - It also links a "Transloads Facilities Report" [E92].
- **Keys and test values:**
  - A-number `A` + 2-digit county + 3-digit sequence (e.g. `A01002`); producer; location (PLSS, e.g. "NE 21 T77N R31W"); beds/ledges.
  - **PCC durability class**: 2 (≥15–20-yr non-interstate), 3 (≥20–25-yr), 3i (interstate ≥30–35-yr); "B" marks bridge-deck overlay eligibility.
  - **HMA friction type** 1–5 [E92].
  - Approval rules are in IM 409 (pore index, salt susceptibility; FACT[U]).
- **Answers:** **DQ with a durability and friction taxonomy that maps directly to product eligibility**; SN (PLSS → coordinates); yards.

- **IA-2 · Iowa Aggregate Source Map (ISU-hosted feature services, 2026-09-08) · FACT (existence).** Unofficial derivative; the schema could not be read [E111].
- **IA-3 · Iowa DOT bid tabs / average prices · FACT[U].**

### 2.23 Oklahoma

**OK-1 · Oklahoma Department of Mines (ODM) production reports · FACT**
- **Pub/URL:** folder `https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/`.
  - 2025 summary: `2025%20Production%20Summary%207.9.26.pdf` [E88].
  - 2025 county × product: `2025%20Jan-Dec%20County%20and%20Product%20Mined%20NC%20Prod%207.9.26.pdf` (FACT[U] content).
  - 2020 by county × product × company: `2020_oklahoma_minerals_production_by_county_product_and_company.pdf` [E89].
  - Also 2018 county and operators; 2019 by county, product and company; 2014–2016 county files (FACT[U]).
  - Agency page `https://oklahoma.gov/mines.html` (annual reports, permit mapping portal `https://map.mines.ok.gov`, non-coal permits for public review) [E112].
- **Cov (2025 calendar year, as of 2026-07-01):** limestone 47,873,858 t; sand & gravel 23,080,849; granite 9,580,337; gypsum 3,933,924; select fill 1,552,342; dimensional stone 1,172,777; clay 1,039,480; shale 697,453; grand total 89,110,302 [E88].
- **Keys (2020 company file):** county → product → company or site, with annual tonnage; some rows name the permit (e.g. "Dolese Bros. – LE-1170 – Coleman", 1,977,720 t) [E89].
- **Bias:** company-level files are not every year (2021–2025 OPEN). "Dimensional stone" and "select fill" need mapping to the product taxonomy.
- **Answers:** **PT** (county × product annually; company in some years); VT.

**OK-2 · Oklahoma DOT Approved Products List: "All Aggregate and Stone" · FACT**
- **Pub/URL:** `https://www.odot.org/materials/htm-smap/11068-ALL.html` [E90].
- **Cov:** about 118 sources (about 86 in OK; others in AR, CO, KS, MO, TX) [E90][E35].
- **Keys:** county code, producer/supplier name, producer code (e.g. `m002303502`), PLSS location, qualification levels 15–20 [E90]. Separate "Aggregates and Stone Test Data" (FACT[U]).
- **Answers:** DQ; XB-domestic. Owner context: the DOJ Martin Marietta/TXI remedy involved an Oklahoma quarry serving Dallas (DR1:314).

### 2.24 Washington

**WA-1 · WSDOT Aggregate Source Approval (ASA) · FACT**
- **Pub/URL:**
  - Program page `https://wsdot.wa.gov/engineering-standards/construction-materials/aggregate-source-approval`.
  - Reports `https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344`.
  - Layer `https://data.wsdot.wa.gov/arcgis/rest/services/Shared/GeotechData/FeatureServer/2` [E57][E58].
- **Cov:** 8,307 points, 368 ActiveStatus A (217 pits, 151 quarries) [E58].
- **Keys and test values:**
  - Layer fields: ASAUniqueId, county_prefix, county_pit_number, owner/lessee, PLSS, ExpirationDate, lat/long, ASAURL, ActiveStatus [E58].
  - Reports carry LA abrasion, degradation factor, specific gravity/absorption, ASR 14-day and 1-year values, and test and expiry dates per use category. Example: riprap expired 2026-08-20 [E57].
- **Fmt:** CSV, SHP, FGDB, GeoJSON [E58].
- **Answers:** **DQ with expiry**; SN.

- **WA-2 · WSDOT Unit Bid Analysis · FACT.** URL `https://wsdot.wa.gov/engineering-standards/design-topics/engineering-applications/unit-bid-analysis`. Low, second and third bidders; Excel export [E59]. **Answers:** BP, DP.
- **WA-3 · WA Geological Survey Aggregate Resources (DDS-31 v3.0, July 2026) · FACT.**
  - URL: `https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Aggregate_Resources/MapServer`.
  - Layers: Surface Mining Sites, Test Sites, Resource Areas (demonstrated/inferred/speculative) [E60]. County-by-county.
  - **Answers:** resource maps, SN.
- **WA-4 · WA DNR Surface Mine Reclamation permits · FACT.**
  - The former REST service returns 404 [E61]. Use the geology portal or a public-disclosure request.
  - **Answers:** PR gap.
- **WA-5 · Statewide parcels "Parcels_2026" (WaTech + counties) · FACT.**
  - URL: `https://services.arcgis.com/jsIt88o09Q0r1j8h/ArcGIS/rest/services/Current_Parcels/FeatureServer/0`, edited about April 2026. Includes the DOR land-use code [E62].
  - **Answers:** PX.
- **XB note:** Washington is a receiving market for BC barge aggregate (FACT[U], §2.37).

### 2.25 Oregon

- **OR-1 · ODOT (Oregon) bid item prices: yearly "BID DATA PROGRAM" ZIPs 2021–2026 (2026 updated 9/16/2026) · FACT.** URL `https://www.oregon.gov/odot/business/pages/average_bid_item_prices.aspx` [E63]. **Answers:** BP.
- **OR-2 · DOGAMI MLRR "Surface Mining Permits and Production Information" · FACT (page) / OPEN (content).**
  - URL: `https://www.oregon.gov/dogami/mlrr/Pages/surfacemining-report.aspx`, last updated 2025-03-25. It states that production is reported for all non-metal permits and exclusion certificates, with about a 13-month lag [E64].
  - The data did not render. **HYPOTHESIS:** it is per-permit tonnage. Test: open it in a browser or request an export. If true, Oregon joins VA/PA/OK as a PT state.
- **OR-3 · ODOT Material Source program (internal database of ODOT-controlled quarries); no public approved commercial source list · FACT[U].**
- **OR-4 · Parcels: ORMAP county tax lots; statewide release restricted · FACT[U].**

### 2.26 Nevada

- **NV-1 · Nevada Division of Minerals "Major Mines of Nevada 2024" excludes aggregate operations · FACT[U].** [E69]
- **NV-2 · Nevada Mine Safety & Training Section "2025 Mine Directory" · FACT[U].**
  - URL: `https://dir.nv.gov/uploadedFiles/dirnvgov/content/News/2025%20Mine%20Directory.pdf`. Lists sand and gravel operations by county with mine ID, workers and products.
  - Whether the mine ID is the MSHA ID is OPEN.
  - **Answers:** SN.
- **NV-3 · NDEP Bureau of Mining Regulation and Reclamation: aggregate and sand pits are excluded from state reclamation permits (NAC 519A) · FACT[U].** [E70] **Answers:** a negative for PR.
- **NV-4 · NDOT: Material Site Map Atlas; bid tabs per contract; no average-price product · FACT[U] (site 403).**

### 2.27 Utah

- **UT-1 · Utah DOGM Minerals Program: mineral mine map · FACT.**
  - URLs: `https://ogm.utah.gov/minerals-program`; map `https://utahdnr.maps.arcgis.com/apps/webappviewer/index.html?id=bff965abd4724c2eb7728536bb7aace4`; files `https://ogm.utah.gov/minerals-files/`.
  - Permit format `M/CCC/NNNN` [E71]. Small mines are ≤20 acres (FACT[U]).
  - **Answers:** SN, PR.
- **UT-2 · Utah Geological Survey annual mining circulars · FACT[U].** *Utah Mining 2021* valued construction aggregate. Circular 138 may carry a 1950–2023 aggregate series (OPEN). **Answers:** VT.
- **UT-3 · UGRC parcels (LIR, voluntary county sharing) · FACT[U].** [E109]
- **UT-4 · No UDOT aggregate source list found · FACT[U].**

### 2.28 Louisiana (import-dependent) · FACT[U]

- **LA-1 · LADOTD Approved Materials List (AML) for aggregates · FACT[U].** Expected to list out-of-state quarries (KY, MO, OK, AR, TN), river and Gulf terminals, and possibly foreign sources (HYPOTHESIS. Test: download the AML aggregate section and count non-LA origins).
- **Why it matters:** Louisiana has little local hard rock, so its supply graph is barge, rail and ship edges into terminals (DR2:128, DR2:146). The DOT list is the best free node list for those terminals.
- **LA-2 · Louisiana state procurement aggregate contracts (OSP LaPAC) · FACT[U].** Statewide aggregate contract documents appeared in search (`wwwcfprd.doa.louisiana.gov/osp/lapac/...`). **HYPOTHESIS:** statewide contracts expose delivered prices by parish. Test: open the contract PDFs.

### 2.29 Maryland · FACT[U]

- **MD-1 · MDE Land and Materials Administration, Mining Program (surface-mine permits) · FACT[U].** The only ArcGIS catalogue hit was a 2010 "Maryland surface mine locations" layer (FACT, catalogue query). It is stale.
- **MD-2 · MDOT SHA aggregate source list / price index · FACT[U].**
- **MD-3 · MDP statewide parcels (public) · FACT[U].** **Answers:** PX.

### 2.30 New Jersey · FACT[U]

- **NJ-1 · NJDOT Qualified Products List database** (`https://www.nj.gov/transportation/eng/materials/qualified/QPLDB.shtm`) and materials procedures (e.g. `map-101.pdf`) · FACT[U] (seen in search). **Answers:** DQ.
- **Context:** DOJ referred a New Jersey hot-mix-asphalt concern from the CRH/Arcosa deal to the state (DR1:226).

---

### 2.31 Canada: federal

**CA-F1 · ECCC National Pollutant Release Inventory (NPRI): pits and quarries · FACT (refutes the production hypothesis)**
- **Pub/URL:**
  - Pits & quarries guide `https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/pits-quarries-guide.html` (page date 2017-05-12) [E01].
  - 2025–2027 Notice (Canada Gazette Part I, Vol. 159, No. 10, supplement, 2025-03-08) `https://gazette.gc.ca/rp-pr/p1/2025/2025-03-08/html/sup1-eng.html` [E02].
  - History `https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/substances-list/history-reporting-requirements.html` [E03].
  - Bulk data `https://open.canada.ca/data/en/dataset/40e01423-7728-429c-ac9d-2954385ccdfb` [E04].
- **Reporting criterion:**
  - "Production of 500 000 tonnes or more at pits or quarries" triggers reporting regardless of employee hours.
  - Production below 500,000 t is excluded from threshold calculations and exempts the facility if pits/quarries are its only activity (Schedule 3, s.1(1)(a)(viii), s.1(2)(c), s.3(1)(a)(iii)) [E02].
  - The rule dates to the **2007 reporting year** [E03].
  - The notice defines "pit" and "quarry" but **not "production"** [E02].
- **What is published:**
  - Bulk CSVs (releases, disposals, transfers, geolocations, comments) for 1993 to reporting year 2025. Modified 2026-11-26; **Open Government Licence – Canada** [E04].
  - **No production-quantity file or column** [E04][E05].
  - Geolocation columns: year of last report, NPRI ID, company, facility, address, province, latitude/longitude, datum, NAICS, census division/subdivision, CMA, economic region, FSA, ecozone, drainage area, Ontario/Quebec PEMA [E05].
  - Releases columns: year, NPRI_ID, NAICS, province, CAS, substance, release category, quantity, units, estimation method (e.g. "E2 – Published Emission Factors") [E05].
- **Coverage (my count from the geolocation file):**
  - Facilities whose NAICS is an aggregates code (212314 granite, 212315 limestone, 212316 marble, 212317 sandstone, 212323 sand & gravel) and whose last report was 2024 or 2025: **124** [E06].
  - By province: ON 67, QC 19, AB 16, BC 13, MB 3, NB 2, NS 2, NL 1, SK 1 [E06].
  - Over all years, about 360 aggregates-NAICS facilities have ever reported (my count, FACT).
- **Keys:** NPRI ID; coordinates; NAICS.
- **Bias:**
  - Only large sites. Some quarries file under asphalt/cement NAICS or are combined with plants.
  - PM is estimated with emission factors "highly variable" by material, moisture and controls [E01].
- **Answers:**
  - SN (large-site geocodes).
  - PT as a **lower bound** (≥500,000 t).
  - HYPOTHESIS: inverted PM10/PM2.5 → throughput (§4.2).
  - VT: the count of ≥500 kt sites by province vs TOARC/NRCan.
- **Conclusion:** NPRI is **not** the best facility-level production source in North America. The best are Virginia DMM (VA-1) and PA DEP (PA-1), at permit level and with history.

**CA-F2 · Statistics Canada Annual Mineral Production Survey and NRCan "Annual Statistics of Mineral Production" · FACT**
- **Pub/URL:**
  - The Daily, 2026-02-25 `https://www150.statcan.gc.ca/n1/daily-quotidien/260225/dq260225f-eng.htm` [E07].
  - NRCan tables `https://sead.nrcan-rncan.gc.ca/prod-prod/ann-ann-eng.aspx`, with CSV `https://sead.nrcan-rncan.gc.ca/PDF/MIS2025TableG01-en.csv` and PDF [E08].
  - StatCan tables 16-10-0022-01 (quantities) and -02 (values). The StatCan table viewer returned 403 to automated fetch [E10].
- **Cov:**
  - Reference year 2024 plus **2025 preliminary**; 2019–2023 revised [E07].
  - Variables: quantity produced, quantity shipped, closing inventories, value of shipments; national, provincial and territorial [E07].
  - Quebec data are collected by ISQ. Newfoundland and Labrador stone/sand/gravel data come from the provincial Department of Industry, Energy and Technology [E07].
- **2025p values [E08]:**
  - Sand & gravel produced: Canada 238,786,221 t (shipped 249,197,076; value $2,575,485k); ON 100,389,915; AB 46,498,343; BC 38,438,143; QC 24,183,356; MB 10,292,560; NS 7,668,186; SK 6,104,760; NB 3,232,127; NL 1,848,595; PE x.
  - Stone produced: Canada 147,031,995 t (value $1,694,550k); ON 69,960,641; QC 38,851,049; BC 10,385,408; NS 9,471,587; NB 6,727,657; MB 5,396,472; AB 4,153,076; NL 1,889,633; SK x.
- **Bias:**
  - "x" suppression (e.g. QC S&G value, PE, SK stone).
  - Preliminary values may be revised more than history [E08].
  - Metric tonnes.
- **Answers:** VT at the provincial level; produced vs shipped gives inventory change; value ÷ quantity gives a provincial unit value (FOB-like; DESIGN caution).

**CA-F3 · Canadian Minerals Yearbook · FACT[U]**
- The last edition is believed to be 2011 [E09].
- DESIGN: do not plan on it. Use CA-F2.

**CA-F4 · NRCan "Principal Mineral Areas, Producing Mines, and Oil and Gas Fields (900A)" · FACT[U]**
- Open-government map layer (seen in search). Generally excludes pits and quarries (HYPOTHESIS. Test: filter the layer for construction aggregates).

**CA-F5 · Trade data for HS 2517 (crushed stone) and HS 2505 (sand) exports to the U.S. by province · FACT[U]**
- StatCan's Canadian International Merchandise Trade Database (CIMT) gives exports by province of origin and U.S. state of destination (FACT[U]; the URL was not verified today).
- **Answers:** XB volumes, cross-checked against U.S. Census imports by district (R6a).

### 2.32 Ontario

**ON-1 · MNR "Aggregate Site Authorized – Active" (ARA licences and permits) · FACT**
- **Pub/URL:**
  - Layer `https://ws.lioservices.lrc.gov.on.ca/arcgis2/rest/services/LIO_OPEN_DATA/LIO_Open05/MapServer/17`.
  - Catalogues `https://data.ontario.ca/dataset/aggregate-site-authorized` and `https://open.canada.ca/data/dataset/69b95513-a28a-4d0c-b70c-483ea17882f3` [E11]; GeoHub downloads (FGDB/SHP).
  - "Pits and Quarries Online" is the viewer (FACT[U]).
- **Cov:**
  - **5,582 active polygons**.
  - Class A licence (>20,000 t): pits 1,827, quarries 430, both 303.
  - Class B (≤20,000 t): pits 1,084, quarries 109, both 73.
  - Aggregate permits (Crown land): pits 1,491, quarries 171, both 93, underwater 1 (my query) [E12].
  - Inactive and partial-surrender layers also exist. MTO-regulated sites are excluded [E13].
- **Keys:** ALPS_ID, CLIENT_NAME (current names, e.g. "Amrize Canada Inc."), OPERATION_TYPE, AUTH_TYPE_DESCR, **MAX_TONNAGE**, UNLIMITED_TONNAGE_IND, LICENCED_AREA, LOCATION_NAME, WATER_STATUS (above/below water table), LOCATION_ACCURACY, EFFECTIVE_DATETIME [E11].
- **Terms:** Open Government Licence – Ontario [E11].
- **Bias:**
  - MAX_TONNAGE is a licence ceiling, and some sites are "unlimited" [E12].
  - Summing MAX_TONNAGE is meaningless; for example, Crown "aggregate permit" pits sum to over 17 billion t (my query).
- **Answers:** SN; **PR with boundaries and annual ceilings**; water-table status (below-water licences constrain depth and expansion).

**ON-2 · TOARC "Aggregate Resources Statistics in Ontario – Production Statistics" (1998–2025) · FACT**
- **Pub/URL:**
  - Index `https://toarc.com/production-statistics/`.
  - 2024 final `https://toarc.com/wp-content/uploads/2026/02/Stats_-2024_-Final.pdf`.
  - 2025 preliminary `https://toarc.com/wp-content/uploads/2026/07/2025-Stats-Prelim.pdf` [E14].
- **Cov (2024):**
  - Total 161.3 Mt: licences 150.3 Mt; Crown-land aggregate permits 6.52 Mt; forestry aggregate pits about 2 Mt; private non-designated about 2 Mt (estimated); 1 wayside permit.
  - 3,555 licences and 2,415 permits [E15].
  - Series 2012–2024 (Mt): 152, 143, 153, 160, 154, 164, 161, 161, 168, 178, 173, 167, 161 [E15].
- **Tables:** production by lower-tier and upper-tier municipality; top-10 municipalities; licensed production by commodity and MNR district; permit production by commodity; CAC geographic areas; rehabilitation; counts [E14][E15].
- **Suppression:** ≥3 clients with ≥2 reporting tonnage per lower tier; otherwise grouped by proximity [E16].
- **Terms:** "For internal use only" printed in the report [E17]. Treat it as cite-only, and ask TOARC before redistributing derived municipal tables (OPEN).
- **Bias:** tonnage is reported by licensees (fees are paid per tonne; FACT[U] for the fee schedule). Disturbed and rehabilitated area is self-reported and not audited [E15].
- **Answers:** **PT at municipal level (27 years)**; VT; ON-1 MAX_TONNAGE vs TOARC gives utilization by municipality (TARGET: reproduce municipal utilization within ±15%).

**ON-3 · Ontario aggregate supply–demand study (2024) · FACT[U]**
- Executive summary `https://www.ontario.ca/files/2024-10/mnr-pd-executive-summary-aggregate-supply-demand-study-fr-2024-10-17-v2.pdf` (French version seen; fetch 403) [E18].
- **Answers:** VT (GGH supply/demand). Replaces the 2016 "State of the Aggregate Resource in Ontario Study" (SAROS) for planning (FACT[U]).

**ON-4 · OGS Aggregate Resources Inventory Papers (ARIP) · FACT[U]**
- County and regional sand, gravel and bedrock resource inventories with GIS (FACT[U]).
- **Answers:** resource maps.

**ON-5 · Ontario Auditor General 2023 "Management of Aggregate Resources" and 2025 follow-up · FACT[U]**
- Seen in search. **Answers:** regulatory context, e.g. compliance-reporting quality.

### 2.33 Quebec

**QC-1 · MRNF SIGÉOM "Granulats" (sand and gravel sites and deposits) · FACT**
- **Pub/URL:**
  - Données Québec `sable-et-gravier`, licence **CC BY 4.0**, modified 2026-11-26.
  - Resources: SHP/FGDB/GPKG ZIPs; CSV `https://gq.mines.gouv.qc.ca/documents/SIGEOM/TOUTQC/FRA/CSV/SIGEOM_QC_Granulats_CSV/Site%20granulat%20point.csv`; WMS; interactive map [E19].
  - Notice: resources unavailable until 2026-11-30 08:30 [E19].
- **Answers:** SN and resource maps. Whether points are active pits or geological occurrences is OPEN.

**QC-2 · MRNF "Activités minières" (mines and projects) · FACT**
- CSV, SHP and JSON, CC BY 4.0 [E19]. Mostly metal and industrial mines.
- **Answers:** minor SN.

**QC-3 · GESTIM (mining-title registry, including surface-mineral-substance leases BEX/BNE) · FACT (status) / FACT[U] (content)**
- `https://gestim.mines.gouv.qc.ca/` was in maintenance until 2026-11-30 [E22].
- **Answers:** PR on Crown land (sand/gravel leases). Export options are OPEN.

**QC-4 · Municipal duties on quarry and sand-pit operators (Loi sur les compétences municipales, art. 78.1 ff.) · FACT**
- **2026 rates:** $0.71 per metric tonne; $1.35/m³; $1.92/m³ for dimension stone (Gazette officielle 2025-06-07; ministry news 2026-02-17) [E20].
- **2027 rate:** $0.73/t (Gazette 2026-06-13) [E21].
- Operators declare quantities to the municipality or MRC (FACT[U]).
- **HYPOTHESIS:** municipal or MRC "fonds carrières-sablières" revenues ÷ rate = tonnes by municipality. Test: sample MRC financial statements (MAMH financial-report data).
- **Answers:** PT proxy; BP (a fee wedge in delivered cost).

**QC-5 · ISQ provincial aggregates statistics (collector for StatCan) · FACT (collector role [E07]) / FACT[U] (tables).**

### 2.34 British Columbia

**BC-1 · Notice of Work: Permitted Mine Areas, Regional Mine (public) · FACT**
- **Pub/URL:**
  - BC Data Catalogue `notice-of-work-now-permitted-mine-areas-regional-mine-public`, **OGL-BC**, modified 2026-11-28 [E24].
  - WFS `https://openmaps.gov.bc.ca/geo/pub/wfs` layer `WHSE_MINERAL_TENURE.HSP_NOTICE_OF_WORK_PA_POLY_SV`.
  - Companion NoW point dataset [E24].
- **Cov:**
  - 2,262 polygons (my WFS hit count) [E25].
  - Regional permits cover sand & gravel and quarry production, placer and exploration. The dataset is "not complete for all mine sites" [E24].
- **Keys:** PERMIT_NO, MINE_NUMBER, MINE_NAME, MINE_COMMODITY_DESC, MINE_OP_STATUS_DESC, **PROPOSED_ANNUAL_MAX_TONNAGE**, **ADJUSTED_ANNUAL_MAX_TONNAGE**, SAG_QUARRY_OPERATION_HA, NOW_TOTAL_DISTURBED_AREA_HA, PROPOSED_START/END_DATE, permittee, mine lat/long, LAST_INSPECTION_DATE [E25].
- **Answers:** SN, **PR with tonnage ceilings and footprints**; DP (NoW application dates and public comment periods).

**BC-2 · BC Annual Construction Aggregate Production 1930–2019 · FACT**
- CSV/XLS, OGL-BC, modified 2023-08-29. Sand & gravel and crushed stone quantity and value; sources EMLI and NRCan [E23].
- **Answers:** VT (a long provincial series; stale after 2019 → use CA-F2).

**BC-3 · BCGS Aggregate Resource Potential Maps · FACT**
- Rankings Historic/Primary/Secondary/Tertiary; SHP downloads; catalogue licence "Access Only" [E26].
- **Answers:** resource maps. Licence check needed before redistribution.

**BC-4 · MINFILE · FACT[U]**
- Mineral occurrence database. Industrial-mineral and aggregate occurrences are partial.
- **Answers:** minor SN.

### 2.35 Alberta

- **AB-1 · Sand and Gravel Task Force final report (December 2025) · FACT.**
  - Formed May 2025 by the Minister of Environment and Protected Areas to rebalance pit approvals on private land.
  - PDF `https://open.alberta.ca/dataset/46b6eb21-1544-4a7c-a700-30045506dc17/resource/30aee12a-87c4-4eeb-98c6-0a64d225a473/download/epa-sand-and-gravel-task-force-final-report-2025-12.pdf`, OGL-Alberta [E27].
  - **Answers:** PR (approval-process regime change; Code of Practice for Pits registrations).
- **AB-2 · Community Aggregate Payment Levy Regulation (AR 263/2005) · FACT (existence).** Municipal per-tonne levy (rate FACT[U]) [E28]. **Answers:** BP wedge; PT proxy where municipalities publish levy revenue (HYPOTHESIS).
- **AB-3 · AGS sand and gravel resource maps; Public Lands surface material leases (SML) on GeoDiscover Alberta · FACT[U].** **Answers:** resource maps, PR (Crown).

### 2.36 Prairie and Atlantic provinces · mostly FACT[U]

- **SK:** provincial aggregate data are thin. StatCan suppresses SK stone [E08]. One aggregates-NAICS NPRI facility [E06].
- **MB:** quarry-mineral leases/permits on Crown land; provincial minerals statistics (FACT[U]).
- **NS:** pit and quarry approvals under the Environment Act Activities Designation (FACT[U]). The large coastal export quarry is **Martin Marietta Auld's Cove** (FACT[U], DR2:128). StatCan 2025p: NS stone 9.47 Mt, S&G 7.67 Mt [E08].
- **NB:** Crown quarry permits (FACT[U]). 2025p stone 6.73 Mt [E08].
- **NL:** Quarry Materials Act permits and leases (GeoAtlas; FACT[U]). The province collects stone/sand/gravel statistics for StatCan [E07].
- **PE:** values suppressed [E08].

### 2.37 Cross-border flows (boundary sources)

| Flow | What is verified | Data hook | Label |
|---|---|---|---|
| BC coast → California/Washington/Hawaii by ship or barge | Orca Quarry (Port McNeill) facility page on vulcanmaterials.com. Polaris shipped about 22 Mt in 10 years, mostly to California ready-mix via the Richmond terminal (snippets). A Long Beach terminal was also reported. | Caltrans APP lists a Canadian source [E32]; U.S. imports by district (R6a) | FACT[U] [E30] |
| BC (Vancouver) aggregates → regional/export | Martin Marietta acquired Vancouver BC aggregates via the QUIKRETE exchange, closed 2026-02-23 (DR1:23) | BC-1 permits; NPRI BC facilities [E06] | FACT[U] [E36] |
| Texada/Sechelt (Heidelberg) → Puget Sound/California | Not verified this pass | BC-1, NPRI | OPEN |
| Nova Scotia → U.S. East/Gulf Coast | Auld's Cove (Martin Marietta) ships by sea (DR2:128) | NPRI NS facilities [E06]; FDOT/other DOT lists (HYPOTHESIS) | FACT[U] |
| Great Lakes self-unloaders (MI/OH quarries; Ontario) | LCA October 2026: U.S. Great Lakes limestone shipments 2.95 Mt (−7.8% y/y), YTD 18.8 Mt (−17.7%) | `https://lcaships.com/programs/cargo/reports/` (monthly 2011–2026) | FACT [E31] |
| Ontario/Quebec → NY/MI by truck | Implied by NPRI geocodes near the border; no flow data | CIMT (CA-F5) | OPEN |
| Interstate qualified supply | TxDOT (MX/AR/NM/OK) [E38]; INDOT (KY/OH/IL/MI) [E33]; SCDOT (NC/GA/VA) [E34]; ODOT-OK (AR/CO/KS/MO/TX) [E35]; Caltrans (Canada, Mexico) [E32] | DOT lists = qualified edges | FACT |

### 2.38 Key non-Canadian import origins (boundary data notes only)

- **Mexico: Vulcan Calica (Quintana Roo) · FACT (procedure) / OPEN (outcome).**
  - ICSID Case No. ARB/19/1, *Legacy Vulcan, LLC v. United Mexican States*.
  - Request registered 2019-01-03; merits hearing 2021-07-26 to 2021-07-30; site visit 2023-07-18 to 2023-07-20.
  - **Award rendered 2026-07-27** with a dissent by arbitrator Guido S. Tawil.
  - **Application for partial annulment by Legacy Vulcan registered 2026-11-23** [E29].
  - The award amount and outcome are OPEN. A partial-annulment application by the claimant suggests some claims failed (HYPOTHESIS. Test: read the award once published, or Vulcan's next 10-K).
  - DESIGN: model the Calica→U.S. Gulf edge as **closed** in the base scenario, with an optional scenario lever.
- **Bahamas: Martin Marietta Freeport (Grand Bahama) · FACT[U]** (DR2:128). Ship-fed to Florida and Gulf terminals. FDOT lists out-of-country mines (FL-1; HYPOTHESIS that Bahamas mine numbers appear).
- **Norway and other long-haul seaborne granite · OPEN.** No verified U.S. destination this pass. Treat as negligible unless the U.S. import-by-district data (R6a) show HS 2517 from Norway.

---

## 3. Coverage matrix

**How to read the cells:**
- **Y:** free, public, downloadable or extractable, verified on 2026-11-28.
- **partial:** exists but is incomplete, stale, not downloadable, or a proxy.
- **N:** none found or none exists.
- **(U):** based on FACT[U]; re-verify before relying on it.
- The code after the value is the catalogue entry.

| Jurisdiction | Site list + coords | Permit boundaries | Production tonnage | DOT source approvals | Quality test data | Bid unit prices | Resource maps | Parcels |
|---|---|---|---|---|---|---|---|---|
| TX | Y TX-4 (APO lat/long) | N (points only) | N | Y TX-1/2 | Y TX-1/2 (LA, MgSo, MD, AI, SAC) | Y TX-3 (Tableau 24 mo + archive) | partial (U) (BEG; not checked) | partial TX-7 (not all counties) |
| CA | Y CA-3 (DMR All Mines, CC BY) | partial CA-3 (acres; no polygons) | N mine-level (PRC 2207g); partial regional CA-6 | Y CA-1 (APP) | partial CA-1 (DIME IDs) | Y CA-2 (UI only) | Y CA-6/7 (MLC, P-C regions, MS 52) | N CA-10 |
| FL | partial FL-2 (web map) | partial (U) FL-2 | partial FL-3 (Lake Belt fee proxy; OPEN) | Y(U) FL-1 (MAC 403) | partial(U) FL-1 | partial(U) | N/(U) | Y(U) FL-4 |
| GA | N (no GIS found) | N | N | Y(U) GA-1 | partial (GDOT results quoted on SC-1) | partial(U) | N/(U) | N |
| NC | Y NC-1 | N | N (acres affected only) | Y NC-2 (facility GIS) | partial(U) (Aggregate Physical Properties List) | partial(U) NC-4 | partial(U) | Y(U) NC-3 |
| PA | Y PA-2 (eFACTS points) | partial PA-2 (historic surface polygons) | **Y PA-1 (permit-level, 2012–2025)** | Y(U) PA-3 (Bulletin 14) | partial(U) (SRL) | partial(U) PA-4 | partial(U) | N |
| OH | partial OH-1 (operator directories) | N/(U) | partial OH-1 (county × use) | Y OH-2 (CMS portal) | N/(U) | partial(U) | partial(U) | N |
| IL | partial(U) IL-2/3 | N/(U) | N | Y(U) IL-1 | partial(U) (freeze-thaw) | partial(U) | partial(U) IL-3 | N |
| IN | partial(U) IN-2 | N/(U) | N | Y IN-1 (CAPP) | N (not in CAPP) | partial(U) | partial(U) | Y(U) IN-3 |
| MO | Y MO-1 | **Y MO-1 (1,473 polygons)** | N | Y(U) MO-2 | N/(U) | partial(U) | partial(U) | N |
| TN | N (no GIS found) | N | partial(U) TN-3 (county tax proxy) | Y(U) TN-1 | partial (ALDOT result on SC-1) | partial(U) | partial(U) | N/(U) |
| VA | Y VA-2 (2023) | N | **Y VA-1 (permit-level, 1986–2025)** | Y(U) VA-3 | N/(U) | partial(U) | partial(U) | Y(U) VA-4 |
| KY | Y KY-1 (directions + county; no coords) | N | partial(U) KY-3 (severance proxy) | Y KY-1 + List of Approved Materials (U) | partial(U) (polish class) | partial(U) | partial(U) | N |
| AZ | partial AZ-3/4 (2017 ASMI; AZGS) | N | N | N (AZ-1 is environmental clearance only) | N | partial(U) AZ-2 | Y(U) AZ-4 | N |
| CO | partial CO-3 (historical) | N (DRMS 403) | N (refers to counties) | N CO-5 | N | Y CO-1 | partial CO-3 | partial CO-4 (opt-in) |
| MN | partial MN-1 (pit surveys) | N | partial(U) MN-3 (county tax proxy) | Y(U) MN-2 | partial(U) | partial(U) | **Y MN-1 (ARMP)** | partial(U) MN-4 |
| WI | partial(U) WI-3 | N | N | Y(U) WI-2 | partial(U) | partial(U) | partial(U) | **Y WI-1 (V12)** |
| MI | partial(U) | N | N | Y(U) MI-1 | partial(U) | partial(U) | partial(U) | N |
| NY | Y NY-1 (5,050 mines) | N | N | Y(U) NY-2 | partial(U) | partial(U) | partial(U) | partial(U) NY-3 |
| SC | N (no GIS found) | N | N | Y SC-1 | **Y SC-1 (LA, abs, SG, soundness, SE)** | partial(U) | N/(U) | N |
| AL | N | N | partial(U) AL-2 | Y(U) AL-1 | partial(U) | partial(U) | partial(U) | N |
| IA | partial IA-1 (PLSS) | N | N | Y IA-1 (T203) | **Y IA-1 (durability, friction class)** | partial(U) IA-3 | partial(U) | N |
| OK | partial OK-1 (permit mapping portal) | partial(U) | **Y OK-1 (county × product; company 2018–20)** | Y OK-2 | partial(U) (test-data link) | partial(U) | partial(U) | N |
| WA | Y WA-1/3 | N (WA-4 404) | N | Y WA-1 | **Y WA-1 (LA, degradation, ASR)** | Y WA-2 (Excel) | Y WA-3 (DDS-31) | Y WA-5 |
| OR | partial | N | partial OR-2 (HYPOTHESIS: per permit) | N OR-3 | N | Y OR-1 (ZIPs) | partial(U) | N OR-4 |
| NV | partial(U) NV-2 | N (NV-3 exemption) | N (NV-1 excludes aggregates) | N | N | partial(U) NV-4 | partial(U) | N |
| UT | Y UT-1 (map) | partial(U) | partial(U) UT-2 (statewide) | N UT-4 | N | partial(U) | partial(U) | partial(U) UT-3 |
| LA | N | N | N | Y(U) LA-1 (AML) | partial(U) | partial(U) LA-2 | N | N |
| MD | partial (2010 layer) | N | N | Y(U) MD-2 | partial(U) | partial(U) | partial(U) | Y(U) MD-3 |
| NJ | N/(U) | N | N | Y(U) NJ-1 | partial(U) | partial(U) | partial(U) | N/(U) |
| **ON** | **Y ON-1** | **Y ON-1 (polygons + max t)** | **Y ON-2 (municipal, 1998–2025)** | N (MTO list not checked) | N | N (MTO not checked) | Y(U) ON-4 (ARIP) | N (Teranet; U) |
| **QC** | Y QC-1 (SIGÉOM CSV, CC BY) | partial(U) QC-3 (GESTIM leases) | partial QC-4 (duty proxy) + provincial CA-F2 | N | N | N | Y QC-1 | N/(U) |
| **BC** | Y BC-1 (NoW) | **Y BC-1 (PMA polygons + max t)** | partial BC-2 (provincial to 2019) + CA-F2 | N | N | N | Y BC-3 (Access Only) | N/(U) |
| **AB** | partial(U) AB-3 | partial(U) AB-3 (SML) | partial CA-F2 (provincial); AB-2 levy proxy (U) | N | N | N | Y(U) AB-3 (AGS) | N/(U) |
| Canada (federal) | partial CA-F1 (NPRI, ≥500 kt sites) | N | partial CA-F2 (provincial) + NPRI lower bound | n/a | n/a | n/a | n/a | n/a |

**Reading the matrix (DESIGN):**
- The only jurisdictions with free **production at sub-state grain** are VA, PA and OK (U.S.) and ON (Canada). OR (OR-2) and OH (county) are candidates.
- The only jurisdictions with free **permit polygons** are MO, ON and BC, plus PA historic.
- The only ones with **numeric DOT test data** are TX, WA, SC and IA, plus CA via DIME.
- These are the anchor jurisdictions for calibrating and validating the national twin. Everywhere else the twin must infer from MSHA and USGS (R6a) and treat outputs as unvalidated.

---

## 4. Traps and OPEN questions

### 4.1 Traps (with mitigations, DESIGN)

1. **Installed bid price ≠ quarry FOB price** (DR1:261).
   - The trap: TxDOT, Caltrans, WSDOT, ODOT-OR and CDOT unit prices embed haul, placement, equipment, mobilization, risk and margin.
   - Averages also mix quantities. Caltrans escalates with a general construction index [E48]. TxDOT averages are 24-month rolling [E40].
   - *Mitigation:* use bid data for (a) item **quantities** (demand) and (b) **upper envelopes** of delivered-installed price. Decompose using haul distance and a placement-cost model before any comparison with FOB. Never fit quarry price to bid price.
2. **Unbalanced bids and one-off items** distort item averages.
   - *Mitigation:* use the median of the low three bidders (WSDOT UBA provides all three [E59]). Drop items with quantity below the 10th percentile.
3. **Capacity ceilings masquerade as production.**
   - The ceilings: Ontario MAX_TONNAGE (with "unlimited" licences) [E12]; BC PROPOSED/ADJUSTED_ANNUAL_MAX_TONNAGE [E25]; TCEQ standard-permit crusher limits [E44].
   - *Mitigation:* store them as `capacity_ceiling`, never as `production`. Utilization ON = TOARC ÷ MAX (municipal aggregate only).
4. **Repeated production across permits** (PA DEP) [E75].
   - *Mitigation:* dedupe on (company, site, tons, hours). Aggregate to the site before any join.
5. **Series breaks:**
   - PA added small noncoal mines in 2025 (+295 reporting mines) [E73].
   - Ontario's designated area expanded over time [E15].
   - StatCan revised 2019–2023 [E07].
   - *Mitigation:* carry `series_break` flags. Validate growth rates only within consistent panels.
6. **Confidentiality and suppression** differ by source:
   - CA PRC 2207(g) [E51]
   - TOARC ≥3 clients [E16]
   - StatCan/NRCan "x" [E08]
   - Ohio values are operator estimates [E96]
   - *Mitigation:* model suppressed cells as interval-censored (sum of the known residual), not as zero.
7. **Exemptions remove supply classes:**
   - TCEQ: public-works-only and captive pits [E43].
   - Nevada: no reclamation permits for aggregate pits [E70].
   - NPRI: <500 kt [E01].
   - *Mitigation:* add synthetic "unregistered public-works pits" by county, drawing on MSHA (R6a) and DOT borrow-source data.
8. **Qualification is source × product × date, and lists differ in meaning:**
   - "Rated" (TxDOT) vs "certified" (INDOT, ODOT-OH) vs "qualified" (SCDOT) vs "prequalified" (Caltrans) vs "cleared" (ADOT, environmental only [E67]) vs "source book" (KYTC, explicitly not approved [E93]).
   - Expiries: WSDOT per use category [E57]; Caltrans ≤1 year [E47]; Iowa lists only sources tested within 10 years [E92].
   - *Mitigation:* `approval(site_id, agency, product_class, status, test_values, valid_from, valid_to, list_semantics)`.
9. **Borrowed test results:** SCDOT QPL 2 shows values marked "*NCDOT/GDOT/ALDOT result" [E87].
   - *Mitigation:* keep a `test_origin_agency` field to avoid double counting the same test.
10. **Corporate renames and M&A churn:**
    - Examples: "Amrize" (the Holcim North America spin-off, FACT[U]) appears in ON-1 [E11], INDOT [E91] and KYTC [E93]; CRH/Arcosa and Martin Marietta/QUIKRETE 2026 (DR1:23).
    - *Mitigation:* resolve operators to `ultimate_parent_id` with effective dates (DR1:290).
11. **Units:**
    - Canada uses metric tonnes [E08].
    - US state "tons" are presumed short tons (OPEN for PA, VA, OK).
    - Quebec duties are per tonne and per m³ [E20].
    - *Mitigation:* store `unit` explicitly and convert at ingest (1 t = 1.10231 short tons).
12. **Coordinates:**
    - DMR disclaims operator-reported locations (CA-3).
    - WSDOT uses legal descriptions; Iowa and Oklahoma use PLSS [E92][E90]; KYTC gives driving directions [E93].
    - NC records repeat per inspection [E85].
    - *Mitigation:* carry `location_accuracy` (Ontario even has a field for it [E11]). Snap to a parcel or imagery only with human QA. Remember that a quarry centroid is not the truck gate (DR1:261).
13. **Licence and terms:**
    - Map Sheet 52 all-rights-reserved [E53]; TOARC "internal use" [E17]; BC aggregate potential "Access Only" [E26]; StratMap has no explicit licence [E46].
    - DOT PDFs, PA DEP, VA DMM and OK DOM are public records without stated licences (OPEN).
    - *Mitigation:* publish only derived aggregates from these, and cite the source. Raw redistribution only under explicit OGL or CC BY (Ontario, BC NoW, Quebec SIGÉOM, NPRI, CA DMR).
14. **Volatile and blocked endpoints** [E61][E99][E105][E19][E22][E50].
    - *Mitigation:* a nightly fetcher with retries, raw-file archive, content hashes and a `last_seen_ok` monitor. Prefer ArcGIS REST and Socrata APIs over PDFs where both exist.
15. **Hours-based production inference is circular.** USGS uses MSHA hours to impute nonrespondents (DR1:257).
    - *Mitigation:* validate the MSHA-hours→tons model only against **VA DMM, PA DEP and OK DOM tonnage**. These are state-reported tonnage, independent of USGS imputation; whether they share operator-reporting bias is a separate question (OPEN).

### 4.2 HYPOTHESES worth testing early

- **H1 · State permit tonnage calibrates MSHA hours.**
  - Claim: tons per hour by commodity and size class from VA DMM (1986–2025) and PA DEP (2012–2025) predicts MSHA-hours-based site production elsewhere, within a stated error.
  - Test: fit on VA, then predict PA and OK county totals out of sample. **TARGET:** county-level MAPE ≤25% (DESIGN).
- **H2 · NPRI PM10 inversion.**
  - Claim: for NPRI aggregate facilities whose estimation method is "E2 – Published Emission Factors", reported PM10 ÷ the guide's aggregate emission factor ≈ throughput.
  - Test: compare implied throughput per Ontario municipality with TOARC municipal production [E14][E05].
- **H3 · Fee and tax receipts are tonnage proxies.**
  - Claim: Lake Belt (5¢/t) [E100], Quebec duties ($0.71/t) [E20], TN county extraction tax, MN aggregate tax, OH and KY severance, and the AB levy each recover tonnage within ±10% of an independent estimate.
  - Test: locate receipts and compare with USGS state or StatCan provincial totals.
- **H4 · DOT out-of-state listings predict cross-border flows.**
  - Claim: interstate and foreign qualified sources (TxDOT MX/AR/NM/OK; INDOT KY/OH/IL/MI; SCDOT NC/GA/VA; Caltrans Canada/Mexico) coincide with Census import/interstate flows (R6a) and rail and barge yards.
  - Test: overlay DOT out-of-state sources with STB waybill and Census data where public.
- **H5 · Oregon DOGAMI publishes per-permit production** (OR-2). Test: open the page in a browser.
- **H6 · FDOT MAC lists out-of-country mines** (Bahamas, Mexico, Nova Scotia). Test: retrieve `mac.fdot.gov/smoreports` manually.

### 4.3 OPEN items (re-verify next pass; most blocked by the search budget)

1. **URLs and current editions of DOT lists:** GDOT QPL 1/2; VDOT approved sources; TDOT QPL; ALDOT lists; LADOTD AML; MDOT-MI; MnDOT ASIS; IDOT AGCS; MoDOT; NYSDOT approved list; WisDOT `225-aggrpt.pdf` (>10 MB); PennDOT Bulletin 14 file; KYTC List of Approved Materials; FDOT MAC export (403).
2. **State permit GIS for GA, SC, TN, KY, IL, MI, MD, NJ, AL and FL** (FDEP web-map layer schema).
3. Whether **Oregon DOGAMI production** is per permit.
4. **Units and definitions** in PA, VA and OK: mined vs sold; short tons.
5. **Fee and tax receipt publications:** Lake Belt; Quebec MRC funds; TN, MN, OH, KY and AL; the Alberta CAPL rate and revenues.
6. **Calica award content** (amount, which claims failed) and the annulment timetable [E29].
7. **TOARC redistribution permission** [E17]; whether Ontario's MAX_TONNAGE is annual (it is believed to be the ARA licence's maximum annual tonnage: FACT[U]).
8. **MSHA IDs in the Nevada Mine Directory**; any state source that carries MSHA IDs (none found).
9. **CIMT province × U.S.-state export tables** for HS 2517/2505.
10. **Vulcan Comal quarry** status 2025–2026.
11. **MRZ polygon availability** (CGS) beyond report footprints.
12. **NPRI:** the exact count of aggregate facilities that file under non-aggregate NAICS (asphalt/cement), which bias any lower-bound count.

---
## 5. Evidence rows

All access dates are **2026-11-28**. "(my count)" means a count computed today from the cited file or service.

| tmp-id | statement | anchor (URL + access date) | label |
|---|---|---|---|
| E01 | NPRI: pits and quarries with annual production ≥500,000 t must report regardless of employee hours; emission factors "highly variable"; page date 2017-05-12 | https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/pits-quarries-guide.html (2026-11-28) | FACT |
| E02 | NPRI notice 2025–2027, Schedule 3: "production of 500 000 tonnes or more at pits or quarries"; <500 kt exempt; "production" undefined; no production-quantity item found in facility info (partial read) | https://gazette.gc.ca/rp-pr/p1/2025/2025-03-08/html/sup1-eng.html (2026-11-28) | FACT |
| E03 | NPRI: the 500,000 t pits/quarries criterion dates to the 2007 reporting year | https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/substances-list/history-reporting-requirements.html (2026-11-28) | FACT |
| E04 | NPRI bulk data: releases/disposals/transfers/geolocations/comments CSVs, 1993–2025; modified 2026-11-26; OGL-Canada; no production file | https://open.canada.ca/data/en/dataset/40e01423-7728-429c-ac9d-2954385ccdfb (2026-11-28) | FACT |
| E05 | NPRI geolocation CSV header: NPRI ID, company, facility, province, lat/long, NAICS, CD/CSD/CMA, ER, FSA, ecozone, drainage, PEMA; releases CSV has quantity, units, estimation method; no production column | https://data-donnees.az.ec.gc.ca/api/file?path=%2Fsubstances%2Fplansreports%2Freporting-facilities-pollutant-release-and-transfer-data%2Fbulk-data-files-for-all-years-releases-disposals-transfers-and-facility-locations%2FNPRI-INRP_GeolocationsGeolocalisation_1993-present.csv (2026-11-28) | FACT |
| E06 | NPRI: 124 aggregates-NAICS facilities (212314/5/6/7, 212323) last reported 2024–2025: ON 67, QC 19, AB 16, BC 13, MB 3, NB 2, NS 2, NL 1, SK 1; about 360 ever (my count) | same file as E05 (2026-11-28) | FACT |
| E07 | StatCan Annual Mineral Production Survey 2024 + 2025 preliminary released 2026-02-25; tables 16-10-0022-01/02; QC collected by ISQ; NL stone/sand/gravel by provincial department | https://www150.statcan.gc.ca/n1/daily-quotidien/260225/dq260225f-eng.htm (2026-11-28) | FACT |
| E08 | NRCan 2025p: Canada S&G produced 238,786,221 t (value $2,575,485k), stone 147,031,995 t; ON S&G 100,389,915 t, stone 69,960,641 t; "x" suppression; preliminary subject to revision | https://sead.nrcan-rncan.gc.ca/prod-prod/ann-ann-eng.aspx (2026-11-28) | FACT |
| E09 | Canadian Minerals Yearbook: last known edition covers 2011 | https://onlinebooks.library.upenn.edu/webbin/serial?id=cmyear (search snippet, 2026-11-28) | FACT[U] |
| E10 | StatCan table viewer for 16-10-0022-01 returned HTTP 403 to automated fetch | https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610002201 (2026-11-28) | FACT |
| E11 | Ontario Aggregate Site Authorized Active: polygon fields ALPS_ID, CLIENT_NAME, OPERATION_TYPE, AUTH_TYPE_DESCR, MAX_TONNAGE, UNLIMITED_TONNAGE_IND, LICENCED_AREA, WATER_STATUS, LOCATION_ACCURACY; OGL-Ontario | https://ws.lioservices.lrc.gov.on.ca/arcgis2/rest/services/LIO_OPEN_DATA/LIO_Open05/MapServer/17 (2026-11-28) | FACT |
| E12 | Ontario active authorized sites = 5,582; Class A pits 1,827 / quarries 430 / both 303; Class B 1,266; Crown aggregate permits 1,756; some licences "unlimited" (my query) | same service, /query (2026-11-28) | FACT |
| E13 | Ontario dataset excludes MTO-regulated aggregate sites; active/inactive/partial-surrender split | https://open.canada.ca/data/dataset/69b95513-a28a-4d0c-b70c-483ea17882f3 (search snippet, 2026-11-28) | FACT[U] |
| E14 | TOARC production statistics published for 1998–2025 (2025 preliminary; 2024 final) | https://toarc.com/production-statistics/ (2026-11-28) | FACT |
| E15 | TOARC 2024: Ontario 161.3 Mt (licences 150.3 Mt; Crown permits 6.52 Mt); 3,555 licences, 2,415 permits; series 2012–2024 | https://toarc.com/wp-content/uploads/2026/02/Stats_-2024_-Final.pdf (2026-11-28) | FACT |
| E16 | TOARC lower-tier grouping rule: ≥3 clients with ≥2 reporting tonnage; else grouped by proximity | same PDF as E15 (2026-11-28) | FACT |
| E17 | TOARC 2024 statistics report is marked "For internal use only" | same PDF as E15 (2026-11-28) | FACT |
| E18 | Ontario aggregate supply–demand study executive summary (2024-10-17); fetch returned 403 | https://www.ontario.ca/files/2024-10/mnr-pd-executive-summary-aggregate-supply-demand-study-fr-2024-10-17-v2.pdf (2026-11-28) | FACT[U] |
| E19 | Quebec SIGÉOM "Granulats" (CC BY 4.0) with sand/gravel site CSV, SHP/FGDB/GPKG, WMS; resources offline until 2026-11-30 08:30; "Activités minières" likewise | https://www.donneesquebec.ca/recherche/api/3/action/package_show?id=sable-et-gravier (2026-11-28) | FACT |
| E20 | Quebec 2026 quarry/sand-pit municipal duty: $0.71/t, $1.35/m³, $1.92/m³ dimension stone; Gazette 2025-06-07; news 2026-02-17 | https://www.quebec.ca/nouvelles/actualites/details/montants-applicables-au-calcul-des-droits-municipaux-relatifs-a-lexploitation-dune-carriere-ou-dune-sabliere-pour-lannee-2026-68583 (2026-11-28) | FACT |
| E21 | Quebec 2027 duty $0.73/t (Gazette 2026-06-13) | https://www.quebec.ca/nouvelles/actualites/details/montants-applicables-au-calcul-des-droits-municipaux-relatifs-a-lexploitation-dune-carriere-ou-dune-sabliere-pour-lannee-2027-72130 (search snippet, 2026-11-28) | FACT[U] |
| E22 | GESTIM unavailable until 2026-11-30 08:30 (maintenance notice) | https://gestim.mines.gouv.qc.ca/ (2026-11-28) | FACT |
| E23 | BC Annual Construction Aggregate Production 1930–2019 (S&G, crushed stone; quantity and value), CSV/XLS, OGL-BC, modified 2023-08-29 | https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=bc-annual-construction-aggregate-production-from-1930-onwards (2026-11-28) | FACT |
| E24 | BC NoW Permitted Mine Areas (Regional Mine, public): sand & gravel and quarry permits; incomplete; OGL-BC; modified 2026-11-28 | https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=notice-of-work-now-permitted-mine-areas-regional-mine-public (2026-11-28) | FACT |
| E25 | BC PMA WFS: 2,262 polygons; fields PERMIT_NO, MINE_NUMBER, MINE_COMMODITY_DESC, PROPOSED/ADJUSTED_ANNUAL_MAX_TONNAGE, SAG_QUARRY_OPERATION_HA, lat/long (my query) | https://openmaps.gov.bc.ca/geo/pub/wfs?service=WFS&version=2.0.0&request=DescribeFeatureType&typeName=WHSE_MINERAL_TENURE.HSP_NOTICE_OF_WORK_PA_POLY_SV (2026-11-28) | FACT |
| E26 | BC Aggregate Resource Potential Maps: Historic/Primary/Secondary/Tertiary ranks; licence "Access Only" | https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=aggregate-resource-potential-maps (2026-11-28) | FACT |
| E27 | Alberta Sand and Gravel Task Force (formed May 2025) final report, December 2025, OGL-Alberta | https://open.alberta.ca/api/3/action/package_show?id=sand-and-gravel-task-force-final-report (2026-11-28) | FACT |
| E28 | Alberta Community Aggregate Payment Levy Regulation (AR 263/2005) listed on open.alberta.ca (modified 2026-10-07) | https://open.alberta.ca/api/3/action/package_search?q=sand%20gravel%20aggregate (2026-11-28) | FACT |
| E29 | ICSID ARB/19/1 Legacy Vulcan v. Mexico: award rendered 2026-07-27 (dissent by Tawil); Legacy Vulcan's partial-annulment application registered 2026-11-23 | https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB/19/1 (2026-11-28) | FACT |
| E30 | Orca Quarry (Port McNeill, BC) on Vulcan facility map; Polaris shipped about 22 Mt over 10 years mainly to California via Richmond terminal | https://vulcanmaterials.com/construction-materials/facilities/orca-quarry (search snippet, 2026-11-28) | FACT[U] |
| E31 | LCA: October 2026 U.S. Great Lakes limestone shipments 2.95 Mt (−7.8% y/y; −17.3% vs 5-yr avg); YTD 18.8 Mt (−17.7%) | https://lcaships.com/cargo-reports-october-2026-limestone-from-ports-text-tabular-copy-2/ (2026-11-28) | FACT |
| E32 | Caltrans APP list includes non-SMARA sources in Canada and Mexico | https://mets.dot.ca.gov/aml/AggregatePrequalificationProgram.php?print=yes (2026-11-28, West sub-agent) | FACT |
| E33 | INDOT CAPP out-of-state certified producers: KY 7, OH 6, IL 4, MI 3 (my count) | https://www.in.gov/indot/doing-business-with-indot/files/apl03.pdf (2026-11-28) | FACT |
| E34 | SCDOT QPL 2 source rows located in NC 37, GA 7, VA 2, SC 42 (rows where state shown; my count) | https://info2.scdot.org/Materials/QualProd/2%20QPL.pdf (2026-11-28) | FACT |
| E35 | Oklahoma DOT APL aggregate sources include AR, CO, KS, MO, TX producers | https://www.odot.org/materials/htm-smap/11068-ALL.html (2026-11-28) | FACT |
| E36 | Martin Marietta acquired Vancouver, BC aggregates operations in the QUIKRETE asset exchange (closed 2026-02-23) | DR1:23 (owner research; not re-fetched 2026-11-28) | FACT[U] |
| E37 | TxDOT BRSQC dated 2026-06-30; columns Source/Facility/Producer Code/Material Code/HMA SAC/ST SAC/RSLA/RSSHM/RSSST/RSMD/RSAI | https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf (2026-11-28) | FACT |
| E38 | TxDOT CRSQC dated 2026-06-30; RSLA/RSSM/RSMD/CA-RSAI/CoTE/FA-RSAI; producer code DDCCCSS; out-of-state codes 401 Mexico, 501 AR, 503 NM, 504 OK | https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf (2026-11-28) | FACT |
| E39 | TxDOT Material Producer List page last updated 2026-10-01 | https://www.txdot.gov/business/resources/materials/material-producer-list.html (2026-11-28) | FACT |
| E40 | TxDOT bid-item average dashboard (24 months, daily 06:00) replaced 3/12-month average documents; upcoming-letting item quantities 42–22 days unofficial, ≤21 days official, hourly | https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html (2026-11-28) | FACT |
| E41 | TxDOT bid tabulations dashboard covers 24 months; pre-January-2025 archive at dot.state.tx.us/business/bt.htm | https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-tabulations-dashboard.html (2026-11-28) | FACT |
| E42 | TCEQ APO open dataset: 1,077 ACTIVE rows; RN, CN, lat/long, material_type, area_disturbed; rows updated 2026-11-27; LIMESTONE 272, GRAVEL;SAND 196, SAND 165 | https://data.texas.gov/api/views/9ixa-7k3m.json (2026-11-28) | FACT |
| E43 | APO: register ≥10 business days before extraction; annual renewal; fee tiers $474–$1,500 by disturbed acres; public-works-only and captive-use exemptions | https://www.tceq.texas.gov/goto/apo (2026-11-28) | FACT |
| E44 | TCEQ rock-crusher standard permit: ≤200 tph, ≤2,640 h/12 months, 440-yd residence setback | https://www.tceq.texas.gov/permitting/air/newsourcereview/mechanical/permcrush.html (2026-11-28) | FACT |
| E45 | TCEQ approved Vulcan Comal WPAP (July 2024); no 2025–26 status found | https://sierraclub.org/sites/default/files/2024-07/PressRelease-WPAP_Approval-July_2024.pdf (search, 2026-11-28) | FACT[U] |
| E46 | TxGIO StratMap Land Parcels: free, not all counties, annual refresh attempt, no explicit licence | https://www.geographic.texas.gov/stratmap/land-parcels.html (2026-11-28) | FACT |
| E47 | Caltrans APP: 40 sources; SMARA #; authorization expiry ≤1 year; updated 11/23/2026 | https://mets.dot.ca.gov/aml/AggregatePrequalificationProgram.php?print=yes (2026-11-28) | FACT |
| E48 | Caltrans Contract Cost Data: 3,476,161 records 1993–2026; latest bid open 11-03-2026; escalation by general CCCI; no export | https://sv08data.dot.ca.gov/contractcost/ (2026-11-28) | FACT |
| E49 | DMR All Mines: 1,976 records; Sand and Gravel 1,079; fields Mine_ID, lat/long, Permit_Num, PermitAcre, FaceAmount; CC BY; modified 2026-11-16 | https://gis.conservation.ca.gov/server/rest/services/MOL/MOLMinesNoAB/MapServer/0 and https://catalog.data.gov/dataset/dmr-all-mines (2026-11-28) | FACT |
| E50 | AB 3098 list obtainable only by e-mail request "until updated to ADA standards" | https://filerequest.conservation.ca.gov/RequestFile/79092 (2026-11-28) | FACT |
| E51 | PRC 2207(g): production, reserves and depletion confidential; statistical releases must aggregate ≥3 operations | https://california.public.law/codes/public_resources_code_section_2207 (2026-11-28) | FACT |
| E52 | CGS MS 52 (2026): 50-yr demand about 8.0 Bt vs permitted reserves about 7.2 Bt; as of 2024-01-01; 24 study areas (2 ≤10 yrs); about 145 Mt/yr 1991–2023 | https://www.conservation.ca.gov/cgs/Documents/Publications/Map-Sheets/MS_052-Aggregate-Sustainability-2026-Supplement-a11y.pdf (2026-11-28) | FACT |
| E53 | MS 52 copyright: all rights reserved; no reproduction without written consent | same PDF as E52 (2026-11-28) | FACT |
| E54 | CGS MLC service includes Production-Consumption Regions and MLC Reports layers | https://gis.conservation.ca.gov/server/rest/services/CGS/IW_MineralResourcesProgram/MapServer (2026-11-28) | FACT |
| E55 | CGS latest non-fuel mineral production bulletin is B-233 (2023) | https://www.conservation.ca.gov/cgs/minerals/mineral-production (2026-11-28) | FACT |
| E56 | CEQAnet project 2025041056: quarry expansion 48.2→161.7 ac, APNs, MND/NOD dates; per-project CSV | https://ceqanet.lci.ca.gov/Project/2025041056 (2026-11-28) | FACT |
| E57 | WSDOT ASA report: lat/long, LA, degradation factor, ASR 14-day and 1-year, per-use test and expiry dates (riprap expired 2026-08-20) | https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344 (2026-11-28) | FACT |
| E58 | WSDOT ASA layer: 8,307 points, 368 active (217 pits, 151 quarries); CSV/SHP/FGDB/GeoJSON | https://data.wsdot.wa.gov/arcgis/rest/services/Shared/GeotechData/FeatureServer/2 (2026-11-28) | FACT |
| E59 | WSDOT Unit Bid Analysis: low, second and third bidders; Excel export; updated at award | https://wsdot.wa.gov/engineering-standards/design-topics/engineering-applications/unit-bid-analysis (2026-11-28) | FACT |
| E60 | WGS Aggregate Resources DDS-31 v3.0 (July 2026): Surface Mining Sites, Test Sites, Resource Areas | https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Aggregate_Resources/MapServer (2026-11-28) | FACT |
| E61 | WA DNR Active_Surface_Mine_Permit_Sites service returns 404 | https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Active_Surface_Mine_Permit_Sites/MapServer/0 (2026-11-28) | FACT |
| E62 | WA statewide Parcels_2026 (WaTech + counties), edited about April 2026, DOR land-use code | https://services.arcgis.com/jsIt88o09Q0r1j8h/ArcGIS/rest/services/Current_Parcels/FeatureServer/0 (2026-11-28) | FACT |
| E63 | ODOT (Oregon) yearly bid data ZIPs 2021–2026; 2026 updated 2026-09-16 | https://www.oregon.gov/odot/business/pages/average_bid_item_prices.aspx (2026-11-28) | FACT |
| E64 | DOGAMI "Surface Mining Permits and Production Information": production reported for Division 30 permits; page updated 2025-03-25; about 13-month lag | https://www.oregon.gov/dogami/mlrr/Pages/surfacemining-report.aspx (2026-11-28) | FACT |
| E65 | CDOT Cost Data Book full-year PDFs 2022–2026 | https://www.codot.gov/business/eema/costdatabook (2026-11-28) | FACT |
| E66 | Colorado DRMS data page 403 to automated fetch; DRMS refers construction-materials production to counties | https://drms.colorado.gov/data (search snippet, 2026-11-28) | FACT[U] |
| E67 | ADOT Cleared Material Sources List (dated 2024-03-19) is an environmental clearance list; PDF 403 | https://azdot.gov/sites/default/files/2024-07/ClearedMSList.pdf (search, 2026-11-28) | FACT[U] |
| E68 | ASMI Approved Aggregate Reclamation Plans list dated Q1 2017 | https://asmi.az.gov/sites/default/files/documents/files/Approved%20Reclamation%20Plans%202017%20ASMI%20Website.pdf (search, 2026-11-28) | FACT[U] |
| E69 | Major Mines of Nevada 2024 excludes aggregate operations | https://minerals.nv.gov/uploadedFiles/mineralsnvgov/content/Programs/Mining/p036_text.pdf (search, 2026-11-28) | FACT[U] |
| E70 | NDEP: aggregate and sand pits excluded from state reclamation permits (NAC 519A.045) | https://ndep.nv.gov/land/mining/reclamation (search, 2026-11-28) | FACT[U] |
| E71 | Utah DOGM Mineral Mine Map with permit number/operator; permit format M/035/0046 | https://ogm.utah.gov/minerals-program (2026-11-28) | FACT |
| E72 | Colorado Public Parcels includes only opt-in counties | https://gis.colorado.gov/Public/rest/services/Address_and_Parcel/Colorado_Public_Parcels/MapServer/0 (search, 2026-11-28) | FACT[U] |
| E73 | PA DEP 2025 Industrial Minerals: production 103,945,203 t (2024: 106,554,087); 87,665.2 permitted acres; 5,418 employees; 898 mines reporting (603 in 2024) owing to small-noncoal inclusion | https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsStatewideProductionSummary.pdf (2026-11-28) | FACT |
| E74 | PA DEP Industrial Minerals annual-report folders 2012–2025; 2025 folder has mines-by-county XLSX/PDF, operator addresses, county summary, statewide summary (dated 2026-08-21) | https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/ (2026-11-28) | FACT |
| E75 | PA 2025 mines-by-county XLSX columns: Company, Permit, Site Name, Permit Acres, Total Tons Production, Mineral, Explosives Used, Employees, Hours Worked, Accidents; production repeated across permits of same site (e.g. 193,414 t twice) | https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx (2026-11-28) | FACT |
| E76 | PA DEP DistrictMiningOperations services include IM surface historic and IM underground active; no active surface IM permit service listed | https://gis.dep.pa.gov/depgisprd/rest/services/DistrictMiningOperations?f=json (2026-11-28) | FACT |
| E77 | "Industrial Mineral Mining Operations" points: 4,972 features with eFACTS CLIENT_ID/SITE_ID (re-hosted by a PA DOH account) | https://services1.arcgis.com/Nifc7wlHaBPig3Q3/arcgis/rest/services/Industrial_Mineral_Mining_Operations/FeatureServer/0 (2026-11-28) | FACT |
| E78 | PennDOT Bulletin 14 (Pub 34) "Aggregate Producers": listing does not assure conformance; supporting-information PDF exists | https://www.pa.gov/agencies/penndot/programs-and-doing-business/construction/construction-bulletins-and-publication-information.html (search snippet; page body not rendered, 2026-11-28) | FACT[U] |
| E79 | Virginia Energy DMM data files: ActivePermits.xls, Production.xls, ActiveContractors.xls; GIS map | https://energy.virginia.gov/mineral-mining/mineralmining.shtml (2026-11-28) | FACT |
| E80 | VA Production.xls = "DMM REPORT TNPR.06 Comparison of Annually Reported Tonnage Data", 40 yearly sheets 1986–2025; columns company, permit, mine, county, type, employees, hours, accidents, tonnage; saved 2026-04-08 | https://energy.virginia.gov/mineral-mining/documents/DATA/Production.xls (2026-11-28) | FACT |
| E81 | VA DMM 2025: 422 permit rows totalling 68,927,119 t, 18 permits ≥1 Mt; 2024: 424 rows, 71,438,883 t (my parse) | same file as E80 (2026-11-28) | FACT |
| E82 | VA ActivePermits.xls ("PEPR.33", yearly to 2025): county, company, mine, permit, commodity, permitted/disturbed/reclaimed acres, original permit date | https://energy.virginia.gov/mineral-mining/documents/DATA/ActivePermits.xls (2026-11-28) | FACT |
| E83 | Virginia Mineral Mining Commodities layers (2023-12-08): Hardrock construction aggregate 68; Sand/Gravel/Clay 226; Limestone 74; fields PePermit, LoX/LoY | https://services1.arcgis.com/svR4Fvpv5xPThQN4/arcgis/rest/services/Virginia_Mineral_Mining_Commodities_WFL1/FeatureServer (2026-11-28) | FACT |
| E84 | NC Mining Permits FS: 2,424 records (Active 743, Released 1,523, Denied 8); Sand and Gravel 1,778, Crushed Stone 229; fields incl. HEARING_DATE, acres, bond, lat/long; last update about 2026-01-28 | https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/NC_Mining_Permits/FeatureServer/0 (2026-11-28) | FACT |
| E85 | NCDOT "NC Materials Supplier Facilities" GIS: approved facilities incl. coarse/fine aggregate; next-day updates from HiCAMS; Plant ID; one record per inspection | https://xfer.services.ncdot.gov/gisdot/Metadata/MaterialsTest/NC%20Materials%20Supplier%20Facilities.pdf (2026-11-28) | FACT |
| E86 | NCDOT Producer/Supplier lookup with Coarse/Fine Aggregate facility types and Plant IDs | https://apps.ncdot.gov/vendor/ApprovedProducts/Producer.aspx (2026-11-28) | FACT |
| E87 | SCDOT QPL 2 (2026-09-30): LA abrasion, absorption, specific gravities, soundness, sand equivalent; 126 SCDOT numbers (my count); borrowed NCDOT/GDOT/ALDOT results flagged; transfer yards listed | https://info2.scdot.org/Materials/QualProd/2%20QPL.pdf (2026-11-28) | FACT |
| E88 | Oklahoma DOM 2025 (as of 2026-07-01): limestone 47,873,858 t; S&G 23,080,849; granite 9,580,337; total 89,110,302 | https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf (2026-11-28) | FACT |
| E89 | Oklahoma DOM 2020 tonnage by county → product → company/site (e.g. Dolese LE-1170 Coleman 1,977,720 t) | https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2020_oklahoma_minerals_production_by_county_product_and_company.pdf (2026-11-28) | FACT |
| E90 | Oklahoma DOT APL "All Aggregate and Stone": about 118 sources; producer code, PLSS location, qualification levels 15–20 | https://www.odot.org/materials/htm-smap/11068-ALL.html (2026-11-28) | FACT |
| E91 | INDOT Certified Aggregate Producers list dated 2026-04-13; 176 producers (149 IN); source code + Q-number (my count) | https://www.in.gov/indot/doing-business-with-indot/files/apl03.pdf (2026-11-28) | FACT |
| E92 | Iowa DOT IM T203 dated 2026-11-04, 56 pp.; 697 A-numbers (my count); durability classes 2/3/3i, friction types; only sources tested within 10 years; transload report | https://maple.iowadot.gov/files/t203.pdf (2026-11-28) | FACT |
| E93 | KYTC Aggregate Source Book dated 2026-09-14: by district and type incl. redistribution yards; AGP source numbers; not the List of Approved Materials | https://Transportation.ky.gov/Materials/Documents/AggregateSourceBook.pdf (2026-11-28) | FACT |
| E94 | MO LRIS Effective Mine Sites 737 points / Boundaries 1,473 polygons; Limestone 339, S&G 249; In-Stream 211; modified 2026-11-02 | https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_LRIS_Effective_Mine_Sites/FeatureServer/0 (2026-11-28) | FACT |
| E95 | NYSDEC Permitted and Reclaimed Mines: 5,050 points; Active 1,632, Reclaimed 3,388; S&G 4,107; fields MINEID, ACRESAFFECTED, COMMODITY | https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Permitted_and_Reclaimed_Mines/FeatureServer/0 (2026-11-28) | FACT |
| E96 | Report on Ohio Mineral Industries 2020: county × use tables; 2020 limestone & dolomite 67,199,822 t produced; S&G 33,248,864 t; industrial-mineral production figures are estimates; directories at ohiodnr.gov/industrialminerals (404 today) | https://dam.assets.ohio.gov/image/upload/ohiodnr.gov/documents/geology/IM1_2020_Wright_2021.pdf (2026-11-28) | FACT |
| E97 | 2024 Report on Ohio Mineral Industries released in November (news) | https://athensindependent.com/mining-activity-report-ohio/ (search snippet, 2026-11-28) | FACT[U] |
| E98 | Ohio DOT Certified Suppliers page links CMS Portal "Certified Aggregate" report (Supplement 1069) | https://www.dot.state.oh.us/Divisions/ConstructionMgt/Materials/Pages/CertifiedSuppliers.aspx (2026-11-28) | FACT |
| E99 | FDOT aggregate acceptance page links "Aggregate Sources" listing at mac.fdot.gov/smoreports; that host returned 403 | https://www.fdot.gov/materials/quality/programs/materialsacceptance/documentation/aggregates.shtm (2026-11-28) | FACT |
| E100 | Lake Belt mitigation fee 5¢/ton from 2018-01-01 (25¢ 2016; 15¢ 2017); 6¢ water-treatment fee expired 2018-07-01; remitted to DOR monthly | http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0300-0399/0373/Sections/0373.41492.html (2026-11-28) | FACT |
| E101 | FDEP Mining & Mitigation: "all Florida mines" web map; ERP jurisdiction split with water-management districts | https://floridadep.gov/water/mining-mitigation (2026-11-28) | FACT |
| E102 | MN DNR ARMP: completed/underway/requested counties; Yellow Medicine 2025-07-22; free GIS + PDF; funding-limited | https://www.dnr.state.mn.us/lands_minerals/aggregate_maps/index.html (2026-11-28) | FACT |
| E103 | Wisconsin Statewide Parcel Map V12: about 3.56M records; V13 tentatively 2027-06-30; free; FGDB/SHP/REST | https://www.sco.wisc.edu/parcels/data/ (2026-11-28) | FACT |
| E104 | GDOT QPL hub and aggregate-supplier document; older SOP: QPL 1 fine, QPL 2 coarse aggregate sources | https://dot.ga.gov/GDOT/pages/QPL.aspx (search snippet, 2026-11-28) | FACT[U] |
| E105 | FHWA state aggregate producer-list links page returned "SERVER ERROR" | https://www.fhwa.dot.gov/pavement/aggregates/producers.cfm (2026-11-28) | FACT |
| E106 | WisDOT approved aggregate report 225-aggrpt.pdf exceeded the 10 MB fetch limit (content not read) | https://wisconsindot.gov/Documents/doing-bus/eng-consultants/cnslt-rsrces/tools/appr-prod/ap-current/225-aggrpt.pdf (2026-11-28) | FACT[U] |
| E107 | BLM National MLRS Mineral Materials feature service (modified 2026-10-19) | https://nlsdbpubgis.blm.gov/arcgishub/rest/services/HUB/BLM_Natl_MLRS_Mineral_Materials/FeatureServer (2026-11-28) | FACT |
| E108 | California has no free official statewide parcel layer (county-by-county or commercial) | West sub-agent search (2026-11-28); no single URL | FACT[U] |
| E109 | Utah parcels via UGRC LIR (voluntary county sharing); licence not found | https://services1.arcgis.com/99lidPhWCzftIe9K/ArcGIS/rest/services/Parcels_Utah_LIR/FeatureServer (search, 2026-11-28) | FACT[U] |
| E110 | MnDOT aggregate page and NYSDOT approved-materials page URLs tried today returned 404 | https://www.dot.state.mn.us/materials/aggregate.html; https://www.dot.ny.gov/divisions/engineering/technical-services/materials-bureau/approved-materials (2026-11-28) | FACT |
| E111 | Iowa Aggregate Source Map feature services (ISU account, 2026-09-08) exist; schema not readable | https://services.arcgis.com/XORNS2fPFySPlBgy/arcgis/rest/services/Iowa_Aggregate_Source_Map_V6_WFL1/FeatureServer (2026-11-28) | FACT |
| E112 | Oklahoma DOM page links annual reports, mining production, permit mapping portal map.mines.ok.gov, non-coal permits for review | https://oklahoma.gov/mines.html (2026-11-28) | FACT |

---

*End of R6b. The companion national-source catalogue is R6a. The next actions are the §4.3 OPEN list and hypotheses H1–H6 in §4.2.*
