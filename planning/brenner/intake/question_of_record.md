# Question of Record — RS-20261128-how-should-frankenaggregates-b

## Question
How should FrankenAggregates be architected, and in what order built, so that it is (a) a bottom-up, evidence-honest
simulation of U.S. construction aggregates — geology and reserves, permitting, drill and blast, crushing, screening and
washing, product quality and specification, stockpiles and reconciliation, load-out and dispatch, truck, rail and water
logistics, delivered-price local markets, customers, vertical integration, capital, M&A, accounting and tax — scaling
up to a national and metro digital twin built from free public data; and (b) a gym in which AI agents manage
aggregates assets and whole aggregates companies end to end, with performance measured without being gamed, later
shadowing real companies read-only; built on asupersync, the franken suite, FrankenSim with its materials database,
and franken_accounting as the book of record?

## Paradox
The money in aggregates is made in a handful of decisions — what to make (a co-product slate from one crusher setting),
what to charge each customer at each delivered location, how to dispatch trucks, which reserves to open — that depend
on quantities that are private at site level: tonnage, capacity, price, customer, cost (MOR_CASE Part G: no federal
source observes site tonnage, capacity, price, reserves or customers; MSHA's production field is coal-only; USGS
imputes nonrespondents from MSHA hours). Public data constrain only aggregates (state × quarter tonnage, company
segment ASPs, merger-case market definitions). So a national twin can match every published total and still be wrong at
every site, and a gym calibrated on that twin inherits its errors — agents would learn the twin, not the industry.
Meanwhile the model project's discipline ("no naked numbers", Indeterminate when unknown) would mark most site-level
quantities Indeterminate, yet a quarry manager must quote a price this afternoon. Either the twin is detailed and
unidentified, or honest and too coarse to act on — unless a mechanism makes it both.

## Falsifier
The session stops if either holds:
- (a) **Already answered.** franken_mining's plan transfers to aggregates by renaming alone: at least 90% of its
  subsystems and its testpit map to aggregates with no new mechanism. Check: MOR_CASE Parts A–B (E101–E295) and
  `planning/research/R2…md` §3. *Pre-check (operator, 2026-11-28 19:45Z): does not fire* — R2 lists eleven
  aggregates subsystems with no mining analogue (delivered-price spatial competition, dispatch and load-out queues,
  scale-house ticketing, quote/bid win–loss, DOT source qualification, product balance, yards and terminals, vertical
  integration with transfer elimination, recycled materials, an antitrust guard, seasonality and workable days); the
  mining market is a hard-coded commodity price deck; `fmine-plant` has no crusher, screen or size-distribution unit.
- (b) **Malformed.** No decisive quantity has both a published quantitative model and free calibration or validation
  data anywhere in the U.S. *Pre-check: does not fire* — Virginia, Pennsylvania and Oklahoma publish permit- or
  company-level tonnage (Part H); TxDOT, WSDOT, SCDOT and Iowa DOT publish source-level test results (Part H); MSHA
  publishes quarterly hours per mine (Part G); USGS publishes state × quarter tonnage (Part G); public companies
  publish quarterly shipments, freight-adjusted prices and cash gross profit per ton (Part I); merger enforcement
  records define local markets (Parts G, I); crusher, screen and blast models are published (Part F). Each pane must
  still re-check (b) for its own domain: if a decisive quantity in your pass has no published model and no free data,
  say so.

## Flagship tasks (concrete test cases for every pass; not a wedge decision)
- **FA-1 Metro-fringe hard-rock quarry.** One truck-served limestone or granite quarry (≈ 1–3 Mst/yr) at the edge
  of a growing metro, 20+ products from a three-stage crushing and screening plant, one wash plant for manufactured
  sand, competing qualified quarries within 15–40 miles, DOT-approved sources, a scale house, contract haulers, a
  20-year reserve with a pending expansion permit. Decisions: plant settings and campaigns, product mix, stockpiles,
  quotes and annual price increases, dispatch and load-out, maintenance and wear parts, stripping and phase
  development, the expansion permit.
- **FA-2 Regional network with a rail yard.** Several quarries and pits plus a rail-served distribution yard into a
  deficit metro 100–200 miles away (the DFW pattern); unit trains, yard inventory, the delivered-cost catchment
  boundary against local supply, internal transfers to owned ready-mix and asphalt.
