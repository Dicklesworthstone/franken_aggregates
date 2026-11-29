# Marching order: Brenner passes B1–B8 (Phases 3–4 merged per pass: propose → refuter-first test → self-attack)

Session `RS-20261128-how-should-frankenaggregates-b`. Workspace
`/Users/jemanuel/projects/franken_aggregates/planning/brenner`. Coordination mode: **ntm-inbox**. Do not register or
send Agent Mail, and never restart or repair it. Brenner operators in play: ◊ Paradox-Hunt, ✂ Exclusion-Test,
⊘ Level-Split, 𝓛 Recode, ⌂ Materialize, ⊞ Scale-Check, † Theory-Kill, and the forced third alternative.

## Your assignment

Find your pane in the table and do only that pass. Write only your output file and your beads.

| Pane | Wave | Pass | Output file |
|---|---|---|---|
| agy_1 | 1 | B1 Substrate, consumption, FrankenSim/matdb expansion, naming | `analyses/B1_substrate_consumption_and_frankensim.md` |
| cod_1 | 1 | B2 Deposit, plant and product state | `analyses/B2_deposit_plant_product_state.md` |
| cod_2 | 1 | B3 The gym | `analyses/B3_gym.md` |
| cod_3 | 1 | B4 Markets, pricing, logistics and customers | `analyses/B4_markets_pricing_logistics.md` |
| agy_2 | 1 | B5 Wedge, data and pre-mortem | `analyses/B5_wedge_data_premortem.md` |
| (wave 2) | 2 | B6 The national and metro twin | `analyses/B6_national_metro_twin.md` |
| (wave 2) | 2 | B7 Agency, assurance, agent surface and obligations | `analyses/B7_agency_assurance_surface.md` |
| (wave 2) | 2 | B8 Money: accounting, tax, capital, M&A, reserves | `analyses/B8_money_capital_reserves.md` |

### Pivotal questions

- **B1 — PU-5/PU-6 Substrate, consumption, FrankenSim expansion, naming.** How exactly should FrankenAggregates build
  on asupersync (0.7.0 on crates.io; HEAD 231 commits past the tag; mining reaches 0.6.2 only through fsqlite and calls
  none of it; FA pins 0.5.0; published fsqlite 0.5.1 and fastmcp 0.14.0 require 0.6.x — MOR_CASE Part E), the suite
  (franken_networkx's integer network simplex and its weight-defaulting traps; frankenscipy's dense-only LP, 2,048-node
  MILP, no QP; frankensqlite; frankentui; fastmcp_rust), FrankenSim (nightly, path-only, nothing above L2, every matdb
  answer Estimated, the card-data-plus-oracle-test contribution rule, enumeration ratchet; comminution covers grinding
  not crushing or screening — Part C) and franken_accounting (RED status; no mass unit; feed rows refuse extra tags;
  consolidation posts nothing — Part D)? Decide the crate map (aggregates-local vs upstream), consume / lift /
  subprocess / oracle per dependency, the build-graph split, version-pin policy, how one asupersync `Cx` is reached,
  and the admission rule that stops "consume, never fork" decaying into "consume nothing" (Part A lessons). Decide the
  **matdb expansion**: which aggregate cards go upstream as card data + oracle tests (lithology cards; test-method-keyed
  properties: gradation C136/C117, specific gravity and absorption C127/C128, LA abrasion C131/C535, soundness C88,
  Micro-Deval D6928, ASR C1260/C1293, polish and acid-insoluble, bulk density C29, flat and elongated D4791, sand
  equivalent D2419; Bond crushing work index and abrasion index; JK A×b; UCS), how ASTM precision (repeatability,
  reproducibility) is encoded when the compiler has no grammar for it, the first data tranche (TxDOT rated-source
  catalogs), the Whiten-crusher-on-existing-closed-circuit-solver hypothesis (Part C), what stays downstream
  (correlations, prices), licence tiers, drift gates. Decide the **crate prefix and binary names** (candidates
  `fquarry`, `fagg`, `faggr`, `fagr`, `fstone`, `fagx`; `fa*` collides on PATH with franken_accounting's `fa`/`fad`;
  check crates.io and the suite). Decide the geospatial minimum (the suite has none): CRS subset, points/polygons,
  road/rail/water network graphs, rasters for lidar/imagery-derived products; what to build and what to refuse.
