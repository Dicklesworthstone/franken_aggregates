## 0. Document control

### 0.1 How to read this plan

This is the design and build plan for **FrankenAggregates**: a bottom-up simulation system and gym for U.S.
construction aggregates (crushed stone, construction sand and gravel), a national and metro digital twin built from
free public data, and an agent-operable operating layer that can later shadow real aggregates companies read-only.
It is written for two readers at once: the implementing agents, who must be able to start work from this document
and the bead graph alone, and the human owner, who ratifies scope, risk and the open decisions in §44.

Labels (spine §S2). Every load-bearing statement carries one:

| Label | Meaning | Required companion |
|---|---|---|
| FACT | verified | an anchor: MOR_CASE `E###`, `path:line@commit`, a command, or a URL with access date |
| DESIGN | proposed by this plan | the decision id (`ADR-…`) and a one-paragraph why |
| HYPOTHESIS | testable, untested | the test, its cost and what would kill it |
| TARGET | a measurable goal | the gate that measures it |
| OPEN | unresolved | owner, deadline milestone and a **fail-closed default** |
| [U] | source not verified locally | context, never proof |

Anchors. `E###` rows live in `MOR_CASE.md`; its **Verification Ledger** (independent re-check of 145 rows) overrides
the row text where it says CORRECTED or PARTIAL. `H-B<n>-<x>` are Brenner hypotheses (beads `bb-***` in
`planning/brenner`), `X<n>` cross-examinations, `ADJ-X<n>-<k>` and `ADJ-P-<k>` the lead's adjudication rulings,
`C###` audited MOR claims, `IW-nn` idea-wizard ideas. No number appears without units, support, basis, as-of date
and evidence class (INV-P2). "Short ton" (st, 2,000 lb) is the industry's U.S. reporting unit; USGS reports metric
tonnes (t). Conversions are exact (1 st = 0.90718474 t) and the basis is always named.

Conventions. Crate prefix `fquarry-`, CLI `fquarry`, refusal codes `FQUARRY-REF-nnn`, exit codes 0/2–9 (never 1),
milestones M0 (month 3), M1 (6), M2 (12), M3 (18), M4 (24). ID families, areas and blocks are in Appendix H; the
refusal catalogue is Appendix I; the glossary is Appendix G.

### 0.2 How this plan was produced

The plan follows the house method of franken_mining and franken_forestry. Every step left an artifact in
`planning/`, so each choice can be traced and re-run.

1. **Owner intent.** The owner's request and three owner documents in the repository root
   (`deep_research_prompt.md`, `deep-research-results-chatgpt.md` = DR1, `deep-research-results-chatgpt-jeprompt.md`
   = DR2). DR1 and DR2 are unverified secondary material; their errors are recorded (E018, E020).
2. **Nine research reports** (`planning/research/R1…R8`): the mining architecture and gym pattern, mining
   subsystems mapped to aggregates, FrankenSim and matdb, franken_accounting, the asupersync suite, U.S. federal data,
   state and Canadian data, technical methods and vendors, and U.S. industry structure and calibration anchors.
3. **A neutral case file** (`MOR_CASE.md`): 983 indexed rows, including 959 extracted from the reports' evidence
   tables (`planning/tools/extract_evidence.py`, `build_mor_case.py`), a decision contract, assumptions and nine
   pivotal unknowns. An independent Codex pane re-checked a stratified 145-row sample against the cited sources:
   132 VERIFIED, 7 CORRECTED, 5 PARTIAL, 1 UNVERIFIABLE, and resolved eight cross-report discrepancies (E017–E024).
4. **A Brenner hypothesis session** (`planning/brenner/`): eight design passes B1–B8 (substrate, material state,
   gym, markets, wedge and data, national twin, agency, money), each with at least three hypotheses including a
   forced third alternative, refuter-first tests and executable probe scripts; eight cross-examinations X1–X8 by a
   different pane (cross-model-family where possible); and the lead's adjudication `ADJ_lead_X1-X8.md`, which
   re-ran the decisive premises. Rulings there override the design passes.
5. **An idea wizard** (30 → 5 → 15 ideas, `planning/idea_wizard/IDEA_WIZARD_30_5_15.md`), generated without sight
   of the design passes.
6. **A modes-of-reasoning analysis** (`.mor/run-20261128T193000Z/`): a baseline mapper and four bounded operators
   (Fermi value levers, statistical identification of the twin, adversarial gym exploits, legal and licence
   obligations), normalised into `MOR_CLAIMS.jsonl` and audited by a different pane before synthesis.
7. **Part writers** under binding conventions (`planning/PLAN_SPINE.md`, `planning/plan_parts/MO-PLAN-WRITE.md`),
   integration by the lead, and review rounds by rotating model families.
8. **An external deep review** (`planning/review/EXT1_deep_review.md`, 55 items and eight flagship programs, from a
   model outside the session). The lead re-checked its premises and arithmetic and ruled on every item
   (ADJ-E1-01…50); per-part integrations are logged as `planning/review/IE1_*`.

Roster and an incident, disclosed. The lead was Claude (Opus). Design, cross-examination, verification and writing
panes were four Codex panes and two Gemini panes in one NTM session. Claude subagent capacity hit its weekly limit
during the run (HTTP 429), so no Claude subagent produced any artifact after that point; the lead did not switch
accounts (an owner decision; rationale [U]). Cross-family review is therefore Codex ↔ Gemini plus the lead's
re-checks; where a Codex pass was attacked by another Codex pane, the attacker was a different pane with a fresh
context.

### 0.3 Decision register

Every architecture decision is an `ADR-<AREA>-nn` row with a one-paragraph reason in its home section. The index is
generated from the part registers.

<!-- GEN:ADR-INDEX -->

### 0.4 What "Implemented" means

A capability is **Implemented** only when all seven hold (spine §S5): code merged; its `CONTRACT.md` states inputs,
outputs, invariants, refusals and no-claims; unit tests plus at least one known-answer or oracle test; a gate record
with arithmetic and the command that produced it; reachability from a registered verb (or use by one); evidence
class and provenance on its claims; and a fresh agent can use it from `fquarry robot-docs` alone. Anything less is
"exists", "scaffolded" or "planned", and the plan, the docs and every status report say which. A gate verdict is
`Pass` only after an independent re-run. A producer's own passing check is recorded as `PassSelfVerified`:
evidence while the gate stays open, never a pass (§40.5; L5, L13). *Why:* checked reachability and independent
proof prevent code presence or a producer's test from being reported as a usable capability.

### 0.5 Change control and plan-size discipline

- The plan holds the current design only. History (passes, cross-exams, rulings, review rounds) lives in
  `planning/` and is cited by anchor, never retold (L6). *Why:* implementation agents need an unambiguous contract.
- A change to a binding convention (names, ID families, refusal blocks, invariants, crate atlas) is a spine
  amendment with a ruling id, then a plan edit. A change to a gate threshold carries its new arithmetic.
  *Why:* changing a shared contract or test threshold can alter every dependent stage.
- Tables generated from registries (ADR index, gate and kill registers, refusal catalogue, bead counts) are never
  hand-edited (L9). The assembler (`planning/tools/assemble_plan.py`) fails on an unfilled marker, a duplicate id or
  a cited registry path without an Appendix H row. *Why:* generated tables expose drift at assembly.
- Keep the plan self-contained and justify each decision. *Why:* line count is a poor proxy for implementation scope.

## 1. What "solving aggregates management" means here

### 1.1 The industry in one screen

FACT (U.S., 2025 estimates unless noted; each row names its own anchors, from E017 to E963):