- **FA-3 Sand-and-gravel wash plant.** A glacial or alluvial pit with variable deposit gradation, wash water, fines
  ponds and reclamation obligations, seasonal northern operation (first quarter ≈ 4–19% of annual tonnage), concrete
  sand and stone specification risk.
- **FA-4 Aggregates company.** A multi-region company (public or private) with acquisitions and divestitures,
  greenfield and expansion permitting, capital allocation, financing, vertical integration, accounting and tax
  (depletion, ARO, freight presentation, intercompany elimination), reserve disclosure under S-K 1300, and
  competition-law constraints on pricing and deals.
- **FA-5 Metro market twin.** Every qualified source serving one metro (for example DFW, Atlanta or Denver) from
  public data, with delivered-cost catchments, a demand model by end use, imports or rail and water inflows, and
  backtests against public series; the bridge from the gym to real data.

## Scope
- Architecture and crate map; consumption posture toward asupersync, the suite, FrankenSim and franken_accounting.
- Deposit, bench and product-quality representation; drill and blast; plant flowsheet; quality control; stockpiles
  and reconciliation; energy and wear.
- Markets, pricing, customers, logistics and dispatch; vertical integration; the competition-law boundary.
- The national and metro twin; the physical-site spine; entity resolution; calibration versus independent validation.
- The gym: unit of work, sealed worlds, misspecification families, baselines, exploits, scoring, real-world forecast
  loop.
- Money: accounting and tax pack, capital program, M&A and valuation, reserves.
- Agency, authority, agent surface, obligations (permits, MSHA, environment, reclamation), field interfaces.
- Wedge, data plan, build order, gates and kill criteria.

## Out of scope
- Writing implementation code now.
- Legal, tax, engineering, appraisal or investment advice to real parties; trading.
- Any write path to real plant, scale-house, fleet or dispatch control systems.
- Any use of non-public competitor information.
- Editing any sibling repository (FrankenSim, mining, FA, asupersync, the suite): read-only.

## Mode
fresh-question (design-space investigation over code, data and documents).

## Provenance
Owner request (MOR_CASE E001–E004). Evidence base: `/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md`
(E001–E1059). Research digests: `/Users/jemanuel/projects/franken_aggregates/planning/research/R1–R8`.

## Stakes
The answer fixes the costliest-to-reverse choices (claim and ledger schemas, the site-ID spine, product and plant-state
representation, the gym's unit of work and seal, substrate posture, public names) and the build order of a
24–36-month program. A wrong gym produces false claims that agents manage quarries better; a wrong twin produces
confident site-level numbers nobody can check; a wrong pricing design creates competition-law exposure; a wrong wedge
repeats the model project's open-M0 breadth problem.

## Initial paradox bead

H-000 (origin: anomaly_spawned, state: proposed):

```yaml
claim: An aggregates twin and gym can be both detailed and honest only if (i) every site-level quantity is carried as
  a posterior conditioned on public aggregates (MSHA hours, state tonnage, company segments, DOT approvals, imagery),
  never as a point fact, and gym truth worlds are sampled from that posterior so that agents face the twin's real
  uncertainty; and (ii) consequential forecasts are registered before publication and scored against the public
  series as they arrive (USGS quarterly tonnage, BLS PPI, MSHA hours, company quarterly prices and shipments, state
  production files).
mechanism: A policy that exploits one point-estimate twin fails across posterior draws; registered forecasts turn
  slow, coarse public truth into an unforgeable score record; held-out state production files (VA, PA, OK) and
  imagery validate site-level structure independently of the MSHA-hours calibration.
falsifier: Posterior draws consistent with all public aggregates are so wide that every pricing or capacity decision
  in FA-1 has the same expected value across them (no decision-relevant information); or no registered forecast lane
  resolves within 12 months with enough effective resolutions to separate skill from luck.
expected_evidence: MSHA hours→tonnage fits validated on VA/PA/OK permit tonnage; state × quarter USGS series;
  company quarterly disclosures; DOJ market definitions; published crusher/screen models.
category: phenomenological
origin: anomaly_spawned
confidence: speculative
parent: Q-001
session: RS-20261128-how-should-frankenaggregates-b
```

---

## Self-test
1. [x] Out of scope names read-only siblings and no-code; hard to misread.
2. [x] Falsifiers (a) and (b) are checkable from MOR_CASE in under an hour; both pre-checked.
3. [x] Scope bullets are each bound to a named pass (intake/MO-PASS-B1-B8.md).