- **B2 — PU-1 Deposit, plant and product state.** What is the unit of state from rock to saleable product? Candidates
  include a block model with lithology and quality by bench; a bench-face "quality vector"; a product-yield matrix per
  plant setting (the LP view, Part B); a size-distribution population-balance flowsheet (Whiten crusher, Karra/VSMA
  screen, Plitt cyclone — Part F) at steady state or in time steps with surge bins; a hybrid tiered fidelity. How do
  blasting (Kuz-Ram/Swebrec with hidden rock factor; fines under-prediction), crusher settings (CSS, reduction ratio,
  stage-of-origin particle shape), screening (moisture derating), washing (fines, water, ponds) and wear produce a
  **co-product slate** with specification properties (gradation, fines, flakiness, LA/soundness/Micro-Deval, absorption,
  ASR) and costs (kWh/t, liners, diesel)? Which properties are additive under blending and which are not (Part B)? How
  are stockpiles, belt scales, scale tickets, drone surveys and bulk density/moisture reconciled (WLS with gross-error
  tests — mining's `fmine-recon`, its 128/64 caps and fixed state — Part B)? How does state map onto the model project's
  `Claim` (support, additivity, evidence class)? Fermi-estimate cost per simulated plant-day at each fidelity tier and
  what a gym can afford across thousands of sealed-world runs. Use FA-1 (limestone, three-stage plant + manufactured
  sand) and FA-3 (S&G wash plant) as test cases; give the product contribution per constrained hour as an LP dual and
  check it against R2's worked example.
- **B3 — PU-2 The gym.** Aggregates decisions resolve on clocks from minutes (dispatch, load-out) through days/weeks
  (campaigns, stockpiles, maintenance), months (quotes, price increases, bids — win/loss observable), years (stripping,
  phase development, permits) to decades (reserves, greenfields, M&A). What is the unit of work and the environment
  contract? Candidates include (A) a step-based VecEnv per clock with hierarchical desks; (B) frozen policy-artifact
  evaluation in sealed worlds (forestry's PolicyArtifact + ConfirmationRequest, Part A); (C) evidence purchase (drill a
  hole, run a lab test, fly a drone survey, commission a market study); (D) registered forecasts scored against real
  public data as it arrives; and a forced third alternative. Specify per flagship: observation and action spaces;
  time-step semantics and season kinds (R1 proposes six clocks and five season kinds); sealed truth worlds and their
  misspecification families (demand, competitor pricing and capacity behaviour, geology and yield, equipment failure,
  weather and workable days, permit outcomes, price elasticity and customer switching, freight rates, inflation —
  R1 lists 14); baselines (competent-operator heuristics, LP product-balance planner, cost-plus pricing, nearest-source
  dispatch — R1 BL-A0…A8); planted exploits drawn from the industry's own perverse incentives (tons→excess inventory,
  average price→mix games, EBITDA→deferred maintenance, unit cost→overproduction, short-term return→high-grading,
  quoting below the delivered-cost floor, shifting queue time onto haulers); terminal marks (inventory at sealed NRV,
  reserves by product, deferred stripping and maintenance as liabilities); scoring (paired common random numbers;
  alpha spending α_i = α/[i(i+1)]; power with within-day correlation — R1: 12.8 shipping days at ICC 0.05, 48 at 0.2);
  the sealer as a separate process/OS user (mining's seal is a developer guard — Part A); competing agents in one
  market and the competition-law wall (no tacit-collusion training ground; Part I enforcement history); the real-world
  forecast lane (USGS quarterly MIS, BLS PPI WPU1321, MSHA quarterly hours, company quarterly ASP and shipments, VA/PA/OK
  annual production) with effective-resolution arithmetic (R1: public-company lanes alone need 12–24 years; state-level
  USGS lanes 1.3–6 years). How does an agent run a whole company inside the gym (a hierarchy of environments, desks
  with registered baselines for the parts it does not control)?
- **B4 — PU-4 Markets, pricing, logistics and customers.** How are demand and price formed and coupled to operations:
  delivered-cost spatial competition among *qualified* sources (DOT approval by source, product and use — Part H),
  capacity limits, FOB vs delivered pricing, quotes and bids with win/loss, annual price letters, purchase orders
  without firm quantities (Part I), contracts with ready-mix/asphalt/contractors/DOT jobs, rebates and fuel surcharges,
  vertical integration and internal transfers; logistics (truck payload by state bridge-formula table, $/mile and
  $/hour, haul-cost by distance; rail unit trains and yards; barge; ocean self-unloaders; terminals as inventory nodes);
  load-out and dispatch queues (M/M/c, M/G/c; scale house; appointment systems; hauler detention); demand by end use
  (lettings, permits, starts, nonresidential spend; ~5.7–5.8 t/person/yr nationally, 3.8–12.6 by region — Part I);
  seasonality and workable days. Which solvers exist (franken_networkx network simplex; frankenscipy LP; mining's PDLP
  `fmine-lp`) and which must be built (multi-source Dijkstra catchments with FOB offsets; capacity-constrained spatial
  equilibrium; discrete-choice demand)? Where is the **competition-law boundary**: what pricing features, data and
  multi-agent setups are refused (Part G/I DOJ, FTC and state AG cases define product × qualification × county markets;
  2026 enforcement moved downstream to asphalt and ready-mix)? Work FA-1's economics end to end (delivered price at the
  customer = FOB + haul; the catchment boundary; the value of a 1-point yield gain vs a $0.50/t price increase vs a
  10-minute queue reduction), with numbers labelled.