| Quantity | Value | Anchor |
|---|---|---|
| Crushed stone production | ≈ 1.5 Bt, ≈ $27B; ≈ 1,400 companies, ≈ 3,500 quarries, > 180 yards | E733, E948, E951 |
| Crushed stone use | 72 % construction aggregate, 17 % cement, 6 % lime | E950 |
| Crushed stone unit value | $13.26/t (2021) → $18.50/t (2025e), FOB plant, mixed products | E953 |
| Construction sand and gravel | ≈ 870 Mt, ≈ $12.6B (MCS 2026); ≈ 3,400 companies, ≈ 6,500 pits, > 200 yards; $14.50/t | E734, E949, E952, E954 |
| S&G sold or used | 923 Mt (USGS Q2 2026 MIS, 2025 full-year estimate) | E017, E946 |
| Construction aggregates sold or used | ≈ 2,400 Mt and ≈ $40.0B projected value (2025, USGS Q2 2026 MIS) | E947, E959 |
| Concentration of output | 397 crushed-stone operations ≥ 1 Mt made ≈ 50.5 % of tonnage; 15 operations ≥ 5 Mt made 7.3 % (2023) | E962, E963 |
| Concentration of control | 10,363 active/intermittent aggregates mine IDs, 4,828 distinct controllers; top 10 controllers hold 15.7 % of IDs | E723 |
| Live MSHA canvass IDs (2026-11-27 build) | 4,334 Stone, 6,029 Sand & Gravel; portable flags 1,059/4,334 (24.43 %) and 2,963/6,029 (49.15 %) | E023, E718–E721 |
| End use unknown | 59 % of crushed stone and 74 % of S&G tonnage had no end-use breakdown (2023) | E960, E961 |
| Imports | ≈ 10 Mt crushed stone; ≈ 4 Mt S&G, ≈ 90 % from Canada | E955, E956 |

Three structural facts shape everything below.

1. **Haul economics make most markets local.** Delivered cost rises with truck distance (≈ $0.19 per delivered st per
   one-way mile at $2.336/truck-mile, 25 st/load and an empty return, C033). A qualified alternative with spare
   capacity at the same use and cut is the delivered-cost comparator a buyer actually has. Rail or water extends
   feasible reach only where the terminal and dray legs fit (FA-2; §§20–22). Federal merger cases define aggregates
   markets locally (App. J.4).
2. **One crusher setting makes many products at once.** A plant produces a joint slate of sizes, fines and rejects;
   pushing one product pushes the others. The money is in selling the slate, not one SKU (B2, IW-02).
3. **Reserves, permits and qualification are the moat, and they move on slow clocks.** A quarry's value is the
   permitted, qualified, market-absorbable tonnage it can sell over decades. Permits take years; source approvals
   expire; reclamation obligations accumulate. Most of the long-run value is decided on yearly-or-slower clocks.

### 1.2 The decisions an aggregates company makes, by clock

| Clock (spine §S7 item 6) | Decisions | Who decides today |
|---|---|---|
| Event (seconds–minutes) | scale ticket, load-out assignment, truck release, reject at the gate | scale clerk, loader operator |
| Hour | crusher CSS, screen decks, feed rate, wash water, surge bins | plant operator, superintendent |
| Day | campaigns, shift plans, dispatch plan, blasting, stockpile moves | plant and pit managers, dispatcher |
| Week | quotes, maintenance windows, wear-part changes, survey reconciliation | sales, maintenance, controller |
| Quarter | price increases, stripping, inventory, working capital, haul contracts | GM, regional VP, controller |
| Year and slower | capex, expansion permits, reserve sequencing, rail/water yards, acquisitions, divestitures, closure | CEO, board, geologists, counsel |

"Solving aggregates management" here means: for every row, an agent can see the state that matters, propose an
action, have it checked against physical law, obligations, authority and evidence, see its consequences in a sealed
simulation that scores it honestly, and explain it to the human who owns the decision — and the system can say,
with arithmetic, how much any of that is known to be worth.

### 1.3 The paradox and its resolution

**The paradox** (question of record). The money is made in a handful of site-level decisions — what slate to make,
what to charge each customer at each delivered point, how to dispatch, which reserves to open — that depend on
quantities that are private at site level: tonnage, capacity, price, customer and cost. Public data constrain mostly
aggregates. No public federal dataset comprehensively and consistently observes site production, effective capacity,
transaction prices, economic reserves and customer demand across the industry. MSHA's yearly production field is coal
production (E726), and USGS imputes nonrespondents from MSHA hours (E735). Selected SEC property disclosures (17 CFR
229.1304 property descriptions and reserve tables, and technical report summaries) observe some material properties
of some issuers. They are a selected subset with their own basis, period and vintage, so they enter only at
property support as `IssuerPropertyDisclosure` and never widen coverage to undisclosed sites (§28, ADJ-E1-23). So a
national twin can match every published total and be wrong at every site, and a gym calibrated on it would teach
agents the twin, not the industry.

FACT: the paradox bites, quantitatively. Sources of the four points, in order:
`planning/brenner/analyses/B5_wedge_data_premortem.md:67@a597fdf`,
`planning/brenner/analyses/X6_cod3_on_B6.md:105@a597fdf`,
`planning/brenner/analyses/B4_markets_pricing_logistics.md:24@a597fdf`,
`planning/brenner/analyses/X6_cod3_on_B6.md:30@a597fdf`.

- The 2025 Pennsylvania publication gives permit-linked annual output and work hours. In B5's grouped sample,
  limestone/dolomite productivity spans 6.0–41.0 st per reported work-hour p10–p90 (6.8×, n = 123) and S&G
  spans 3.8–28.6 st per reported work-hour (7.5×, n = 113). ADJ-X2-2 limits these to weak conditional priors.
- Two worlds with identical public totals and hours can require opposite rail-yard decisions (H-B6-A, KILL).
- Two demand curves that fit the same public history turn the same +$0.50/st price change into +$36.57 or
  −$133.92 per modelled 100 st of opportunities (H-B4-C, KILL for fitting local elasticity from public aggregates).
- For 51 of 284 selected positive PA permit rows linked to MSHA in 29 counties (34.04 % of candidate tons), held-
  county WAPE was 40.09 % with hours, 64.61 % flat and 40.90 % using the fixed national prior conditional on PA
  short tons (B6 §3.3, X6). This retrospective diagnostic supports considering hours as a scenario input.

**The resolution** has four parts, and the rest of the plan implements them.

1. **Bound, don't point-identify.** The public twin carries admissible sets, not best guesses: every quantity is a
   claim at its own support (site, county, metro, state, nation) with an evidence class; state fit never promotes a
   site claim (INV-P10, §28–§31). A directional real-world claim requires a certified bound beyond the registered
   materiality margin across admitted worlds at a common observed cut. Otherwise report `Indeterminate` with the
   deciding evidence. *Why:* public-equivalent worlds can imply opposite feasible actions.
2. **Let the gym vary what the public cannot see.** Sealed worlds draw site tonnage, capacity, costs, customers and
   rival behaviour from a misspecification family conditioned on the public bounds. A policy is credited only if it
   wins across the family against strong baselines, under sealed truth it cannot read (§32). Agents therefore learn
   policies robust to what is unknown, not the twin's point guesses. *Why:* varying unseen inputs exposes policy
   rankings that depend on a single calibration.
3. **Give the operator its own evidence, and let it improve that operator's twin.** Inside one company, site data
   are not private: tickets, belt scales, surveys, lab tests, quotes and costs are the operator's own. The own-site
   lane (B4 interface 3) runs on those, read-only, with explicit flip margins, and refuses where its own evidence is
   missing (§17, §21, §24).
   - An admitted tenant-local `TwinCalibration` purpose fits that tenant's restricted simulator to its authorized
     evidence. Fitted state is a restricted derivative and never reaches another tenant, the public twin or a public
     benchmark (§24.5, ADJ-E1-22, FP-1).
   - Each update reports which decisions became better supported and which did not.
   *Why:* scoped operator measurements can resolve site decisions the public aggregate leaves open, and a public-only
   simulator cannot learn the site it is asked to run.
4. **Act under "Indeterminate" with a policy, not a number.** When the answer is unknown, the DecisionCard shows the
   compatible worlds, the regret of each action across them, the cheapest observation that would separate them and
   the permitted fallback (ADJ-X3-2). A quarry manager can still quote this afternoon — from a policy that is honest
   about what it does not know. *Why:* a feasible fallback preserves the decision window while evidence is gathered.
5. **Measure improvement by design, not by display.** Every evaluation names its `EvaluationDesign`: a simulator
   paired contrast, an observational concordance, an operator-run randomized trial or a qualified quasi-experiment
   (§24.8, §32, ADJ-E1-31).
   - A read-only correlation never passes a causal gate.
   - An operator-run study records assignment, adherence, interference and carryover. People implement every
     treatment; the software still has no actuator (NONGOAL-1).
   - A completed, scoped study can qualify its narrow effect while a broad skill claim stays `Pending` (FP-2).
   *Why:* the claim that an agent improved a real operation is the product's most valuable output and its most
   easily faked one.

### 1.4 What the system is

| Component | What it does | Home |
|---|---|---|
| Bottom-up simulator | deposit → blast → plant slates → stockpiles → quality → load-out → haul → market → books, conserved on dry mass and water, on six clocks | Part III |
| National and metro twin | one public evidence spine (MSHA, USGS, state files, DOT approvals, SEC filings, federal networks) with a national roll-up view and a qualified metro network view (DFW first) | Part IV |
| Gym | sealed worlds, frozen policies, paired confirmation against baselines, planted exploits, terminal marks, a registered real-world forecast tape | Part V §32 |
| Agent-operable operating layer | one envelope over Sim, Replay, Shadow and Reality; mandates and admission; robot-first CLI, MCP projection, read views | Part V §33–§34 |
| Operator learning and study lane | tenant-private twin calibration, operator-run studies with causal receipts, evidence procurement as a planned activity (FP-1, FP-2, FP-4) | Part III §24, §27 |
| Joint design and capital synthesis | product slates designed against downstream functional cost, plant topology, operating schedule, logistics and the capital portfolio, searched together on one cash ledger (FP-3, FP-5, FP-7) | Part III §§16, 18, 22, 26 |
| Decision cockpit | human views over the same admitted query layer as the agent, from the first site workflow (FP-8) | Part V §34 |
| Substrate | asupersync `=0.7.0` and the franken suite consumed for real; FrankenSim lifted and expanded through an aggregates materials pack; franken_accounting as the book of record out of process | Part VI |

### 1.5 What it refuses to be

It is not a controller of real equipment, scales, dispatch, quoting, banking, filings or securities systems (no
actuator exists in any build, INV-P3); not a source of legal, tax, engineering, appraisal or investment advice; not
a competitor-intelligence tool (INV-P8; an own transaction's admitted clean room is not competitor intelligence,
ADJ-E1-24); not a map that looks complete; not a benchmark whose scores grant authority (a score confers zero
side-effect authority, ADJ-P-4); and not a system that avoids mistakes by refusing every profitable feasible action
(GATE-GYM-07 fails such a policy).

## 2. Where the money is

### 2.1 What one ton earns

FACT (public company disclosures; metric basis named): Vulcan Materials' FY2025 aggregates **cash gross profit was
$11.33 per ton** (FY2023 $9.46); in Q3 2026 its aggregates gross profit was $9.46/ton and cash gross profit
$11.95/ton — two different series (E022, Verification Ledger). Martin Marietta's Q3 2026 **reported** aggregates ASP
was $22.41/ton (−3.6 % year on year) and its **organic** ASP $23.48/ton (+1.0 %) (E018). Reported vs organic, gross
vs cash gross, shipped vs produced, and FOB vs delivered are different measurands; the plan never mixes them (§9).

DERIVATION (synthetic FA-1 planning case; audited C062–C063, C046). At 2.0 Mst of annual shipments, an assumed
freight-adjusted ASP of $22.00/st less an assumed cash cost of $10.50/st gives **$11.50/st and $23.0M/yr** of cash
gross profit. Vulcan's FY2025 pair is $21.98 and $10.65 (C059), so the case is plausible for a hard-rock site but is
not any site's figure. A sustaining pre-tax free-cash-flow band of $6.50–$8.50/st ($13–$17M/yr) needs its own bridge
through SG&A, sustaining capex and working capital (C063). At 10 % nominal and year-end flows, $1/st of recurring
annual cash is worth $6.14 / $8.51 / $9.43 per annual st over 10 / 20 / 30 years. A one-time $1/st release is worth
$1/st at release (C046). In this flat year-end fixture the multipliers are 6.14×, 8.51× and 9.43×, respectively.

### 2.2 The levers, ranged

DESIGN. These are scenario sensitivities, not forecasts. Each states its basis and carries the audited claim and
its status. Scale: a synthetic FA-1 site (2.0 Mst shipped per year) and an illustrative large producer (225 Mst).

| Lever | Clock | Conditional sensitivity, on its stated basis | Anchor (audit status) |
|---|---|---|---|
| Capital allocation and M&A | Year+ | $0.15–$0.70/st site capex = $0.30–$1.40M/yr; $0.40–$3.00/st = $90–$675M/yr at 225 Mst | C027 (partial) |
| Pricing realisation | Day/Year | $0.30–$2.20/st = $0.6–$4.4M/yr (site), $67.5–$495M/yr (225 Mst), **before** volume, mix or cost response; a $1.10/st increase on $22 breaks even at 6.1–8.8 % volume loss (at $5–$10.65/st marginal cost, fixed spend and mix unchanged) | C028 (hypothesis), C040 (verified) |
| Product mix and fines | Hour/Week | 2–8 points of feed moved across a $7–$18/st net spread = $0.14–$1.44 per feed st | C029 (partial) |
| Plant yield and availability | Hour/Week | $1.60–$3.50M/yr when plant-limited; $0.30–$0.80M/yr when market-limited (site) | C030 (partial) |
| Rail/water reach | Quarter/Year | zero for a truck-only site with no terminal option; $67.5–$360M/yr at 225 Mst if $2–$8/st on 15–20 % of shipments | C031 (partial) |
| Stripping and reserve sequencing | Quarter/Year | scenario stresses only; Vulcan's FY2025 capitalised production stripping ≈ $0.55 per shipped st | C032 (hypothesis), C061 |
| Haul and freight | Day/Quarter | $0.37–$0.93 per affected delivered st for 2–5 saved one-way miles, before producer capture | C033 (partial) |
| Dispatch and load-out queue | Event/Hour | B4 fixture: 7,200 truck-h/yr × $50/$71.57/$120 per truck-h = $360,000/$515,304/$864,000 gross per year; producer cash depends on capture | C035, C045, C067, ADJ-X4-4 |
| Maintenance and wear (direct) | Week/Quarter | $0.10–$0.65/st on an assumed $2.00–$3.50/st pool = $0.20–$1.30M/yr (site) | C034 (assumed scenario only; empirical range [U]) |
| Working capital | Week/Month | a 10–25 % NWC cut = $0.68–$1.78 per annual st once, or $0.06–$0.16/st/yr financing equivalent at 9 % | C036 (verified) |
| Energy | Hour/Day | $0.03–$0.25/st controllable = $0.06–$0.50M/yr (site; exact input corners $0.032–$0.264/st) | C037 (partial) |

Rules that bind the plan. Overlapping gains (yield, mix, wear, availability, haul) are evaluated jointly on one
shipment and cost basis, never added. Which of pricing, mix and plant yield is worth most at a particular site is an
open question until a common cash horizon and constraint regime are fixed (C065). The plan never ranks levers from one
truck-hour rate or one binding regime; it states the regime in which a ranking holds (C038).

### 2.3 The value–measurability inversion

DERIVATION (audited C049–C053, C058): **the levers worth the most are the ones a real-world read-only shadow can
measure least.** Horizons are nominal fixed-n power under each claim's stated assumptions. The registered design
decides the real horizon (ADJ-P-7).

| Lever | Sealed gym | Real-world shadow (read-only exports) | Horizon to nominal power, under stated assumptions |
|---|---|---|---|
| Dispatch and load-out | high | high for minutes; cash depends on capture | planning sensitivity until a study design is qualified: 13 or 49 whole shipping days at 250 loads/day and ICC .05 or .20 (ceilings of 12.80 and 48.36, §41.3; C049, partial) |
| Energy intensity | high | high (meters, fuel tickets) | 106–288 shipping days, ≈ 0.4–1.2 site-years (C050, verified) |
| Working capital and stock | high | high for counts and AR/AP; stock bias needs independent metrology | registered per design (§17) |
| Product mix and fines | high | medium (counterfactual settings need trials) | registered per design (§16) |
| Rare major outages | high | low | ≈ 58 site-years per arm to see a 30 % reduction at 2 events per site-year (C053, partial) |
| Pricing (annual lists) | medium–high | low for an annual-list elasticity; narrower estimands (a billing correction, an authorized randomized quote treatment) are admitted per design | 8.3–32.8 years across 40 markets for the elasticity claim; longer at one site (C051, verified). A documentary billing correction needs no elasticity |
| Reserves, greenfield yards, M&A | low–medium | not resolvable in a 2–3-year shadow | outcome lags of 3–15+ years (C052, verified; C058) |