- **B5 — PU-7 Wedge, data and pre-mortem.** Which first end-to-end journey proves the system: FA-1, FA-5, or a smaller
  wedge (for example "one site's tickets + belt scales + surveys → reconciled inventory and product balance → one pricing
  or campaign decision → registered forecast"; or "one metro's public-data twin with backtests")? What data feeds
  calibration and validation (Parts G–I): licences (ODbL for OSM; CGS "all rights reserved"; TOARC "internal use only";
  California statutory confidentiality), at-risk sources (HIFLD Open gone; EJScreen removed; stormwater data frozen;
  FAF base-year change), paywalled-only series and free proxies, the minimum validation corpus. Without real company
  data, what is a credible synthetic-but-realistic FA-1 site (DR1/DR2 worked scenarios as a known-answer battery — R1
  found 12 of 13 reproduce)? Build order with what is reachable at 3, 6, 12 and 24 months; kill criteria; gate
  arithmetic computed up front (pass probability under truth and under the alternative). Pre-mortem: assume 18 months
  later the program failed; give the five most likely causes and the earliest observable signal of each.
- **B6 — PU-3 The national and metro twin.** How is the U.S. aggregates system represented and identified from free
  data? The supply spine (MSHA Mines file: 4,334 stone + 6,029 S&G active/intermittent IDs, 24%/49% portable; EPA FRS
  without MSHA IDs; state permit lists; OSM 19,032 quarry outlines with sparse attributes; SEC Exhibit 95 MSHA-ID lists
  ≈ 1,350 company-attested ownership labels; ownership lag after deals — Part G); entity resolution to physical sites
  and truck gates with confidence grades; effective-dated ownership; capacity and output inference (MSHA hours → tons
  with priors ≈ 11–13 t/h; validated on VA/PA/OK permit tonnage, which share no imputation with USGS — Part H); tiering
  (R8: ≈ 1,400–1,700 named sites, ≈ 5,100 archetypes, a county fringe supply curve); demand by county × quarter × end
  use; network distances and delivered-cost catchments; rail/water/import inflows; deficit markets; calibration targets
  versus held-out validation targets and the **circularity trap** (USGS imputes from MSHA hours; 25–53% of state
  end-use tonnage is estimated; 58–75% has no stated end use); backtests (R8 lists twelve with tolerances). What
  claims may the twin make at each level (site, county, metro, state, nation) and which are refused? How does the twin
  seed gym worlds (posterior draws) and FA-5?
- **B7 — PU-9 Agency, assurance, agent surface and obligations.** What may an agent do without human authority in
  simulation, shadow and reality; the authority-token and mandate model by action class and resolution time; the agent
  surface (robot-first CLI, JSON envelope, typed refusals that teach the next command, robot-docs, MCP, TUI); proof of
  what an agent did and how well (forecast ledger by author, scorecards, offline verifier); field interfaces read-only
  (scale-house/ticketing exports — Command Alkon et al., belt scales, plant telemetry, fleet, drone surveys, lab LIMS,
  ERP — Part F); conflicts of interest and MNPI for listed producers; obligations — MSHA (inspections, violations,
  powered haulage, the respirable crystalline silica rule's stayed/proposed status — Part F), state mining and
  reclamation permits and bonds, NPDES/MSGP stormwater, air permits, blasting limits, local land-use hearings,
  reclamation and ARO; how a company is run end to end by a chain of delegated agents (CEO desk → region → plant →
  sales/dispatch) with accountability that decomposes; an agent-ergonomics gate.
- **B8 — PU-8 Money: accounting, tax, capital, M&A and reserves.** The accounting and tax pack (freight gross vs net
  and three incompatible company presentations; joint-product and by-product inventory costing; abnormal capacity;
  stockpile measurement by survey and density; production-phase stripping; ARO; mineral-lease scope-out from ASC 842;
  percentage depletion 5% vs 14% by end use with the 50% limit and gross-income-from-mining rules; 2026 bonus
  depreciation; severance taxes on tons mined; delivery-charge sales-tax rules by state; intercompany elimination of
  internal aggregate sales — Part D); the FA bridge contract and upstream asks; the capital program (expand vs acquire
  vs greenfield vs terminal vs rail yard; entry costs and lead times from DOJ filings — a Kansas City quarry "$3 to 4
  million" and "approximately five years", a rail-served quarry plus Dallas yard "> $50 million" — Part G); M&A
  valuation and synergies (EV/EBITDA multiples, divestiture remedies); reserves (S-K 1300 aggregates practice: no
  material property, regional reporting, price basis per product category and division, DR1's seven-layer reserve
  bridge — Parts B, F, I); DecisionCards with flip margins and value of information. Reproduce the known-answer tests
  (R4 lists 16; R1/R2 the NPV correction to $104.07M) and say which become gates.

## Read first (all)

1. `intake/question_of_record.md` (this workspace), including flagships FA-1…FA-5.
2. `/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md` — the neutral case file (E001–E1059). Cite its E### IDs.
   Its DIGEST rows are agent-checked but not yet independently re-checked: verify any load-bearing row in its primary
   source before relying on it, and say when you did.
3. The digests relevant to your pass in `/Users/jemanuel/projects/franken_aggregates/planning/research/`:
   R1 (mining architecture + gym pattern), R2 (mining subsystems → aggregates), R3 (FrankenSim + matdb), R4 (FA +
   accounting pack), R5 (asupersync + suite), R6a (federal data), R6b (state + Canada data), R7 (methods + vendors),
   R8 (industry structure + anchors). Digests contain DESIGN proposals; treat them as candidates to test, not answers.
4. Primary sources as needed (read-only): the mining plan
   `/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (811 KB — grep and
   read ranges, never whole), the forestry plan `/Users/jemanuel/projects/franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`
   (1.2 MB — grep and read ranges; §27–§29 gym/agency/surface are the most mature sibling design), the repos
   `/Users/jemanuel/projects/{franken_mining,frankensim,asupersync,franken_accounting,franken_networkx,frankenscipy}`
   (read code at the pinned commits in MOR_CASE's header with `git -C <repo> show <commit>:<path>`), and the owner's
   documents `/Users/jemanuel/projects/franken_aggregates/deep_research_prompt.md`, `deep-research-results-chatgpt.md`
   (DR1) and `deep-research-results-chatgpt-jeprompt.md` (DR2). Never read a file over 1 MiB whole.

## Procedure

1. **Propose** at least four competing hypotheses (candidate designs or answers) for your pivotal question. One must be
   the status-quo or simplest baseline (for example "copy the mining design", "use the incumbent tool", "point
   estimates from public data"). One must be a **forced third alternative** outside the obvious binary, labelled
   `origin: third_alternative`. For each give: claim · mechanism · sharp falsifier · expected evidence · cheapest
   discriminating test.
2. **File beads** from this workspace directory (`cd /Users/jemanuel/projects/franken_aggregates/planning/brenner`):
   `br create "H-B<n>-<letter>: <one line>" --type=task --labels=hypothesis,pass-B<n> --priority=2 --external-ref=H-B<n>-<letter> --description="claim: ...\nmechanism: ...\nfalsifier: ...\nexpected_evidence: ...\ncategory: design\norigin: proposed|third_alternative\nconfidence: speculative|low|medium|high\nstate: active\nparent: Q-001"`.
   If `br` fails (lock contention is possible with several writers), wait 20 s and retry twice; then record the
   failure in your output file and continue. Never try to repair the database.
3. **Test, refuter-first.** Try to kill each hypothesis with evidence from code, data and documents before gathering
   support. Cite `path:line`, a URL with access date, or the command you ran and its output. Bounded executions are
   encouraged (shell, `rg`, `jq`, small Python scripts under `deliverables/scripts/` run with `python3 -I`; small
   downloads into a new empty directory under `/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/<your pane>/`,
   treated as untrusted data and never executed). **Do not run cargo builds** — the build host is heavily loaded.
   Literature you cannot verify is marked **[U]**. Never invent a citation, number or result. A Fermi estimate shows its
   inputs. Do not send personal information to any website.
4. **Self-attack.** Argue against the hypothesis you currently favour. Name the observation that would make you abandon
   it.
5. **Verdict table**: KILL / DOWNGRADE / SURVIVE (amended), one row per hypothesis, with its role in the final design.
   Update each bead's description to `state: killed|downgraded|survived` and its confidence (`br update <id> --description=...`).
6. **Recommended design**, as concrete as a plan section: data structures, crate or module boundaries, interfaces,
   invariants; claims labelled FACT (verified, cited), DESIGN (proposed), HYPOTHESIS (testable), TARGET (measurable
   goal) and OPEN (unresolved, each with a fail-closed default); bets, each with a falsifier and the milestone where it
   is tested; gates and kill criteria with their arithmetic stated up front. Units on every number (short tons vs
   metric tonnes explicitly).
7. **Flagship check.** How your answer serves FA-1…FA-5. Re-check falsifier (b) for your domain: which decisive
   quantities have, or lack, a published quantitative model and free data.
8. **Plan-ready summary** (last section, ≤ 60 lines): the crates, types, verbs, registries, gates, kill criteria and
   OPEN items your pass contributes, so the plan author can integrate without rereading the whole file.

## Output file format

Start with a header table (pass, pane, pivotal question, inputs read, commits checked, beads filed, label legend), then
sections: 0 Verdict (one screen) · 1 The paradox in your terms · 2 Hypotheses · 3 Tests, refuter-first · 4 Self-attack ·
5 Verdicts and bead updates · 6 Recommended design · 7 Flagship check · 8 Plan-ready summary. Typical length 400–800
lines. Write decisions, not essays. Everything outside your output file, `deliverables/scripts/` and your scratch
directory is read-only; never delete any file. When finished, print exactly one line to your pane:
`DONE B<n> analyses/<file> beads=<ids>`.