Three design consequences follow and recur throughout the plan.

1. **The gym is the only laboratory for slow levers, under declared assumptions.** It carries reserve, stock,
   maintenance and obligation state to the end of every episode. Franchise terminal marks stay DecisionCard context
   until the registered flip and sensitivity rules qualify them for scoring (ADJ-X3-5, KILL-FRANCHISE-1). Otherwise
   it would reward liquidation dressed as skill (§32).
2. **Real-world claims are admitted per estimand, starting with fast physical levers.** Minutes per load, kWh/st
   and survey bias each need a registered cut, comparator and information threshold at one site (§24, §33; C057,
   C064).
   - No general real-world claim about pricing, reserve or capital *skill* is admitted on the plan's horizon
     (ADJ-P-6 as narrowed by ADJ-E1-31; KILL-PROG-INVERSION).
   - A narrow estimand enters through an `EstimandAdmission` (§24.8). It names the intervention, authority, unit,
     horizon, assignment, interference model, counterfactual and reachable information target. Examples: recovery
     of underbilled contract fuel charges on documentary and settlement evidence, or an authorized randomized
     approved-quote treatment.
   - Read-only Shadow stays observational.
   *Why:* fast physical endpoints can reach registered support within a plausible Shadow window. The fixed-design
   power calculations above bound broad lever claims, not every estimand that touches price or capital.
3. **The north-star metrics are layered, not a single score**: (a) hard-requirement breaches (must be zero), (b)
   consolidated cash on the true basis, (c) terminal value at NRV with reserves and obligations, (d) regret against
   the baseline slate across the misspecification family, (e) for real lanes, calibration and proper scores on
   registered forecasts. They are reported separately and never summed into one number (§11, §32).
   *Why:* cash and forecast accuracy cannot compensate for a breached obligation.

### 2.4 What the money says about the first build

The wedge (§6) exercises the site levers that are both material and measurable in the sealed gym: product mix and
fines (slate LP), plant availability (campaign), dispatch and load-out (queue), inventory and reconciliation
(Tally), and haul and delivered-cost catchment (reach). Pricing enters at M2 as bounds and abstention, never as a
fitted elasticity (H-B4-D2). Capital, reserves and M&A enter at M3–M4 as DecisionCards with flip margins before any
scored season (ADJ-X3-5). The same wedge also carries the operational loop the later programs need:
- reclaimable stock;
- realizable campaign sequences;
- pending assays and conditional promises;
- driver duty state;
- collections and quality incidents (§§17–22, GATE-GYM-07).
*Why:* paired operating results are easier to verify than prices or terminal marks.

## 3. Program bets with falsifiers

Each bet is a load-bearing assumption the program could be wrong about. Each has a falsifier and a pre-named
fallback, armed by a kill in §42.

| Bet | Statement | Falsifier (kills or narrows it) | Fallback |
|---|---|---|---|
| BET-1 | A sealed gym over admitted misspecification families can rank aggregates policies honestly where a shadow cannot (§2.3) | a failed per-case GATE-GYM-03 stage, or a material rank reversal in a supported family member (KILL-GYM-SEAL, KILL-GYM-FAM) | withhold the affected promotion; scoped discovery, or a DecisionCard carrying the reversing witness |
| BET-2 | Support-typed material parcels with joint T0 slates suffice for site decisions on their envelope; higher fidelity is promoted only on a supported flip (B2) | a held feasibility or rank reversal missed by T0, a failed budget or coverage stage, or manufactured mass (§§16–17, INV-P9) | KILL-PLANT-PROMOTE keeps T0 slates and H-B2-D feasible sets; the unsupported action is refused and the distinguishing evidence is priced |
| BET-3 | Public data bound metro balances and qualified reach tightly enough to be decision-useful for some DFW questions (B6, downgraded) | GATE-TWIN-DEC-01 errors, too few actionable cards against its registered floor, or an information shortfall (§31.8) | StructuralMetroWorkbench under KILL-TWIN-4; the empirical claim stays `Pending` while its design remains reachable |
| BET-4 | Consuming asupersync `=0.7.0` for real (one `Cx`, LabRuntime determinism) is cheaper than a home-grown runtime (B1) | INT-AS-001 fails after one fix cycle (KILL-SUB-RUNTIME) | std daemon fallback, recorded as absent integration |
| BET-5 | Lawful aggregates packs in FrankenSim's own formats expand matdb usefully and can be fed upstream (B1, ADJ-X1-1) | GATE-MATDB-01 parity failure, or KILL-QUAL-UPSTREAM (§18) | withhold incompatible packs and use eligible typed local cards; a qualified local pack stays local if the feeder is declined |
| BET-6 | A fresh agent can run the wedge from `fquarry robot-docs` alone (B7, IW-24) | GATE-ROBOT-01 at M1 or GATE-AGENT-01 at M2 fails after one bounded surface revision (KILL-SURF-ERGO) | disable an escaping route immediately; narrow the verb set and add guided tours after the repair |
| BET-7 | A tenant will grant read-only exports for a first physical Shadow claim within the plan horizon (B5 MVC-2) | no grant by M3 (KILL-FIELD-1) | qualified Sim/Replay results and the public workbench keep their existing evidence ceilings; tenant-dependent claims are withheld |
| BET-8 | A pinned franken_accounting subprocess (`fa --json`) supports receipt-backed book status (B8) | a GATE-FA-01 posting or protocol failure, or missing book-admission evidence (§39) | KILL-FA-BRIDGE: the signed outbox, scoped reads and `NotBookedInFA` workpapers; no "posted" status |
| BET-9 | Tenant-private calibration narrows decision support selectively and correctly on held operating periods, without fitted state leaving its compartment (FP-1, ADJ-E1-22) | the GATE-FIELD-01 M2 pair fails (the richer twin is not narrower and correct on the held period, or it claims an unmeasured mechanism), or any fitted derivative reaches another compartment (KILL-PROG-FIELD-CAL) | the twin stays on public priors; tenant evidence enters only as scoped own-site receipts (§24) |
| BET-10 | Operator-run studies under a frozen `CausalStudySpec` can qualify a narrow operational effect within the plan horizon (FP-2, ADJ-E1-31) | GATE-STUDY-01 M2 fails to recover the planted effect or to expose planted confounding, or no prospective study reaches its information target by M4 (KILL-PROG-STUDY) | simulator contrasts and observational concordance only; every real-world effect claim stays `Pending` |
| BET-11 | Searching product slate, plant topology, logistics and the capital portfolio jointly, on one cash ledger and shared scenario paths, changes decisions that independent rankings get wrong (FP-3, FP-5, ADJ-E1-34) | on the admitted M4 portfolio panel, joint search never changes the chosen action beyond the materiality margin, or it cannot return a feasible incumbent and bound inside the decision deadline (KILL-PROG-PORTFOLIO) | independent DecisionCards with registered pairwise interaction flags; joint search stays a research lane |

## 4. Readers, users and worked journeys

### 4.1 Users

| User | Kind | What they need | Where they act |
|---|---|---|---|
| Plant, sales, dispatch, maintenance, geology, EHS, controller and executive agents | AI agent desks | state, verbs, refusals with fixes, consequences, scores | Sim (effects), Shadow (drafts), Reality (public analysis) |
| Quarry manager, plant superintendent, dispatcher, sales manager | human operator | explanations, flip margins, what the agent may not do | reviews DecisionCards; owns every real action |
| Geologist and qualified person | human expert | reserve bridge with denominators; no disclosure claims | reviews reserve and permit cards |
| Controller and CFO | human finance | book-of-record receipts, reconciliation, eliminations | FA bridge, close status |
| Executive, board | human owner | capital and M&A comparisons with evidence that would flip them | DecisionCards, PlanOfRecord |
| Evaluator, auditor, regulator, researcher | human/agent verifier | offline verification of receipts, seals, forecasts | `fquarry-verify` |

### 4.2 Worked journeys (DESIGN; verbs are defined in their home sections)

- **J1 — A fresh agent runs the wedge.** It reads `fquarry robot-docs tour` and
  `fquarry gym tasks --world sim --json`. In a discovery world it runs
  `fquarry gym discover --task <id> --fixture <id>`, then checks its candidate with
  `fquarry gym policy check --artifact <ref> --task <id>`. It obtains the public confirmation design with
  `fquarry gym confirm plan --task <id>`, prepares the typed request, and submits it with
  `fquarry gym confirm submit --request <ref>`. It polls `fquarry gym confirm status --request <id>` and reads the
  released receipt with `fquarry gym confirm receipt --request <id>`: paired regret against the baseline slate, the
  hard-requirement record and the α spent. It never sees a confirmation seed (§32).
- **J2 — A plant agent compares a crusher regime.** In Sim,
  `fquarry plant evaluate-slate --regime <id> --feed-parcel <id> --tier t0 --json` returns the joint slate (products,
  fines, rejects, tph, energy) for one regime on one feed parcel. The campaign LP is a separate verb:
  `fquarry campaign plan --site <id> --horizon <windows> --price-deck <id> --cut <digest> --json` returns the plan
  and its active constraints with one-sided duals in $/h and $/dry st (§16, App. D.4). Before reserving a load it
  checks eligibility with
  `fquarry quality evaluate-use --lot <id> --spec <id> --ship-at <time> --cut <digest> --json`. An invalid approval
  refuses release (FQUARRY-REF-870, exit 3). A missing in-scope measurement leaves eligibility indeterminate
  (FQUARRY-REF-871, exit 4) (§18).
- **J3 — A commercial agent investigates a price change.** In the admitted scope,
  `fquarry market compare-actions --baseline <id> --candidate <id> --as-of <time> --explain --json` returns
  feasibility, the delivered-cost floor, the eligible alternatives and their ceiling, and an above-floor change as
  bounds with an `Indeterminate` sign and the observation that would resolve it (H-B4-D2). A private rival signal is
  refused with FQUARRY-REF-701 (exit 7).
- **J4 — A controller reconciles a stockpile.**
  `fquarry inventory reconcile --site <id> --window <from>..<to> --alpha 0.01 --json` combines tickets, belt scale and
  a drone survey on dry mass and water. It reports the reconciled quantities, measurement covariance, power and rank,
  and leaves an unidentified split as a persisted conflict instead of a plug (§17).
- **J5 — A twin user asks who can serve a DFW concrete job.**
  `fquarry twin coverage --metro DFW --product <id> --use <id> --as-of <date> --known-at <instant>` returns candidate
  coverage with relation labels, as-of approvals, scoped route and eligibility evidence per leg, an outside/unknown
  bucket, and no false certification (§30).
- **J6 — An executive compares a rail yard with a greenfield quarry.**
  `fquarry capital compare --set <ref> --as-of <cut> --explain` returns a DecisionCard: the dated incremental external
  cash of each alternative and of the safe fallback, the regret across compatible worlds, and the evidence that would
  change the action (§26, §27).

- **J7 — An operator's evidence improves its own twin (FP-1).** After a moisture campaign is admitted under the
  tenant's `TwinCalibration` purpose, the controller agent requests a calibration update in the tenant compartment
  (§24.5) with `fquarry field calibrate --grant <ref> --as-of <cut>`. The receipt lists the decisions whose support
  narrowed: payload and dry-ton estimates. It also lists the ones that did not: demand elasticity stays unidentified.
  Every fitted parameter carries the restricted-derivative predicate of its training evidence (§38.4). The same
  request aimed at another tenant or a public recipient refuses with FQUARRY-REF-460 (exit 7).
- **J8 — A dispatcher's appointment policy is studied, not assumed (FP-2).** The study agent builds the eligible
  opportunity roster and proposes a switchback design, with the unit chosen for loader interference and carryover.
  It freezes assignment and analysis in a `CausalStudySpec` with `fquarry study register --spec <path> --as-of
  <cut>`, and `fquarry study explain --spec <ref> --as-of <cut>` shows what the design can and cannot identify
  (§24.8). People implement each assigned day, and the
  collector records adherence and overrides. The `CausalEvidenceCard` reports intention-to-treat at its supported
  scope and supplies a separate adoption estimate only when the registered design identifies it.
- **J9 — An executive sees a portfolio, not a list (FP-5).** A capital comparison over a crusher upgrade, a screening
  and surge-storage change, a water-treatment project and a terminal lease evaluates all of them on one external cash
  ledger and shared scenario paths (§26). The card shows that the cheaper screening change dominates the crusher, and
  that the terminal is valuable only with the source renewal (`fquarry capital portfolio --graph <ref> --as-of <cut>
  --explain`). A timeout returns the feasible incumbent and its bound. Before committing, `fquarry evidence design
  --case <ref> --budget <usd> --as-of <cut>` names the evidence purchase that could change the choice (FP-4, §27).

A complete envelope (schema `fquarry.envelope.v1`) carries the verb, world, as-of basis, data, claims with evidence
class, refusal with a fix, `next_actions`, receipts and the no-claim flags hard-wired to `false` (§12, §34).

## 5. Goals, non-goals, anti-goals

| ID | Goal | Measured by |
|---|---|---|
| GOAL-1 | An evidence-honest bottom-up simulation of an aggregates company, site to consolidated books, conserved on dry mass and water | KA-AGG battery, conservation invariants, §36 gates |
| GOAL-2 | A gym that scores agent policies without being gamed, across a misspecification family | GATE-SEAL-01, PX battery, confirmation receipts |
| GOAL-3 | A national and metro twin whose every claim stays at its evidence support | twin gates §41; no false certification |
| GOAL-4 | An agent surface a fresh agent can use from robot-docs alone, with typed refusals | GATE-ROBOT-01 at M1, GATE-AGENT-01 at M2 |
| GOAL-5 | Real consumption of asupersync and the franken suite, and a FrankenSim/matdb expansion for aggregates | INT-AS-001, GATE-MATDB-01 |
| GOAL-6 | A public-data lane with mirrors, licence tiers and confidentiality enforced | GATE-DATA-01/02 |
| GOAL-7 | A read-only path to shadow real companies, with registered physical claims first | MVC-2, KILL-FIELD-1 |
| GOAL-8 | Accounting and tax through franken_accounting as a scoped book of record, with workpapers otherwise | GATE-FA-01, GATE-ACCT-01/02/03 and the §39.7 admission |
| GOAL-9 | A private operator twin that learns from that operator's authorized evidence, and a study platform that measures real operational improvement | GATE-FIELD-01, GATE-STUDY-01 (FP-1, FP-2) |
| GOAL-10 | Joint design of products, plant topology, operating schedule, logistics and the capital portfolio against downstream functional cost and one cash ledger | GATE-QUAL-02, GATE-CAP-03, GATE-PLANT-04, GATE-DEC-02 (FP-3, FP-4, FP-5, FP-7) |
| GOAL-11 | Capability reported as jobs a person and a fresh agent can complete, with useful completion scored beside error rates | the §6.6 milestone report; GATE-GYM-07; GATE-SURF-03 (FP-8) |

| ID | Non-goal (out of scope on this plan's horizon) |
|---|---|
| NONGOAL-1 | Writing to any real plant, scale, fleet, dispatch, quoting, banking, filing or securities system |
| NONGOAL-2 | Legal, tax, engineering, appraisal or investment advice to any real party |
| NONGOAL-3 | Collecting or using non-public competitor information outside an admitted transaction clean room (`DealCleanRoom`, §26; disabled until OPEN-CAP-4) |
| NONGOAL-4 | Operating Canadian assets (Canada is a data lane and a cross-border supply source only) |
| NONGOAL-5 | Industrial sand, frac sand, dimension stone, cement and lime operations, except as competing demand for stone |
| NONGOAL-6 | Reserve or resource disclosure, qualified-person sign-off, or geotechnical sign-off |
| NONGOAL-7 | A complete national map; coverage is claimed per support with its denominator |
| NONGOAL-8 | Lines-of-code budgets (scope is controlled by milestone allowlists and kills, L2, L16) |

| ID | Anti-goal (the system must make these impossible or loudly refused) |
|---|---|
| ANTI-1 | Claiming an agent manages aggregates better from a score it could game |
| ANTI-2 | Presenting a point-estimate site quantity from public data as a fact |
| ANTI-3 | Joint pricing or real rival tracking, and shared adaptive markets in the operator benchmark (§32.5) |
| ANTI-4 | Stand-in data counted toward a real gate (L4) |
| ANTI-5 | Process records that overstate status (L5, L11, L13) |
| ANTI-6 | Safety bought by refusal: a policy that avoids every error by declining every profitable feasible action (GATE-GYM-07 fails it) |
| ANTI-7 | A fitted tenant parameter, embedding or seed reaching another tenant, the public twin or a public benchmark (ADJ-E1-22) |

## 6. Flagships and the wedge

### 6.1 Flagships (concrete acceptance tasks for every subsystem)

| Flagship | Scope | Decisions it must support | First full milestone |
|---|---|---|---|
| FA-1 metro-fringe hard-rock quarry | one truck-served limestone or granite quarry, ≈ 1–3 Mst/yr, three-stage plant, manufactured-sand path, rivals within 15–40 mi, DOT-approved sources, scale house, contract haulers, 20-year reserve, pending expansion permit | settings and campaigns, mix, stockpiles, quotes and increases within commercial bounds, dispatch, maintenance, stripping, permit constraints. The wet manufactured-sand recipe is admitted only with its own water and fines closure (§16) | M2 acceptance target |
| FA-2 regional network with a rail yard | several sources plus a rail-served yard into a deficit metro 100–200 mi away; unit trains, yard inventory, catchment boundary, internal transfers to owned ready-mix and asphalt | network sourcing, yard inventory, rail terms, internal legs through simulated settlement and elimination; book status follows §39 at M4 | M2 acceptance target |
| FA-3 sand-and-gravel wash plant | glacial or alluvial pit, variable gradation, wash water, fines ponds, reclamation, seasonal northern operation | wash settings, pond headroom, seasonal stock build, concrete-sand qualification | M3 |
| FA-4 aggregates company | multi-region company with M&A, permitting, capital allocation, financing, vertical integration, accounting and tax, S-K 1300, competition-law constraints | capital and deal comparisons, consolidated books, delegated authority | M4 |
| FA-5 metro market twin | a frozen DFW candidate roster, with eligible, unresolved and omitted coverage disclosed; demand cells, qualified reach, multimodal lanes, balance and bounds | who can serve what at admitted support, where the balance binds, which observation would resolve a decision | tabular M2, spatial M3, each contingent on its gates |

Promotion to a flagship milestone is evidence-contingent, not date-guaranteed (ADJ-X2-6): each flagship enters
through a typed acceptance receipt and stays `pending` while its gates are unmet.
*Why:* a successful component fixture can coexist with an unqualified integrated workflow.

### 6.2 The wedge (ADR-WEDGE-01, amended by ADJ-X2-1, ADJ-X2-2, ADJ-P-12)

DESIGN. A dual track, locked to ≤ 12 main crates through M1 (§36):

- **Track 1 — `Analog-Limestone-01`.** A synthetic, explicitly labelled, publicly parameterised limestone micro-quarry
  with four SKUs (premium DOT coarse, intermediate stone, manufactured sand, base/screenings), specified as a joint
  plant / labour / dispatch envelope (plant hours, staffing, payload) rather than from a labour-productivity ratio.
  The dispatch fixture declares the weighed wet payload, tare and moisture, and computes dry tons separately: 25 wet
  st at 6 % moisture on a wet basis is 23.5 dry st (§20.3). Public metrology (TxDOT rock-test catalogues with program
  scope, PA/VA/OK permit-level output and explosives, federal haul and fuel costs, merger-case market geometry)
  supplies **weak conditional priors**, never calibrated site truth. Its exit at M1 is **one frozen, signed end-to-end
  trace**: Tally reconciliation → T0 slate LP → feasible load reservation → dispatch fulfilment → receipt →
  independent verifier, through the sealer process identity with a live `Cx` call site. Dispatch and Campaign seasons
  first; Commercial at M2. DESIGN: the receipt link is the §33.4 `DecisionReceipt` of the fulfilment occurrence.
  *Why:* it is the record of an admitted occurrence, while a §32 evaluation receipt reports results under a request
  (§27.4).
- **Track 2 — `MVC-0` evidence and clock spine, from week 1.** A non-agent mirror of a thin priority list of at-risk
  public datasets with `live`, `archived-substitute` and `unavailable` status and schema/retrieval receipts, behind
  licence tiers T1–T4 and statutory confidentiality checks on joint releases; a non-circular structural bench
  (VA/PA/OK state outputs held out from MSHA-derived inputs); and a day-1 registered forecast tape on monitor lanes
  (ADJ-P-6).

Why this wedge. It exercises the levers that are material and gym-measurable (§2.4), it closes every seam that later
work depends on (custody → slate → reservation → receipt → verifier → books) before breadth is added, it refuses
the mining failure of building off-wedge crates before M0 closed (L1), and its second track starts the clocks that
cannot be bought back later (mirrors of decaying endpoints; prospective forecasts registered before resolution).

### 6.3 Milestones at a glance (detail in §45)

| Milestone | Month | Exit in one line |
|---|---|---|
| M0 | 3 | epistemic core, sealer under its own OS user, KA-AGG battery, week-1 mirror, forecast tape live, stable-toolchain and runtime-admission witnesses |
| M1 | 6 | the wedge trace end to end; admitted Dispatch and Campaign scope or verified reconciliation and assurance; Tally, CAL, NULL, PX (0/59 per applicable case), BL, ROBOT gates |
| M2 | 12 | exits: M2 world and proof, read-only field isolation, every admitted MCP and DecisionCard route; capability targets with their own receipts: FA-1, FA-2, tabular FA-5 (DFW), Commercial pricing bounds, MCP parity, T1 promotions |
| M3 | 18 | exits: added obligation packs, TUI routes; capability targets: FA-3 wash plant, spatial FA-5, and the physical shadow claim and two-period close if a tenant grant exists |
| M4 | 24 | exits: capital and M&A DecisionCards and delegated authority at qualified company or desk scope; FA-4 requires the company receipt. Capability: receipt-backed FA book admission, else `NotBookedInFA` workpapers |

Flagship programs (§6.4) ride on these milestones as capability stages. M0–M1 carry the five vertical slices and
the cockpit v0 views (FP-8). M2 carries the synthetic-tenant calibration pair (FP-1), simulated study recovery
(FP-2), evidence portfolios (FP-4) and the first admitted episodes of the integrated season. M3 carries the real
tenant calibration and prospective study if a grant exists, the synthetic downstream panel (FP-3), the model-in-loop
protocol (FP-6) and all twelve season episodes. M4 carries portfolio and topology synthesis (FP-5), circular
materials (FP-7), model-in-loop confirmation and the fictional multi-firm research lane.

### 6.4 Flagship programs FP-1…FP-8 (ADJ-E1-49)

DESIGN. The archetypes FA-1…FA-5 say *where* the system must work. The flagship programs say *what new capability*
it must demonstrate across those archetypes. Each program enters through its own typed acceptance receipt. It stays
`Pending` while its gates are unmet, and its acceptance fixture is fixed before the work starts. None is presented as
an already-demonstrated return.

| Program | Capability | Acceptance (fixed in advance) | Gate and first milestone | Home |
|---|---|---|---|---|
| FP-1 private operator twin | tenant-local `TwinCalibration` connects tickets, plant measurements, work windows, assays, maintenance, contract terms and collections to the physical and economic parameters they inform. Support, bias, equipment change, missingness and revisions stay visible. Calibration, model selection and prospective evaluation are separate roles | two otherwise identical private twins get different authorized measurement histories. The richer one supports a narrower, correct decision on a held operating period and stays uncertain on an unmeasured mechanism. No fitted state appears in another tenant, the public twin or a benchmark. A grant expiry runs the defined artifact lifecycle | GATE-FIELD-01: M2 capability (synthetic tenant), M3 capability (real tenant, OPEN-PROG-2 and OPEN-DATA-6) | §§24.5, 24.8 |
| FP-2 operator-run studies | eligible opportunity roster, proposed and frozen design, recorded human implementation, adherence, overrides, spillovers and lag. Intention-to-treat is kept apart from the effect of adoption. Null and adverse findings are preserved. Quasi-experiments qualify only under their own assumptions | recover a planted simulated effect; expose confounding in a selected-adoption example; handle noncompliance and carryover per the frozen design; then one prospective operator study at its actual support | GATE-STUDY-01: M2 capability (simulated), M3 capability (prospective, tenant-gated) | §24.8 |
| FP-3 downstream functional performance | grading, shape, texture, fines character and absorption evaluated against the receiving mix's supported performance and total functional cost. Customer value, producer capture and resource use are reported separately; there is no universal willingness-to-pay model | a held panel holds three cases: a cheaper-per-ton aggregate that loses on functional cost; a fines-rich option that wins under a qualified formulation; a packing improvement that fails on workability or durability. The recommendation survives blend evidence and company cash | GATE-QUAL-02: M3 capability (synthetic panel), M4 capability (authorized local data) | §18 |
| FP-4 evidence procurement | the measurement operation itself is planned: sampling support, preparation loss, lab queue, method precision, turnaround, staff, cost and inconclusive results. Portfolios are chosen against the decisions they can still change, under the registered `EvidenceValueCriterion` | under a fixed budget the planner chooses support, assay and timing. It picks the joint campaign in a shared-bias case, declines a costly test that cannot change a feasible action, and reproduces KA-AGG-26 plus a case where no world is eliminated yet expected regret falls | GATE-DEC-02: M2 capability | §27.4 |
| FP-5 process topology with capital portfolio | prescalping, recirculation, shaping, surge storage, dry classification, washing, filters, stockpile access, conveyors and pump redundancy are searched with terminal, rail, source-renewal, permit and construction choices. Each configuration gets a realizable mode sequence, a qualified product vector and its cash trajectory. Small enumerated families come first, with a retained feasible incumbent | four cases: a larger crusher dominated by a cheaper screening and storage change; water treatment unlocking a qualified slate; a terminal and a source investment valuable only jointly; independent NPV ranking choosing the wrong portfolio | GATE-CAP-03: M4 capability | §16, §26 |
| FP-6 model-in-the-loop confirmation | an `InferencePolicyArtifact` binds the requested model, observed service fingerprint, prompts, context construction, memory, tools, sampling and budget. A broker serves only admitted observations. Latency and cost are charged to the decision's deadline | an online reasoning agent, the compiled policy and strong specialist baselines on the same offered opportunities and matched budgets. Lifetime claim-family spending holds. Hidden-world canaries never appear in a prompt or tool result (PX-AGG-25). An endpoint change creates a new policy version | GATE-GYM-08: M3 capability (protocol, canaries), M4 capability (confirmation) | §32–§33 |
| FP-7 circular materials enterprise | inbound custody, accepted composition, contamination testing, sorting, metal recovery, rejects, disposal, processing, water, requalification and outbound demand. Gate fees, purchases, disposal charges and sales are separate economic events | three cases: an attractive inbound load that loses money after supported contamination, reject and disposal; a cleaner stream that earns gate revenue and qualified margin; a downstream incident traced back through mixed recovered lots with the original custody record kept | GATE-PLANT-04: M4 capability | §§16–18 |
| FP-8 decision cockpit | human views on the same admitted query layer as the agent: flows, reclaimable piles, holds, offered demand, calendar, binding bottleneck, cash exposure and alternatives. Each recommendation shows the assumption or observation that could change it and that evidence's cost and lead time. Distinctions are never collapsed into green/red. Versioned exchange contracts pass a parcel to sibling projects | a manager and a fresh agent independently complete the same job, inspect its evidence, revise one supported assumption and name the change in feasible actions and cash. Views meet their `ServiceObjective` at the decision deadline and show stale cuts. A cross-project parcel transfer conserves quantities, lineage and economic-effect identity | GATE-SURF-03: M1 capability (read-only v0 inside `fquarry-cli`), M2 capability (cards), M3 capability (TUI) | §34 |

*Why:* the three capabilities that make the system worth running are a twin that learns the operator's own site, a
measured operational improvement, and the joint design of products, plant, logistics and capital. Each needs an
acceptance task that a component fixture cannot pass by itself.

**The integrated acceptance season (GATE-GYM-07; §32).** Twelve synthetic episodes force the interfaces to work
together:
1. opening state with buried qualified stock;
2. a production mode change at a water limit;
3. one common storm;
4. a future lot awaiting assay against reserved capacity;
5. a queue that consumes the driver's duty window;
6. belt and moisture bias that look like a loss;
7. a coupled package with one line below standalone cost;
8. a short-pay across related debtors;
9. a revised upstream test on shipped blended lots;
10. complementary water and expansion projects on a shared demand pool;
11. a rare null regime with a policy digest change;
12. a lost commit acknowledgement with full storage and a restore.

Every key refusal path has a matching positive episode: a representative sample resolves a hold; a proper
future-capacity promise is feasible; a qualified bundle creates value; an approved estimate revision is supported; a
lawful evidence grant improves a private twin. Useful decision completion is scored beside invalid-action and
unsupported-claim rates. A policy that refuses every profitable feasible action fails the season (ANTI-6).

### 6.5 Vertical slices and the operator data-access program (ADJ-E1-47)

DESIGN. The end-state and its gates are unchanged. From M0 the work is organized around executable slices that stay
green on every verification-runner build. They do not wait for every crate to mature.

| Slice | Path | First run | Stage |
|---|---|---|---|
| INT-SLICE-001 | one mirrored public source record → parsed dialect → typed claim at its support, with evidence class and receipt | M0 | capability |
| INT-SLICE-002 | one parcel → plant slate → custody lot → load reservation → ticket → invoice event → cash on the FA outbox | M0 (fixture plant), M1 (wedge plant) | capability |
| INT-SLICE-003 | one corrected scale ticket → custody correction → reconciliation → invoice adjustment → cash, original kept | M0 | capability |
| INT-SLICE-004 | one decision → DecisionCard with a witnessed counterexample world → priced evidence request | M0 (static card), M1 (live) | capability |
| INT-SLICE-005 | one sealed paired trial → receipt → independent verification | M0 (sealed fixture), M1 (wedge) | capability |

The **operator data-access program** starts at M0 under OPEN-PROG-2. It does not wait for a grant. It produces:
- export examples for tickets, scale, plant historian, lab, maintenance, quotes and AR;
- the join-key map;
- a source-quality and timing checklist;
- the authorized-use and grant template;
- the proposed user workflow;
- the first measurable decision.
Its partner milestone is a named prospective partner's review of that package by M2. The fail-closed default is that
the synthetic gym and Replay continue unchanged. The owner makes every outward contact (WP-31).
*Why:* a partner is not needed for synthetic progress. Early contact shows whether the private lane's inputs,
workflow and value proposition are realistic before M3 depends on them.

### 6.6 Delivered capability, reported every milestone

Every milestone report (§45.2) states:
- the domain job that a person and a fresh agent can each complete from the shipped surface;
- supported decision coverage;
- the material unresolved inputs;
- runtime and inference cost;
- the physical, economic or empirical guarantee actually earned;
- which archetype (FA-n) and program (FP-n) acceptance receipts were issued.
A milestone can close administratively without an optional capability. Its name then says which flagship was
accepted. Crate caps stay GATE-SCOPE-01 ceilings: they are revisable architectural budgets, amended through the
spine, never a measure of whether a result is correct. Every new feature adds a decision, an observation that can
change a decision, or a verified capability.
*Why:* package counts and gate receipts are evidence for a capability, not the capability itself (lesson L1).

## 7. What was learned from franken_mining and franken_forestry

franken_mining is the worked example of this pattern for an extractive industry; franken_forestry is the most recent
sibling. Their lessons are binding rules here (R1 §2.4; mining plan FP:547–560 for L1–L10; L11–L20 from the
mining repository as it stands).

| Lesson | What happened in mining | Rule in FrankenAggregates |
|---|---|---|
| L1 bind work to the wedge | 59 crates planned before code; off-wedge crates built while M0 was open | milestone-locked crate and verb allowlists (`registries/scope.toml`, GATE-SCOPE-01) |
| L2 drop nominal budgets | 17 budget amendments, then a standing owner waiver | no LOC registry; each crate row carries reason, milestone, kill_if |
| L3 consume for real | asupersync only transitive; zero `asupersync::` call sites in `fmine-*` at its pin | INT-AS-001 witness: a normal command reaches `Cx`, exactly one durable event through retry (ADJ-X1-3) |
| L4 no stand-in data | a stand-in workbook and silent fallback | typed lanes `Synthetic/Public/Tenant`; synthetic never counts toward a real gate; a missing input exits 5, and a missing or mismatched registered CAS artifact refuses FQUARRY-REF-267 (exit 8) |
| L5 process records must represent the evidence | 87 beads closed in 12 s with one reason; an integration PASS with no external crate | `PassSelfVerified` ≠ `Pass`; a bead closes only by citing the verifier receipt id |
| L6 keep history out of the plan | long audit appendices | current design only; history in `planning/` |
| L7 issuer-neutral public lane | lane built around one issuer | lanes per measurand family across issuers, with M&A membership rules (Arcosa into CRH, E021) |
| L8 do gate arithmetic up front | power added after the gates | every gate row carries n_req, MDE, ρ, tail and projected date (`power_register.toml`) |
| L9 generate tables from registries | refusals generated; verbs and flags not | verbs, refusals, flags, action classes, seasons, exploits, baselines all generated |
| L10 check names | id collisions; an unrelated crates.io `fastmcp` | name-registry check on the verification runner; `fquarry-` checked on crates.io (OPEN-NAME-1, spine §S1) |
| L11 delivery indexes go stale | docs contradicted the lockfile | status generated from gate records; the verification runner refuses hand-written status prose |
| L12 coverage without power | a calibration gate passed with a dead detector | every calibration gate has coverage, detection power and a dead-detector negative control |
| L13 self-verified PASS | integration PASS without CI | independent re-run required for `Pass` |
| L14 string-literal invariants | no-claim flags as string literals at five sites | ZST flags; lint bans the names as literals outside the generated module |
| L15 typed in the plan, stringly in code | `UuTerm`, `metric_key` | contract types first (here `UncertaintySpecRef`, §8); the verification runner matches plan code blocks against code |
| L16 budgets the owner rejects | budget amendments | scope by allowlist and kills, not LOC |
| L17 suite version skew | asupersync 0.5 / 0.6 / 0.7 across siblings | one pin per closure; off-pin through a subprocess; closures created on demand (ADJ-P-3) |
| L18 tooling outgrows product | xtask grew to 22 % of the codebase | xtask commands are in the allowlist with kill criteria |
| L19 tests that run on stand-ins | a public-lane parser with almost no tests | every public parser has a known-answer test on real CAS-pinned bytes |
| L20 monitor latency | ≈ 26 months median to alarm at 80 % → 58 % coverage | real-lane drift alarms advertise their projected time-to-alarm; no faster detection is promised |

Two lessons are new with this program. **L21 — catalogue identity is not material identity.** The same producer and
material code carries different test values in TxDOT's concrete and bituminous catalogues (57/65 shared keys differ on
LA abrasion, 54/65 on the absorption-type index) because programs, tables and methods differ (ADJ-X1-2); every card
carries its program scope. **L22 — a numerically exact solver can be wrong at its boundary.** Reusing a steady
grinding-circuit solver for a Whiten crusher model dropped 21.34–28.28 % of fixture feed because the adapter omitted
fresh-feed bypass, while the kernel matched a dense oracle within 2.85e−14 tph (ADJ-X1-6). Test every reuse at the
adapter boundary with a conservation oracle.

```PART-REGISTERS
BET-1 | sealed gym over a misspecification family ranks policies honestly where a shadow cannot | §3
BET-2 | support-typed parcels with joint slates suffice at T0; promotion only on a supported flip | §3
BET-3 | public data bound metro balances and qualified reach tightly enough for some decisions | §3
BET-4 | real asupersync =0.7.0 consumption is cheaper than a home-grown runtime | §3
BET-5 | an aggregates materials pack in FrankenSim formats expands matdb and can be fed upstream | §3
BET-6 | a fresh agent can run the wedge from robot-docs alone | §3
BET-7 | a tenant grants read-only exports for a first physical shadow claim within the horizon | §3
BET-8 | franken_accounting via fa --json subprocess is a workable book of record | §3
BET-9 | tenant-private calibration narrows decision support selectively without leaking fitted state | §3
BET-10 | operator-run studies can qualify a narrow operational effect within the horizon | §3
BET-11 | joint search over slate, topology, logistics and capital changes decisions independent rankings get wrong | §3
GOAL-1 | evidence-honest bottom-up simulation, site to consolidated books | §5
GOAL-2 | gym that scores policies without being gamed | §5
GOAL-3 | twin claims stay at their evidence support | §5
GOAL-4 | agent surface usable from robot-docs alone | §5
GOAL-5 | real suite consumption and FrankenSim/matdb expansion | §5
GOAL-6 | public-data lane with mirrors, tiers and confidentiality | §5
GOAL-7 | read-only shadow path with physical claims first | §5
GOAL-8 | accounting and tax through franken_accounting | §5
GOAL-9 | private operator twin that learns from its evidence, and a study platform for real improvement | §5
GOAL-10 | joint design of products, plant, schedule, logistics and capital on one cash ledger | §5
GOAL-11 | capability reported as completed jobs, with useful completion scored beside error rates | §5
NONGOAL-1 | no writes to any real operational, financial, filing or securities system | §5
NONGOAL-2 | no legal, tax, engineering, appraisal or investment advice | §5
NONGOAL-3 | no non-public competitor information outside an admitted transaction clean room | §5
NONGOAL-4 | Canada is a data lane and cross-border supply source only | §5
NONGOAL-5 | industrial/frac sand, dimension stone, cement and lime operations out of scope | §5
NONGOAL-6 | no reserve disclosure, QP or geotechnical sign-off | §5
NONGOAL-7 | no complete national map claim | §5
NONGOAL-8 | no LOC budgets | §5
ANTI-1 | no improvement claim from a gameable score | §5
ANTI-2 | no public point-estimate site quantity presented as fact | §5
ANTI-3 | no joint pricing or real rival tracking, and no adaptive rivals in the operator benchmark | §5
ANTI-4 | no stand-in data toward a real gate | §5
ANTI-5 | no overstating process records | §5
ANTI-6 | no safety bought by refusing every profitable feasible action | §5
ANTI-7 | no fitted tenant derivative in another tenant, the public twin or a public benchmark | §5
ADR-WEDGE-01 | dual-track wedge: Analog-Limestone-01 trace + MVC-0 evidence and clock spine | §6.2
FP-1 | private operator twin: tenant-local TwinCalibration with selective, compartmented improvement | §6.4
FP-2 | operator-run studies with frozen CausalStudySpec and CausalEvidenceCard | §6.4
FP-3 | products designed against downstream functional performance and cost | §6.4
FP-4 | evidence procurement and measurement design as a planned operating activity | §6.4
FP-5 | process topology, operating schedule and capital portfolio synthesized together | §6.4
FP-6 | model-in-the-loop agent confirmation under sealed observations and budgets | §6.4
FP-7 | circular materials enterprise from inbound feed to qualified use | §6.4
FP-8 | decision cockpit and versioned cross-project exchange contracts | §6.4
INT-SLICE-001 | source record to typed claim, every build from M0 | §6.5
INT-SLICE-002 | parcel through slate, custody, ticket and invoice to cash | §6.5
INT-SLICE-003 | corrected ticket through custody, reconciliation and invoice adjustment to cash | §6.5
INT-SLICE-004 | decision to DecisionCard with counterexample and priced evidence request | §6.5
INT-SLICE-005 | one sealed paired policy trial through independent verification | §6.5
```
