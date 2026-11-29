# MOR Case — FrankenAggregates

Run `20261128T193000Z`. Evidence cutoff: 2026-11-28 19:30 UTC. Built by the lead agent from (i) its own reading of the
owner's documents and the model projects (E001–E040) and (ii) the 960 evidence rows of the nine read-only research
reports in `planning/research/` (R1–R8, all written 2026-11-28), extracted mechanically by
`planning/tools/extract_evidence.py` into `planning/research/evidence_rows_all.tsv` and renumbered here.

This is a neutral case file. It records what was observed and what is unknown; it does not argue for an architecture.
Design proposals made inside the research reports (rows labelled DESIGN or TARGET that are not derivations) are kept
out of this file; they live in the reports themselves and are inputs to the design passes, not evidence.

Every E### points to an inspectable artifact (`path:line`, paths relative to `~/projects/` unless absolute), a
re-fetched external source (URL plus access date), a transparent derivation, or an attributable owner fact.

**Kinds.**

| Kind | Meaning | Trust |
|---|---|---|
| OWNER | The owner's own words or documents | Authoritative for intent and values, not for facts about the world |
| ARTIFACT | Lead-agent reading of a local file or repository at a stated commit | Checked by the lead |
| EXECUTION | A command the lead ran, with its output | Checked by the lead |
| REPORT | A claim in an owner-supplied generated research document (DR1, DR2), not independently verified | Context, not proof |
| DIGEST-ART | A research agent's row with a local code or document anchor (`path:line @ commit`) | Agent-checked, not yet re-checked |
| DIGEST-EXT | A research agent's row with a URL fetched 2026-11-28; `†` marks rows the agent checked on the primary source | Agent-checked, not yet re-checked |
| EXTERNAL-UNVERIFIED | Cited but not checked against the primary source (FACT[U] in the reports) | Context, not proof |
| DERIVATION | Arithmetic from other rows, inputs stated | As good as its inputs |
| UNTESTED | A testable proposition a report raised, with its test; not evidence for anything | Question |
| OPEN | A stated unknown | Question |

Re-verification status of DIGEST rows is recorded in the section **Verification Ledger**, which an independent auditor
fills before any design pass treats a DIGEST row as load-bearing.

Short names. `DR1` = `franken_aggregates/deep-research-results-chatgpt.md`; `DR2` =
`franken_aggregates/deep-research-results-chatgpt-jeprompt.md`; `DRP` = `franken_aggregates/deep_research_prompt.md`;
`MP` = `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`; `FP` =
`franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`; `R1`…`R8` = `franken_aggregates/planning/research/R*.md`.

Sibling commits read (read-only):

| Repo | Commit (evidence pin) | Date | HEAD at cutoff, if moved |
|---|---|---|---|
| frankensim | `1db0c11699` | 2026-11-28 | unchanged |
| franken_mining | `f3134cb2` | 2026-11-28 | `366fec60ca` (2026-11-28) |
| franken_accounting | `455fd0fd` | 2026-11-28 | `a9b50b3e81` (2026-11-28) |
| asupersync | `22b64e628` | 2026-11-27 | unchanged |
| franken_networkx | `16d42659c` | 2026-11-26 | unchanged |
| frankenscipy | `f16c708bc` | 2026-11-28 | unchanged |
| frankensqlite | `17176dfe4` | 2026-11-28 | unchanged |
| frankentui | `0cfce8dd` | 2026-11-28 | unchanged |
| fastmcp_rust | `83e91863` | 2026-11-22 | unchanged |
| franken_drone_geometry_reconstruction | `db45703` | 2026-10-26 | unchanged |
| franken_forestry, franken_railroads, franken_chemistry, franken_oil_refining, franken_pipelines | not git repositories | working tree 2026-11-28 | — |

## Decision Contract

- **Primary question.** What architecture, scope boundaries, consumption posture toward asupersync, the franken suite,
  FrankenSim (including its materials database) and franken_accounting, public-data strategy and build order should
  FrankenAggregates adopt so that it delivers (a) a bottom-up simulation of the U.S. construction-aggregates system —
  geology and reserves, permitting, extraction, drill and blast, crushing, screening and washing, product quality and
  specification, inventory, load-out and dispatch, truck, rail and water logistics, delivered-price local markets,
  customers, vertical integration, capital and M&A, accounting and tax — up to a national and metro-scale digital twin
  built from free public data; and (b) a "gym" in which AI agents manage aggregates assets and whole aggregates
  companies end to end, with performance measured honestly, which can later shadow real companies read-only?
- **Decision owner.** The project owner (E001). The plan proposes; the owner ratifies. Changes to sibling repositories
  belong to those repositories' maintainers and their AGENTS.md rules (E010).
- **Horizon.** Program: a 24–36-month build. The costliest-to-reverse choices fall in the first quarter: the claim and
  ledger schemas, the physical-site spine and entity resolution, the product and plant-state representation, the
  gym's unit of work and its sealing boundary, the consumption posture, and public names (crate prefix, verbs,
  refusal codes). Domain: decisions resolve on clocks from minutes (dispatch, load-out) to decades (reserves,
  greenfields, acquisitions).
- **Scope.** Architecture; geology, reserves and deposit-quality representation; extraction and plant; quality and
  specification; inventory and reconciliation; load-out, dispatch and freight; markets, pricing and customers; the
  national and metro twin; capital, M&A and permitting; workforce, safety and environment; accounting and tax bridge;
  the gym; the agent surface; FrankenSim and matdb extension; public-data lane; verification; build order.
- **Exclusions.** Writing implementation code now; legal, tax, appraisal, engineering or investment advice to real
  parties; trading; any write path to real plant, scale-house, fleet or dispatch control systems; any action on real
  accounts; any use of non-public competitor information; editing sibling repositories.
- **Success criterion.** A plan a fresh agent can implement without asking the owner what something means; load-
  bearing choices grounded in cited evidence; explicit no-claim boundaries; falsifiable gates and kill criteria with
  their arithmetic stated up front; a build order whose first milestone closes one trusted end-to-end loop.
- **Loss function (most costly first).**
  1. A gym or benchmark that agents can exploit, producing false claims that an agent manages aggregates assets better.
  2. Predictive or descriptive authority claimed beyond the evidence — site tonnage, capacity, prices, reserves and
     demand are largely unobserved at site level (E-rows in Part G) — or numbers laundered from assumed to measured
     (for example a model fitted on MSHA hours "validated" against USGS figures that were imputed from the same hours).
  3. Breadth that never closes one trusted end-to-end loop (the model project's M0 state, Part A).
  4. Substrate or dependency choices that force a rewrite (an unconverged asupersync version split, Part E).
  5. Legal exposure: competition-law risk from pricing features (coordination, signalling, use of competitor data),
     licence or confidentiality violations in the data lane (ODbL, all-rights-reserved state reports, statutory
     confidentiality), and the licence rider on suite crates (Part E).
  6. Duplicating FrankenSim or suite capability instead of extending it.
  7. Missing the real upside: yield and availability, product-mix and pricing discipline, dispatch and haul cost,
     reserve life, logistics reach, and capital allocation.
- **Changeability.** Crate boundaries and the wedge are cheap to change in months 0–3. Persisted formats (claim, ledger,
  content-addressed store), the site-ID scheme, public verb names and refusal codes become costly once agents,
  fixtures and data joins depend on them.

## Project Identity and Non-Negotiables

- `~/projects/franken_aggregates` holds four owner-supplied domain documents (DRP, its short form, DR1, DR2) and this
  planning tree; there is no code, Cargo workspace, README or git repository (E005).
- Owner-stated requirements (E001): a complete bottom-up simulation system and "gym" for doing and studying all
  aspects of aggregates management, to make the most productive use and money from aggregates assets over the long
  term; the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire aggregates
  companies and assets/equipment end to end autonomously; built on asupersync and the franken suite; leverage and
  expand FrankenSim and its materials database; franken_mining as the worked example; an optional simulation of the
  entire U.S. aggregates system (major quarries, distances to markets); U.S. scope; free government and regulator data
  for the U.S. and Canada.
- Conventions every sibling plan inherits (Part A): memory-safe Rust; dependencies limited to the owner's Franken
  projects plus a short allowlist; determinism classes; explicit budgets; provenance-complete ledgers; agent-first
  typed interfaces with structured refusals; a CONTRACT.md per crate.

## Deployment and Use Context

- Primary users: AI agents (E001); humans who authorize, audit and own outcomes — plant and quarry managers, sales and
  dispatch, geologists and engineers, controllers and tax staff, executives and boards, investors, regulators
  (MSHA, state mining and environmental agencies, DOT materials bureaus, competition authorities) (DRP §1–§30).
- Reference environment: one developer workstation (macOS) shared with many concurrent agent sessions; heavy build
  load; no confirmed GPU budget (E030–E034).
- Real-world contact is read-only: public data, and later shadowing a cooperating company's exports (DRP §27; E001).

## Header Evidence (lead agent)

| ID | Kind | Statement | Anchor |
|---|---|---|---|
| E001 | OWNER | The owner asked for COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md: a complete bottom-up simulation system and gym for all aspects of aggregates management "to make the most productive use and money over the long term of these assets"; "the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire aggregates companies and assets/equipment end to end autonomously"; built on asupersync and the franken suite; "really leverage and expand on frankensim and frankensim's existing elaborate materials database"; franken_mining as "a very good worked example"; "we could literally simulate the entire aggregates system across the US, all the major quarries and so forth, how far each is to important markets"; restrict attention to U.S. regions; use /planning-workflow, /idea-wizard, /modes-of-reasoning-project-analysis and /brennerbot-with-ntm only after studying the model projects; read the deep research documents; think about free U.S. and Canadian government and regulator data. | session request, 2026-11-28 |
| E002 | OWNER | The owner's research brief has 30 sections covering industry structure, geology, permitting, extraction, plant, quality, inventory, logistics, markets, pricing, customers, M&A, finance, ESG, safety, technology and AI, and explicitly asks for data traps and AI opportunity sequencing. | DRP (50,146 B) |
| E003 | REPORT | DR1 is a 62,865-byte generated research report dated research 2026-11-25 with a facility-DB schema sketch, a seven-layer reserve bridge, an inventory-reconciliation identity, twelve worked scenarios and an AI opportunity matrix; its 2026 facts are unverified. | DR1 |
| E004 | REPORT | DR2 is a 58,994-byte generated research report answering the owner's short prompt; it ranks AI levers and contains Q3-2026 public-company figures. | DR2 |
| E005 | ARTIFACT | `~/projects/franken_aggregates` contains only DRP, its short form, DR1, DR2 and `planning/`; no code, Cargo workspace, README or `.git`. | `ls -la` 2026-11-28 14:22 local |
| E006 | ARTIFACT | The model project's plan is 811 KB, 9,496 lines, with Parts 0–VI and appendices A–K; it defines evidence labels FACT/DESIGN/HYPOTHESIS/TARGET/OPEN, a seven-condition definition of "implemented", a universal Claim, typed absence classes, a forecast ledger, a three-gap plan certificate, DecisionCards, four always-false flags, read-only connectors and a robot-first CLI. | MP (read lines 1–515, 8456–8735) |
| E007 | ARTIFACT | franken_forestry's plan (1.17 MB) is the newest sibling built from the same template and adds a gym: sealed worlds over a misspecification family, frozen PolicyArtifacts scored via ConfirmationRequests, paired common random numbers, alpha spending α_i = α/[i(i+1)], planted exploits, a real-world registered-forecast loop, authority by action class, PlanOfRecord, and lessons L1–L10 from mining. | FP lines 1–110, 308–562 |
| E008 | ARTIFACT | franken_forestry's planning procedure: research R1–R6 → MOR_CASE (294 rows) → Brenner B1–B7 + cross-exams X1–X7 + adjudication → idea wizard 30→5→15 → MOR passes and audits → PLAN_SPINE → plan parts → assembler → review rounds R1–R3 → beads. | `franken_forestry/planning/STATE.md` |
| E009 | ARTIFACT | frankensim `data/matdb/seed-v1` holds 923 entries with per-source provenance; packs compile via `xtask matdb-pack`; mining-motivated guides exist for Bond work index, JK drop-weight, Austin grinding, limestone/sulfate and lime equilibrium. | `frankensim/data/matdb/seed-v1/README.md` @ 1db0c11699 |
| E010 | ARTIFACT | Workspace rules: never delete files without the owner's explicit command; no destructive git or filesystem commands; signal only processes you started; never restart or repair Agent Mail; never touch cass data or `/private/tmp/claude-501`; large scratch on the SSD; cargo only through the rch shim; never disturb other agents' changes. | `~/projects/AGENTS.md`, `~/AGENTS.md` |
| E011 | EXECUTION | At 2026-11-28 19:22 UTC the machine ran tmux sessions for many other projects, including live Brenner or review sessions for franken_chemistry, franken_forestry, franken_oil_refining and franken_pipelines. | `tmux ls` |
| E012 | EXECUTION | Free space at 19:22 UTC: SSD 392 GiB (90% used); system data volume 246 GiB (94% used). | `df -h` |
| E013 | ARTIFACT | franken_forestry's Claude NTM panes were parked on an old account's weekly limit (resets Dec 4); its Codex pane had capacity; its Gemini pane exited on ENOSPC; its SSD filled twice during the run. | `franken_forestry/planning/STATE.md` 2026-11-28 10:50 |
| E014 | EXECUTION | Tools present: ntm 1.38.1, br, bv, codex-cli 0.172.0, gemini, caam; caam reports Claude, Codex and Gemini logged in. | `which`, `ntm --version`, `caam status` |
| E015 | ARTIFACT | Nine research reports (R1 100,165 B; R2 101,533 B; R3 104,222 B; R4 94,093 B; R5 100,659 B; R6a 115,253 B; R6b 128,141 B; R7 118,024 B; R8 111,578 B) were written 2026-11-28 by read-only research agents; several report that the session-wide web-search budget and the concurrent-agent limit truncated their verification (R6a, R6b, R7 front matter). | `planning/research/` |
| E016 | EXECUTION | The nine reports contain 960 evidence rows: 844 FACT, 94 FACT[U], 11 FACT† (primary-source checked), 5 HYPOTHESIS, 4 DESIGN (all derivations), 1 TARGET, 1 OPEN. | `python3 -I planning/tools/extract_evidence.py` |

## Cross-Report Discrepancies (to be resolved, not adjudicated here)

| ID | Discrepancy | Sources |
|---|---|---|
| E017 | Construction sand and gravel 2025 output: 870 Mmt (USGS Mineral Commodity Summaries 2026) vs 923 Mmt (USGS quarterly Mineral Industry Survey, whose dollar values are projections). | R8 §1 finding 1; DR1:7 |
| E018 | Martin Marietta Q3-2026 price: DR2:15 gives $23.48/t; R6a and R8 report $22.41/t reported and $23.48/t organic (like-for-like). | DR2:15; R6a finding 7; R8 |
| E019 | Vulcan Calica (Mexico) dispute status: R6b reports an ICSID award issued 2026-07-27 with a dissent and a Vulcan application for partial annulment on 2026-11-23; R8 reports the tribunal awarded negligible damages and Vulcan filed a new claim in October 2026. Both may be true; the sequence is unverified. | R6b finding 11; R8 finding 12 |
| E020 | DR1's depleting-quarry NPV "≈ $114M" reproduces only if its stated $10M development cost at t = 0 is omitted; with it, R1 and R2 independently compute $104.07M. | DR1:343; R1 finding 10; R2 finding 12 |
| E021 | Arcosa: DR1:23 says CRH closed the acquisition 2026-10-23; DR2:80 lists Arcosa as a standalone platform. R8 confirms the close from CRH's 8-K. | DR1:23; DR2:80; R8 |
| E022 | DR2 uses $9.46/t both for a Q3-2026 gross-profit figure (DR2:15) and a 2023 cash gross profit (DR2:226). | R2 finding 12 |
| E023 | Crushed-stone and sand-and-gravel site counts: USGS ~3,500 quarries and ~6,500 pits (2025) vs MSHA 4,334 crushed-stone and 6,029 sand-and-gravel mine IDs active or intermittent (2026-11-27 build), of which 24% and 49% respectively are portable plants. | R6a findings 1–2; R8 finding 5 |
| E024 | Crate-prefix recommendations differ between reports (R1 `fagg-`; R2 and R5 `fquarry`); this is a naming decision, recorded so it is not lost. | R1, R2, R5 |

## Assumptions That Could Reverse the Answer

- A1. Free public data can identify site-level tonnage well enough for a useful national twin (Parts G, H). If site
  tonnage can only be modelled, the twin's descriptive claims must be capped at the levels where data exist (state,
  region, company).
- A2. Delivered-price spatial competition among qualified sources is the dominant market mechanism for most
  aggregates tonnage (DR1, DR2, Part I). If contract, vertical-integration or bid-letting mechanics dominate in key
  markets, the market model changes.
- A3. The gym can be sealed: agents cannot read truth parameters (Part A shows the model project's seal is a developer
  guard, not a boundary).
- A4. asupersync and the suite converge on one runtime version within the program horizon (Part E).
- A5. The licence rider on suite crates permits evaluating third-party AI agents in a gym (Part E: unresolved).
- A6. Pricing features can be designed without competition-law exposure (no non-public competitor data, no
  signalling); counsel has not reviewed this.

## Pivotal Unknowns

- PU-1. The unit of deposit, plant and product state: how geology, bench quality, blasting, crushing, screening and
  washing produce a co-product slate with specification properties, and at what fidelity a gym can afford.
- PU-2. The gym's unit of work across decision clocks from minutes to decades, and which outcomes can be scored
  honestly in sealed worlds versus against real public data.
- PU-3. Whether and how a national and metro twin can be identified from free data when site tonnage, capacity, price
  and customers are not published, and which validation targets are independent of the calibration data.
- PU-4. The market and pricing model (delivered cost, qualification, capacity, bids, contracts, integration) and the
  competition-law boundary on pricing features.
- PU-5. The consumption posture toward asupersync, the suite, FrankenSim and franken_accounting given version skew,
  maturity and licence terms.
- PU-6. The scope and licence path of a matdb expansion for aggregate test properties.
- PU-7. The wedge and build order: which first loop is closable with real or realistic data within months.
- PU-8. The accounting and tax pack and the FA bridge contract.
- PU-9. Authority: what an agent may do in simulation, shadow and reality, and how accountability decomposes across a
  chain of delegated agents.

## Source Access

- **Owner documents** (OWNER, REPORT): read in full from the project folder (DR1, DR2, DRP); generated reports are
  context, not proof.
- **Sibling repositories** (ARTIFACT, DIGEST-ART): read-only at the evidence pins tabled in the preamble; no builds
  were run for this case; moved HEADs are recorded beside each pin.
- **Executions** (EXECUTION): commands the lead ran locally, with outputs; downloads went to new empty scratch
  directories and were parsed with `python3 -I`, never executed.
- **External sources** (DIGEST-EXT): public U.S. federal, state and Canadian agency pages, SEC filings and court or
  Federal Register records fetched on 2026-11-28; re-fetch outcomes are in the Verification Ledger.
- **Not accessed**: paywalled standards texts (full ASTM and AASHTO methods), paid market datasets, any operator's
  non-public data, and any competitor's non-public information. Claims that would need them are OPEN or [U].

## Evidence Index

Generated by `planning/tools/add_mor_index.py`: 983 evidence IDs, each defined once in the
section named. Full statement, kind and anchor are in that section's table.

- E001 · OWNER · Header
- E002 · OWNER · Header
- E003 · REPORT · Header
- E004 · REPORT · Header
- E005 · ARTIFACT · Header
- E006 · ARTIFACT · Header
- E007 · ARTIFACT · Header
- E008 · ARTIFACT · Header
- E009 · ARTIFACT · Header
- E010 · ARTIFACT · Header
- E011 · EXECUTION · Header
- E012 · EXECUTION · Header
- E013 · ARTIFACT · Header
- E014 · EXECUTION · Header
- E015 · ARTIFACT · Header
- E016 · EXECUTION · Header
- E017 · Construction sand and gravel 2025 output: 870 Mmt (USGS Mineral Commodity Summaries 2026) vs 923 Mmt (USGS quarterly Mineral Industry Survey, whose dollar values are projections). · Discrepancies
- E018 · Martin Marietta Q3-2026 price: DR2:15 gives $23.48/t; R6a and R8 report $22.41/t reported and $23.48/t organic (like-for-like). · Discrepancies
- E019 · Vulcan Calica (Mexico) dispute status: R6b reports an ICSID award issued 2026-07-27 with a dissent and a Vulcan application for partial annulment on 2026-11-23; R8 reports the tribunal awarded negligible damages and Vulcan filed a new claim in October 2026. Both may be true; the sequence is unverified. · Discrepancies
- E020 · DR1's depleting-quarry NPV "≈ $114M" reproduces only if its stated $10M development cost at t = 0 is omitted; with it, R1 and R2 independently compute $104.07M. · Discrepancies
- E021 · Arcosa: DR1:23 says CRH closed the acquisition 2026-10-23; DR2:80 lists Arcosa as a standalone platform. R8 confirms the close from CRH's 8-K. · Discrepancies
- E022 · DR2 uses $9.46/t both for a Q3-2026 gross-profit figure (DR2:15) and a 2023 cash gross profit (DR2:226). · Discrepancies
- E023 · Crushed-stone and sand-and-gravel site counts: USGS ~3,500 quarries and ~6,500 pits (2025) vs MSHA 4,334 crushed-stone and 6,029 sand-and-gravel mine IDs active or intermittent (2026-11-27 build), of which 24% and 49% respectively are portable plants. · Discrepancies
- E024 · Crate-prefix recommendations differ between reports (R1 `fagg-`; R2 and R5 `fquarry`); this is a naming decision, recorded so it is not lost. · Discrepancies
- E101 · DIGEST-ART · Part A
- E102 · DIGEST-ART · Part A
- E103 · DIGEST-ART · Part A
- E104 · DIGEST-ART · Part A
- E105 · DIGEST-ART · Part A
- E106 · DIGEST-ART · Part A
- E107 · DIGEST-ART · Part A
- E108 · DIGEST-ART · Part A
- E109 · DIGEST-ART · Part A
- E110 · DIGEST-ART · Part A
- E111 · DIGEST-ART · Part A
- E112 · DIGEST-ART · Part A
- E113 · DIGEST-ART · Part A
- E114 · DIGEST-ART · Part A
- E115 · DIGEST-ART · Part A
- E116 · DIGEST-ART · Part A
- E117 · DIGEST-ART · Part A
- E118 · DIGEST-ART · Part A
- E119 · DIGEST-ART · Part A
- E120 · DIGEST-ART · Part A
- E121 · DIGEST-ART · Part A
- E122 · DIGEST-ART · Part A
- E123 · DIGEST-ART · Part A
- E124 · DIGEST-ART · Part A
- E125 · DIGEST-ART · Part A
- E126 · DIGEST-ART · Part A
- E127 · DIGEST-ART · Part A
- E128 · DIGEST-ART · Part A
- E129 · DIGEST-ART · Part A
- E130 · DIGEST-ART · Part A
- E131 · DIGEST-ART · Part A
- E132 · DIGEST-ART · Part A
- E133 · DIGEST-ART · Part A
- E134 · DIGEST-ART · Part A
- E135 · DIGEST-ART · Part A
- E136 · DIGEST-ART · Part A
- E137 · DIGEST-ART · Part A
- E138 · DIGEST-ART · Part A
- E139 · DIGEST-ART · Part A
- E140 · DIGEST-ART · Part A
- E141 · DIGEST-ART · Part A
- E142 · DIGEST-ART · Part A
- E143 · DIGEST-ART · Part A
- E144 · DIGEST-ART · Part A
- E145 · DIGEST-ART · Part A
- E146 · DIGEST-ART · Part A
- E147 · DIGEST-ART · Part A
- E148 · DIGEST-ART · Part A
- E149 · DIGEST-ART · Part A
- E150 · DIGEST-ART · Part A
- E151 · DIGEST-ART · Part A
- E152 · DIGEST-ART · Part A
- E153 · DIGEST-ART · Part A
- E154 · DIGEST-ART · Part A
- E155 · DIGEST-ART · Part A
- E156 · DIGEST-ART · Part A
- E157 · DIGEST-ART · Part A
- E158 · DIGEST-ART · Part A
- E159 · DIGEST-ART · Part A
- E160 · DIGEST-ART · Part A
- E161 · DIGEST-ART · Part A
- E162 · DIGEST-ART · Part A
- E163 · DIGEST-ART · Part A
- E164 · DIGEST-ART · Part A
- E165 · DIGEST-ART · Part A
- E166 · DIGEST-ART · Part A
- E167 · DIGEST-ART · Part A
- E168 · DIGEST-ART · Part A
- E169 · DIGEST-ART · Part A
- E170 · DIGEST-ART · Part A
- E171 · DIGEST-ART · Part A
- E172 · DIGEST-ART · Part A
- E173 · DIGEST-ART · Part A
- E174 · DIGEST-ART · Part A
- E175 · DIGEST-ART · Part A
- E176 · DIGEST-ART · Part A
- E177 · DIGEST-ART · Part A
- E178 · DIGEST-ART · Part A
- E179 · DIGEST-ART · Part A
- E180 · DIGEST-ART · Part A
- E181 · DIGEST-ART · Part A
- E182 · DIGEST-ART · Part A
- E183 · DIGEST-ART · Part A
- E184 · DIGEST-ART · Part A
- E185 · DIGEST-ART · Part A
- E186 · DIGEST-ART · Part A
- E187 · DIGEST-ART · Part A
- E188 · DIGEST-ART · Part A
- E189 · DIGEST-ART · Part A
- E190 · EXTERNAL-UNVERIFIED · Part A
- E191 · DIGEST-ART · Part A
- E192 · DIGEST-EXT · Part A
- E193 · DIGEST-EXT · Part A
- E194 · DIGEST-EXT · Part A
- E195 · DIGEST-EXT · Part A
- E196 · DIGEST-ART · Part A
- E197 · EXTERNAL-UNVERIFIED · Part A
- E198 · EXTERNAL-UNVERIFIED · Part A
- E199 · DIGEST-ART · Part A
- E200 · DIGEST-ART · Part A
- E201 · DIGEST-ART · Part B
- E202 · DIGEST-ART · Part B
- E203 · DIGEST-ART · Part B
- E204 · DIGEST-ART · Part B
- E205 · DIGEST-ART · Part B
- E206 · DIGEST-ART · Part B
- E207 · DIGEST-ART · Part B
- E208 · DIGEST-ART · Part B
- E209 · DIGEST-ART · Part B
- E210 · DIGEST-ART · Part B
- E211 · DIGEST-ART · Part B
- E212 · DIGEST-ART · Part B
- E213 · DIGEST-ART · Part B
- E214 · DIGEST-ART · Part B
- E215 · DIGEST-ART · Part B
- E216 · DIGEST-ART · Part B
- E217 · DIGEST-ART · Part B
- E218 · EXTERNAL-UNVERIFIED · Part B
- E219 · DIGEST-ART · Part B
- E220 · DIGEST-ART · Part B
- E221 · DIGEST-ART · Part B
- E222 · DIGEST-ART · Part B
- E223 · DIGEST-ART · Part B
- E224 · DIGEST-ART · Part B
- E225 · DIGEST-ART · Part B
- E226 · DIGEST-ART · Part B
- E227 · DIGEST-ART · Part B
- E228 · DIGEST-ART · Part B
- E229 · EXTERNAL-UNVERIFIED · Part B
- E230 · DIGEST-ART · Part B
- E231 · DIGEST-ART · Part B
- E232 · DIGEST-ART · Part B
- E233 · DIGEST-ART · Part B
- E234 · DIGEST-ART · Part B
- E235 · DIGEST-ART · Part B
- E236 · DIGEST-ART · Part B
- E237 · DIGEST-ART · Part B
- E238 · DIGEST-ART · Part B
- E239 · DIGEST-ART · Part B
- E240 · DIGEST-ART · Part B
- E241 · DIGEST-ART · Part B
- E242 · DIGEST-ART · Part B
- E243 · DIGEST-ART · Part B
- E244 · DIGEST-ART · Part B
- E245 · DIGEST-ART · Part B
- E246 · DIGEST-ART · Part B
- E247 · DIGEST-ART · Part B
- E248 · DIGEST-ART · Part B
- E249 · DIGEST-ART · Part B
- E250 · DIGEST-ART · Part B
- E251 · DIGEST-ART · Part B
- E252 · DIGEST-ART · Part B
- E253 · DIGEST-ART · Part B
- E254 · DIGEST-ART · Part B
- E255 · DIGEST-ART · Part B
- E256 · DIGEST-ART · Part B
- E257 · DIGEST-ART · Part B
- E258 · DIGEST-ART · Part B
- E259 · DIGEST-ART · Part B
- E260 · DIGEST-ART · Part B
- E261 · DIGEST-ART · Part B
- E262 · DIGEST-ART · Part B
- E263 · DIGEST-ART · Part B
- E264 · DIGEST-ART · Part B
- E265 · DIGEST-ART · Part B
- E266 · DIGEST-ART · Part B
- E267 · DIGEST-ART · Part B
- E268 · DIGEST-ART · Part B
- E269 · DIGEST-ART · Part B
- E270 · DIGEST-ART · Part B
- E271 · DIGEST-ART · Part B
- E272 · EXTERNAL-UNVERIFIED · Part B
- E273 · EXTERNAL-UNVERIFIED · Part B
- E274 · EXTERNAL-UNVERIFIED · Part B
- E275 · EXTERNAL-UNVERIFIED · Part B
- E276 · DIGEST-ART · Part B
- E277 · DIGEST-ART · Part B
- E278 · EXTERNAL-UNVERIFIED · Part B
- E279 · EXTERNAL-UNVERIFIED · Part B
- E280 · DIGEST-ART · Part B
- E281 · DIGEST-ART · Part B
- E282 · EXTERNAL-UNVERIFIED · Part B
- E283 · EXTERNAL-UNVERIFIED · Part B
- E284 · DIGEST-ART · Part B
- E285 · DIGEST-ART · Part B
- E286 · EXTERNAL-UNVERIFIED · Part B
- E287 · EXTERNAL-UNVERIFIED · Part B
- E288 · EXTERNAL-UNVERIFIED · Part B
- E289 · EXTERNAL-UNVERIFIED · Part B
- E290 · DIGEST-ART · Part B
- E291 · DIGEST-ART · Part B
- E292 · EXTERNAL-UNVERIFIED · Part B
- E293 · DIGEST-EXT · Part B
- E294 · DIGEST-ART · Part B
- E295 · DIGEST-ART · Part B
- E296 · DIGEST-ART · Part C
- E297 · DIGEST-ART · Part C
- E298 · DIGEST-ART · Part C
- E299 · DIGEST-ART · Part C
- E300 · DIGEST-ART · Part C
- E301 · DIGEST-ART · Part C
- E302 · DIGEST-ART · Part C
- E303 · DIGEST-ART · Part C
- E304 · DIGEST-ART · Part C
- E305 · DIGEST-ART · Part C
- E306 · DIGEST-ART · Part C
- E307 · DIGEST-ART · Part C
- E308 · DIGEST-ART · Part C
- E309 · DIGEST-ART · Part C
- E310 · DIGEST-ART · Part C
- E311 · DIGEST-ART · Part C
- E312 · DIGEST-ART · Part C
- E313 · DIGEST-ART · Part C
- E314 · DIGEST-ART · Part C
- E315 · DIGEST-ART · Part C
- E316 · DIGEST-ART · Part C
- E317 · DIGEST-ART · Part C
- E318 · DIGEST-ART · Part C
- E319 · DIGEST-ART · Part C
- E320 · DIGEST-ART · Part C
- E321 · DIGEST-ART · Part C
- E322 · DIGEST-ART · Part C
- E323 · DIGEST-ART · Part C
- E324 · DIGEST-ART · Part C
- E325 · DIGEST-ART · Part C
- E326 · DIGEST-ART · Part C
- E327 · DIGEST-ART · Part C
- E328 · DIGEST-ART · Part C
- E329 · DIGEST-ART · Part C
- E330 · DIGEST-ART · Part C
- E331 · DIGEST-ART · Part C
- E332 · DIGEST-ART · Part C
- E333 · DIGEST-ART · Part C
- E334 · DIGEST-ART · Part C
- E335 · DIGEST-ART · Part C
- E336 · DIGEST-ART · Part C
- E337 · DIGEST-ART · Part C
- E338 · DIGEST-ART · Part C
- E339 · DIGEST-ART · Part C
- E340 · DIGEST-ART · Part C
- E341 · DIGEST-ART · Part C
- E342 · DIGEST-ART · Part C
- E343 · DIGEST-ART · Part C
- E344 · DIGEST-ART · Part C
- E345 · DIGEST-ART · Part C
- E346 · DIGEST-ART · Part C
- E347 · DIGEST-ART · Part C
- E348 · DIGEST-ART · Part C
- E349 · DIGEST-ART · Part C
- E350 · DIGEST-ART · Part C
- E351 · DIGEST-ART · Part C
- E352 · DIGEST-ART · Part C
- E353 · DIGEST-ART · Part C
- E354 · DIGEST-ART · Part C
- E355 · DIGEST-ART · Part C
- E356 · DIGEST-ART · Part C
- E357 · DIGEST-ART · Part C
- E358 · DIGEST-ART · Part C
- E359 · DIGEST-ART · Part C
- E360 · DIGEST-ART · Part C
- E361 · DIGEST-ART · Part C
- E362 · DIGEST-ART · Part C
- E363 · DIGEST-ART · Part C
- E364 · DIGEST-ART · Part C
- E365 · DIGEST-ART · Part C
- E366 · DIGEST-ART · Part C
- E367 · DIGEST-ART · Part C
- E368 · DIGEST-ART · Part C
- E369 · DIGEST-ART · Part C
- E370 · DIGEST-ART · Part C
- E371 · DIGEST-ART · Part C
- E372 · DIGEST-ART · Part C
- E373 · DIGEST-ART · Part C
- E374 · DIGEST-ART · Part C
- E375 · DIGEST-ART · Part C
- E376 · DIGEST-ART · Part C
- E377 · DIGEST-ART · Part C
- E378 · DIGEST-ART · Part C
- E379 · DIGEST-ART · Part C
- E380 · DIGEST-ART · Part C
- E381 · DIGEST-ART · Part C
- E382 · DIGEST-ART · Part C
- E383 · DIGEST-ART · Part C
- E384 · DIGEST-ART · Part C
- E385 · DIGEST-ART · Part C
- E386 · DIGEST-ART · Part C
- E387 · DIGEST-ART · Part C
- E388 · DIGEST-ART · Part C
- E389 · DIGEST-ART · Part C
- E390 · EXTERNAL-UNVERIFIED · Part C
- E391 · EXTERNAL-UNVERIFIED · Part C
- E392 · EXTERNAL-UNVERIFIED · Part C
- E393 · EXTERNAL-UNVERIFIED · Part C
- E394 · EXTERNAL-UNVERIFIED · Part C
- E395 · EXTERNAL-UNVERIFIED · Part C
- E396 · DIGEST-ART · Part D
- E397 · DIGEST-ART · Part D
- E398 · DIGEST-ART · Part D
- E399 · DIGEST-ART · Part D
- E400 · DIGEST-ART · Part D
- E401 · DIGEST-ART · Part D
- E402 · DIGEST-ART · Part D
- E403 · DIGEST-ART · Part D
- E404 · DIGEST-ART · Part D
- E405 · DIGEST-ART · Part D
- E406 · DIGEST-ART · Part D
- E407 · DIGEST-ART · Part D
- E408 · DIGEST-ART · Part D
- E409 · DIGEST-ART · Part D
- E410 · DIGEST-ART · Part D
- E411 · DIGEST-ART · Part D
- E412 · DIGEST-ART · Part D
- E413 · DIGEST-ART · Part D
- E414 · DIGEST-ART · Part D
- E415 · DIGEST-ART · Part D
- E416 · DIGEST-ART · Part D
- E417 · DIGEST-ART · Part D
- E418 · DIGEST-ART · Part D
- E419 · DIGEST-ART · Part D
- E420 · DIGEST-ART · Part D
- E421 · DIGEST-ART · Part D
- E422 · DIGEST-ART · Part D
- E423 · DIGEST-ART · Part D
- E424 · DIGEST-ART · Part D
- E425 · DIGEST-ART · Part D
- E426 · DIGEST-ART · Part D
- E427 · DIGEST-ART · Part D
- E428 · DIGEST-ART · Part D
- E429 · DIGEST-ART · Part D
- E430 · DIGEST-ART · Part D
- E431 · DIGEST-ART · Part D
- E432 · DIGEST-ART · Part D
- E433 · DIGEST-ART · Part D
- E434 · DIGEST-ART · Part D
- E435 · DIGEST-ART · Part D
- E436 · DIGEST-ART · Part D
- E437 · DIGEST-ART · Part D
- E438 · DIGEST-ART · Part D
- E439 · DIGEST-ART · Part D
- E440 · DIGEST-ART · Part D
- E441 · DIGEST-ART · Part D
- E442 · DIGEST-ART · Part D
- E443 · DIGEST-ART · Part D
- E444 · DIGEST-ART · Part D
- E445 · DIGEST-ART · Part D
- E446 · DIGEST-ART · Part D
- E447 · DIGEST-ART · Part D
- E448 · DIGEST-ART · Part D
- E449 · DIGEST-ART · Part D
- E450 · DIGEST-ART · Part D
- E451 · DIGEST-ART · Part D
- E452 · DIGEST-ART · Part D
- E453 · DIGEST-ART · Part D
- E454 · DIGEST-ART · Part D
- E455 · DIGEST-ART · Part D
- E456 · DIGEST-ART · Part D
- E457 · DIGEST-ART† · Part D
- E458 · DIGEST-ART† · Part D
- E459 · DIGEST-ART† · Part D
- E460 · DIGEST-ART† · Part D
- E461 · DIGEST-ART† · Part D
- E462 · DIGEST-ART† · Part D
- E463 · DIGEST-ART† · Part D
- E464 · DIGEST-ART† · Part D
- E465 · DIGEST-ART† · Part D
- E466 · DIGEST-ART · Part D
- E467 · DIGEST-ART · Part D
- E468 · DIGEST-ART · Part D
- E469 · DIGEST-ART · Part D
- E470 · DIGEST-ART · Part D
- E471 · DIGEST-ART · Part D
- E472 · DIGEST-ART · Part D
- E473 · DIGEST-ART · Part D
- E474 · DIGEST-ART · Part D
- E475 · DIGEST-ART† · Part D
- E476 · DIGEST-ART · Part D
- E477 · DIGEST-ART · Part D
- E478 · DIGEST-ART · Part D
- E479 · DIGEST-ART · Part D
- E480 · DIGEST-ART · Part D
- E481 · DIGEST-ART · Part D
- E482 · DIGEST-ART · Part D
- E483 · DIGEST-ART · Part D
- E484 · DIGEST-ART · Part D
- E485 · DIGEST-ART · Part D
- E486 · DIGEST-ART† · Part D
- E487 · DIGEST-ART · Part D
- E488 · DIGEST-ART · Part D
- E489 · DIGEST-EXT · Part D
- E490 · DIGEST-EXT · Part D
- E491 · DIGEST-ART · Part D
- E492 · DIGEST-ART · Part D
- E493 · EXTERNAL-UNVERIFIED · Part D
- E494 · EXTERNAL-UNVERIFIED · Part D
- E495 · DIGEST-ART · Part D
- E496 · DIGEST-ART · Part E
- E497 · DIGEST-ART · Part E
- E498 · DIGEST-ART · Part E
- E499 · DIGEST-ART · Part E
- E500 · DIGEST-ART · Part E
- E501 · DIGEST-ART · Part E
- E502 · DIGEST-ART · Part E
- E503 · DIGEST-ART · Part E
- E504 · DIGEST-ART · Part E
- E505 · DIGEST-ART · Part E
- E506 · DIGEST-ART · Part E
- E507 · DIGEST-ART · Part E
- E508 · DIGEST-ART · Part E
- E509 · DIGEST-ART · Part E
- E510 · DIGEST-ART · Part E
- E511 · DIGEST-ART · Part E
- E512 · DIGEST-ART · Part E
- E513 · DIGEST-ART · Part E
- E514 · EXTERNAL-UNVERIFIED · Part E
- E515 · EXTERNAL-UNVERIFIED · Part E
- E516 · EXTERNAL-UNVERIFIED · Part E
- E517 · EXTERNAL-UNVERIFIED · Part E
- E518 · DIGEST-ART · Part E
- E519 · DIGEST-ART · Part E
- E520 · DIGEST-ART · Part E
- E521 · DIGEST-ART · Part E
- E522 · DIGEST-ART · Part E
- E523 · DIGEST-ART · Part E
- E524 · EXTERNAL-UNVERIFIED · Part E
- E525 · DIGEST-ART · Part E
- E526 · DIGEST-ART · Part E
- E527 · DIGEST-ART · Part E
- E528 · DIGEST-ART · Part E
- E529 · DIGEST-ART · Part E
- E530 · DIGEST-ART · Part E
- E531 · DIGEST-ART · Part E
- E532 · DIGEST-ART · Part E
- E533 · DIGEST-ART · Part E
- E534 · DIGEST-ART · Part E
- E535 · DIGEST-ART · Part E
- E536 · DIGEST-ART · Part E
- E537 · DIGEST-ART · Part E
- E538 · DIGEST-ART · Part E
- E539 · DIGEST-ART · Part E
- E540 · DIGEST-ART · Part E
- E541 · DIGEST-ART · Part E
- E542 · DIGEST-ART · Part E
- E543 · DIGEST-ART · Part E
- E544 · DIGEST-ART · Part E
- E545 · DIGEST-ART · Part E
- E546 · DIGEST-ART · Part E
- E547 · DIGEST-ART · Part E
- E548 · DIGEST-ART · Part E
- E549 · DIGEST-ART · Part E
- E550 · DIGEST-ART · Part E
- E551 · DIGEST-ART · Part E
- E552 · DIGEST-ART · Part E
- E553 · DIGEST-ART · Part E
- E554 · DIGEST-ART · Part E
- E555 · DIGEST-ART · Part E
- E556 · DIGEST-ART · Part E
- E557 · DIGEST-ART · Part E
- E558 · DIGEST-ART · Part E
- E559 · DIGEST-ART · Part E
- E560 · DIGEST-ART · Part E
- E561 · DIGEST-ART · Part E
- E562 · DIGEST-ART · Part E
- E563 · DIGEST-ART · Part E
- E564 · DIGEST-ART · Part E
- E565 · DIGEST-ART · Part E
- E566 · DIGEST-ART · Part E
- E567 · EXTERNAL-UNVERIFIED · Part E
- E568 · DIGEST-ART · Part E
- E569 · DIGEST-ART · Part E
- E570 · DIGEST-ART · Part E
- E571 · DIGEST-ART · Part E
- E572 · DIGEST-ART · Part E
- E573 · DIGEST-ART · Part E
- E574 · DIGEST-ART · Part E
- E575 · DIGEST-ART · Part E
- E576 · DIGEST-ART · Part E
- E577 · DIGEST-ART · Part E
- E578 · DIGEST-ART · Part E
- E579 · DIGEST-ART · Part E
- E580 · DIGEST-ART · Part E
- E581 · DIGEST-ART · Part E
- E582 · DIGEST-ART · Part E
- E583 · DIGEST-ART · Part E
- E584 · DIGEST-ART · Part E
- E585 · DIGEST-ART · Part E
- E586 · DIGEST-ART · Part E
- E587 · DIGEST-ART · Part E
- E588 · DIGEST-ART · Part E
- E589 · DIGEST-ART · Part E
- E590 · DIGEST-ART · Part E
- E591 · DIGEST-ART · Part E
- E592 · DIGEST-ART · Part E
- E593 · DIGEST-ART · Part E
- E594 · DIGEST-ART · Part E
- E595 · DIGEST-ART · Part E
- E596 · DIGEST-EXT · Part F
- E597 · DIGEST-EXT · Part F
- E598 · DIGEST-EXT · Part F
- E599 · DIGEST-EXT · Part F
- E600 · DIGEST-EXT · Part F
- E601 · DIGEST-EXT · Part F
- E602 · DIGEST-EXT · Part F
- E603 · DIGEST-EXT · Part F
- E604 · DIGEST-ART · Part F
- E605 · DIGEST-EXT · Part F
- E606 · DIGEST-EXT · Part F
- E607 · DIGEST-EXT · Part F
- E608 · DIGEST-EXT · Part F
- E609 · DIGEST-EXT · Part F
- E610 · DIGEST-EXT · Part F
- E611 · EXTERNAL-UNVERIFIED · Part F
- E612 · DIGEST-EXT · Part F
- E613 · DIGEST-EXT · Part F
- E614 · DIGEST-EXT · Part F
- E615 · DIGEST-EXT · Part F
- E616 · EXTERNAL-UNVERIFIED · Part F
- E617 · EXTERNAL-UNVERIFIED · Part F
- E618 · DIGEST-EXT · Part F
- E619 · DIGEST-EXT · Part F
- E620 · DIGEST-EXT · Part F
- E621 · DIGEST-EXT · Part F
- E622 · DIGEST-EXT · Part F
- E623 · DIGEST-EXT · Part F
- E624 · DIGEST-EXT · Part F
- E625 · DIGEST-EXT · Part F
- E626 · DIGEST-EXT · Part F
- E627 · DIGEST-EXT · Part F
- E628 · DIGEST-EXT · Part F
- E629 · DIGEST-EXT · Part F
- E630 · DIGEST-EXT · Part F
- E631 · DIGEST-EXT · Part F
- E632 · DIGEST-EXT · Part F
- E633 · DIGEST-EXT · Part F
- E634 · DIGEST-EXT · Part F
- E635 · DERIVATION · Part F
- E636 · DIGEST-EXT · Part F
- E637 · DIGEST-EXT · Part F
- E638 · EXTERNAL-UNVERIFIED · Part F
- E639 · EXTERNAL-UNVERIFIED · Part F
- E640 · EXTERNAL-UNVERIFIED · Part F
- E641 · EXTERNAL-UNVERIFIED · Part F
- E642 · EXTERNAL-UNVERIFIED · Part F
- E643 · EXTERNAL-UNVERIFIED · Part F
- E644 · EXTERNAL-UNVERIFIED · Part F
- E645 · EXTERNAL-UNVERIFIED · Part F
- E646 · EXTERNAL-UNVERIFIED · Part F
- E647 · EXTERNAL-UNVERIFIED · Part F
- E648 · EXTERNAL-UNVERIFIED · Part F
- E649 · DIGEST-EXT · Part F
- E650 · DIGEST-EXT · Part F
- E651 · DIGEST-EXT · Part F
- E652 · DIGEST-EXT · Part F
- E653 · DIGEST-EXT · Part F
- E654 · DIGEST-EXT · Part F
- E655 · DIGEST-EXT · Part F
- E656 · DERIVATION · Part F
- E657 · DIGEST-EXT · Part F
- E658 · DIGEST-EXT · Part F
- E659 · DIGEST-EXT · Part F
- E660 · DIGEST-EXT · Part F
- E661 · DIGEST-EXT · Part F
- E662 · DIGEST-EXT · Part F
- E663 · DIGEST-EXT · Part F
- E664 · DIGEST-EXT · Part F
- E665 · DIGEST-EXT · Part F
- E666 · DIGEST-EXT · Part F
- E667 · DIGEST-EXT · Part F
- E668 · DIGEST-EXT · Part F
- E669 · DIGEST-EXT · Part F
- E670 · DIGEST-EXT · Part F
- E671 · DIGEST-EXT · Part F
- E672 · DIGEST-EXT · Part F
- E673 · DIGEST-EXT · Part F
- E674 · DIGEST-EXT · Part F
- E675 · DIGEST-EXT · Part F
- E676 · DIGEST-EXT · Part F
- E677 · DIGEST-EXT · Part F
- E678 · DIGEST-EXT · Part F
- E679 · EXTERNAL-UNVERIFIED · Part F
- E680 · DIGEST-EXT · Part F
- E681 · DIGEST-EXT · Part F
- E682 · DIGEST-EXT · Part F
- E683 · DIGEST-EXT · Part F
- E684 · DIGEST-EXT · Part F
- E685 · DIGEST-EXT · Part F
- E686 · DIGEST-EXT · Part F
- E687 · DIGEST-EXT · Part F
- E688 · DIGEST-EXT · Part F
- E689 · EXTERNAL-UNVERIFIED · Part F
- E690 · EXTERNAL-UNVERIFIED · Part F
- E691 · EXTERNAL-UNVERIFIED · Part F
- E692 · EXTERNAL-UNVERIFIED · Part F
- E693 · EXTERNAL-UNVERIFIED · Part F
- E694 · EXTERNAL-UNVERIFIED · Part F
- E695 · EXTERNAL-UNVERIFIED · Part F
- E696 · EXTERNAL-UNVERIFIED · Part F
- E697 · EXTERNAL-UNVERIFIED · Part F
- E698 · DIGEST-EXT · Part F
- E699 · EXTERNAL-UNVERIFIED · Part F
- E700 · EXTERNAL-UNVERIFIED · Part F
- E701 · EXTERNAL-UNVERIFIED · Part F
- E702 · EXTERNAL-UNVERIFIED · Part F
- E703 · EXTERNAL-UNVERIFIED · Part F
- E704 · EXTERNAL-UNVERIFIED · Part F
- E705 · EXTERNAL-UNVERIFIED · Part F
- E706 · EXTERNAL-UNVERIFIED · Part F
- E707 · EXTERNAL-UNVERIFIED · Part F
- E708 · EXTERNAL-UNVERIFIED · Part F
- E709 · DIGEST-EXT · Part F
- E710 · EXTERNAL-UNVERIFIED · Part F
- E711 · EXTERNAL-UNVERIFIED · Part F
- E712 · EXTERNAL-UNVERIFIED · Part F
- E713 · EXTERNAL-UNVERIFIED · Part F
- E714 · EXTERNAL-UNVERIFIED · Part F
- E715 · EXTERNAL-UNVERIFIED · Part F
- E716 · DIGEST-EXT · Part G
- E717 · DIGEST-EXT · Part G
- E718 · DIGEST-EXT · Part G
- E719 · DIGEST-EXT · Part G
- E720 · DIGEST-EXT · Part G
- E721 · DIGEST-EXT · Part G
- E722 · DIGEST-EXT · Part G
- E723 · DIGEST-EXT · Part G
- E724 · DIGEST-EXT · Part G
- E725 · DIGEST-EXT · Part G
- E726 · DIGEST-EXT · Part G
- E727 · DIGEST-EXT · Part G
- E728 · DIGEST-EXT · Part G
- E729 · UNTESTED · Part G
- E730 · UNTESTED · Part G
- E731 · DIGEST-EXT · Part G
- E732 · DIGEST-EXT · Part G
- E733 · DIGEST-EXT · Part G
- E734 · DIGEST-EXT · Part G
- E735 · DIGEST-EXT · Part G
- E736 · DIGEST-EXT · Part G
- E737 · DIGEST-EXT · Part G
- E738 · DIGEST-EXT · Part G
- E739 · DIGEST-EXT · Part G
- E740 · DIGEST-EXT · Part G
- E741 · DIGEST-EXT · Part G
- E742 · DIGEST-EXT · Part G
- E743 · DIGEST-EXT · Part G
- E744 · DIGEST-EXT · Part G
- E745 · DIGEST-EXT · Part G
- E746 · DIGEST-EXT · Part G
- E747 · DIGEST-EXT · Part G
- E748 · DIGEST-EXT · Part G
- E749 · DIGEST-EXT · Part G
- E750 · DIGEST-EXT · Part G
- E751 · DIGEST-EXT · Part G
- E752 · DIGEST-EXT · Part G
- E753 · DIGEST-EXT · Part G
- E754 · DIGEST-EXT · Part G
- E755 · DIGEST-EXT · Part G
- E756 · DIGEST-EXT · Part G
- E757 · DIGEST-EXT · Part G
- E758 · DIGEST-EXT · Part G
- E759 · DIGEST-EXT · Part G
- E760 · DIGEST-EXT · Part G
- E761 · DIGEST-EXT · Part G
- E762 · DIGEST-EXT · Part G
- E763 · DIGEST-EXT · Part G
- E764 · DIGEST-EXT · Part G
- E765 · DIGEST-EXT · Part G
- E766 · DIGEST-EXT · Part G
- E767 · DIGEST-EXT · Part G
- E768 · DIGEST-EXT · Part G
- E769 · DIGEST-EXT · Part G
- E770 · DIGEST-EXT · Part G
- E771 · DIGEST-EXT · Part G
- E772 · DIGEST-EXT · Part G
- E773 · DIGEST-EXT · Part G
- E774 · DIGEST-EXT · Part G
- E775 · DIGEST-EXT · Part G
- E776 · DIGEST-EXT · Part G
- E777 · DIGEST-EXT · Part G
- E778 · DIGEST-EXT · Part G
- E779 · DIGEST-EXT · Part G
- E780 · DIGEST-EXT · Part G
- E781 · DIGEST-EXT · Part G
- E782 · DIGEST-EXT · Part G
- E783 · DIGEST-EXT · Part G
- E784 · DIGEST-EXT · Part G
- E785 · DIGEST-EXT · Part G
- E786 · DIGEST-EXT · Part G
- E787 · DIGEST-EXT · Part G
- E788 · DIGEST-EXT · Part G
- E789 · DIGEST-EXT · Part G
- E790 · DIGEST-EXT · Part G
- E791 · DIGEST-EXT · Part G
- E792 · DIGEST-EXT · Part G
- E793 · DIGEST-EXT · Part G
- E794 · DIGEST-EXT · Part G
- E795 · DIGEST-EXT · Part G
- E796 · DIGEST-EXT · Part G
- E797 · DIGEST-EXT · Part G
- E798 · DIGEST-EXT · Part G
- E799 · DIGEST-EXT · Part G
- E800 · DIGEST-EXT · Part G
- E801 · DIGEST-EXT · Part G
- E802 · DIGEST-EXT · Part G
- E803 · DIGEST-EXT · Part G
- E804 · DIGEST-EXT · Part G
- E805 · DIGEST-EXT · Part G
- E806 · DIGEST-EXT · Part G
- E807 · DIGEST-EXT · Part G
- E808 · DIGEST-EXT · Part G
- E809 · DIGEST-EXT · Part G
- E810 · DIGEST-EXT · Part G
- E811 · DIGEST-EXT · Part G
- E812 · DIGEST-EXT · Part G
- E813 · DIGEST-EXT · Part G
- E814 · DIGEST-EXT · Part G
- E815 · DIGEST-EXT · Part G
- E816 · DIGEST-EXT · Part G
- E817 · DIGEST-EXT · Part G
- E818 · DIGEST-EXT · Part G
- E819 · DIGEST-EXT · Part G
- E820 · DIGEST-EXT · Part G
- E821 · DIGEST-EXT · Part G
- E822 · DIGEST-EXT · Part G
- E823 · DIGEST-EXT · Part G
- E824 · DIGEST-EXT · Part G
- E825 · DIGEST-EXT · Part G
- E826 · DIGEST-EXT · Part G
- E827 · DIGEST-EXT · Part G
- E828 · DIGEST-EXT · Part G
- E829 · DIGEST-EXT · Part G
- E830 · DIGEST-EXT · Part G
- E831 · DIGEST-EXT · Part G
- E832 · DIGEST-EXT · Part G
- E833 · DIGEST-EXT · Part H
- E834 · DIGEST-EXT · Part H
- E835 · DIGEST-EXT · Part H
- E836 · DIGEST-EXT · Part H
- E837 · DIGEST-EXT · Part H
- E838 · DIGEST-EXT · Part H
- E839 · DIGEST-EXT · Part H
- E840 · DIGEST-EXT · Part H
- E841 · EXTERNAL-UNVERIFIED · Part H
- E842 · DIGEST-EXT · Part H
- E843 · DIGEST-EXT · Part H
- E844 · DIGEST-EXT · Part H
- E845 · EXTERNAL-UNVERIFIED · Part H
- E846 · DIGEST-EXT · Part H
- E847 · DIGEST-EXT · Part H
- E848 · DIGEST-EXT · Part H
- E849 · DIGEST-EXT · Part H
- E850 · EXTERNAL-UNVERIFIED · Part H
- E851 · DIGEST-EXT · Part H
- E852 · DIGEST-EXT · Part H
- E853 · EXTERNAL-UNVERIFIED · Part H
- E854 · DIGEST-EXT · Part H
- E855 · DIGEST-EXT · Part H
- E856 · DIGEST-EXT · Part H
- E857 · DIGEST-EXT · Part H
- E858 · DIGEST-EXT · Part H
- E859 · DIGEST-EXT · Part H
- E860 · DIGEST-EXT · Part H
- E861 · DIGEST-EXT · Part H
- E862 · EXTERNAL-UNVERIFIED · Part H
- E863 · DIGEST-EXT · Part H
- E864 · DIGEST-EXT · Part H
- E865 · DIGEST-EXT · Part H
- E866 · DIGEST-EXT · Part H
- E867 · DIGEST-EXT · Part H
- E868 · EXTERNAL-UNVERIFIED · Part H
- E869 · DIGEST-EXT · Part H
- E870 · DIGEST-EXT · Part H
- E871 · DIGEST-EXT · Part H
- E872 · DIGEST-EXT · Part H
- E873 · DIGEST-EXT · Part H
- E874 · DIGEST-EXT · Part H
- E875 · DIGEST-EXT · Part H
- E876 · DIGEST-EXT · Part H
- E877 · EXTERNAL-UNVERIFIED · Part H
- E878 · DIGEST-EXT · Part H
- E879 · DIGEST-EXT · Part H
- E880 · DIGEST-EXT · Part H
- E881 · DIGEST-EXT · Part H
- E882 · DIGEST-EXT · Part H
- E883 · DIGEST-EXT · Part H
- E884 · DIGEST-EXT · Part H
- E885 · DIGEST-EXT · Part H
- E886 · DIGEST-EXT · Part H
- E887 · DIGEST-EXT · Part H
- E888 · DIGEST-EXT · Part H
- E889 · DIGEST-EXT · Part H
- E890 · DIGEST-EXT · Part H
- E891 · DIGEST-EXT · Part H
- E892 · DIGEST-EXT · Part H
- E893 · DIGEST-EXT · Part H
- E894 · DIGEST-EXT · Part H
- E895 · DIGEST-EXT · Part H
- E896 · DIGEST-EXT · Part H
- E897 · DIGEST-EXT · Part H
- E898 · EXTERNAL-UNVERIFIED · Part H
- E899 · EXTERNAL-UNVERIFIED · Part H
- E900 · EXTERNAL-UNVERIFIED · Part H
- E901 · EXTERNAL-UNVERIFIED · Part H
- E902 · EXTERNAL-UNVERIFIED · Part H
- E903 · DIGEST-EXT · Part H
- E904 · EXTERNAL-UNVERIFIED · Part H
- E905 · DIGEST-EXT · Part H
- E906 · DIGEST-EXT · Part H
- E907 · DIGEST-EXT · Part H
- E908 · DIGEST-EXT · Part H
- E909 · DIGEST-EXT · Part H
- E910 · EXTERNAL-UNVERIFIED · Part H
- E911 · DIGEST-EXT · Part H
- E912 · DIGEST-EXT · Part H
- E913 · DIGEST-EXT · Part H
- E914 · DIGEST-EXT · Part H
- E915 · DIGEST-EXT · Part H
- E916 · DIGEST-EXT · Part H
- E917 · DIGEST-EXT · Part H
- E918 · DIGEST-EXT · Part H
- E919 · DIGEST-EXT · Part H
- E920 · DIGEST-EXT · Part H
- E921 · DIGEST-EXT · Part H
- E922 · DIGEST-EXT · Part H
- E923 · DIGEST-EXT · Part H
- E924 · DIGEST-EXT · Part H
- E925 · DIGEST-EXT · Part H
- E926 · DIGEST-EXT · Part H
- E927 · DIGEST-EXT · Part H
- E928 · DIGEST-EXT · Part H
- E929 · EXTERNAL-UNVERIFIED · Part H
- E930 · DIGEST-EXT · Part H
- E931 · DIGEST-EXT · Part H
- E932 · DIGEST-EXT · Part H
- E933 · DIGEST-EXT · Part H
- E934 · DIGEST-EXT · Part H
- E935 · DIGEST-EXT · Part H
- E936 · EXTERNAL-UNVERIFIED · Part H
- E937 · DIGEST-EXT · Part H
- E938 · EXTERNAL-UNVERIFIED · Part H
- E939 · DIGEST-EXT · Part H
- E940 · EXTERNAL-UNVERIFIED · Part H
- E941 · EXTERNAL-UNVERIFIED · Part H
- E942 · DIGEST-EXT · Part H
- E943 · DIGEST-EXT · Part H
- E944 · DIGEST-EXT · Part H
- E945 · DIGEST-EXT · Part I
- E946 · DIGEST-EXT · Part I
- E947 · DIGEST-EXT · Part I
- E948 · DIGEST-EXT · Part I
- E949 · DIGEST-ART · Part I
- E950 · DIGEST-EXT · Part I
- E951 · DIGEST-EXT · Part I
- E952 · DIGEST-EXT · Part I
- E953 · DIGEST-EXT · Part I
- E954 · DIGEST-EXT · Part I
- E955 · DIGEST-EXT · Part I
- E956 · DIGEST-EXT · Part I
- E957 · DIGEST-EXT · Part I
- E958 · DIGEST-EXT · Part I
- E959 · DIGEST-EXT · Part I
- E960 · DIGEST-EXT · Part I
- E961 · DIGEST-EXT · Part I
- E962 · DIGEST-EXT · Part I
- E963 · DIGEST-EXT · Part I
- E964 · DIGEST-EXT · Part I
- E965 · DIGEST-EXT · Part I
- E966 · DERIVATION · Part I
- E967 · DERIVATION · Part I
- E968 · DERIVATION · Part I
- E969 · DIGEST-EXT · Part I
- E970 · DERIVATION · Part I
- E971 · DERIVATION · Part I
- E972 · DERIVATION · Part I
- E973 · DERIVATION · Part I
- E974 · DIGEST-EXT · Part I
- E975 · DIGEST-EXT · Part I
- E976 · DERIVATION · Part I
- E977 · DERIVATION · Part I
- E978 · DERIVATION · Part I
- E979 · DERIVATION · Part I
- E980 · DIGEST-EXT · Part I
- E981 · DIGEST-EXT · Part I
- E982 · DIGEST-EXT · Part I
- E983 · DIGEST-EXT · Part I
- E984 · DIGEST-EXT · Part I
- E985 · DIGEST-EXT · Part I
- E986 · DIGEST-EXT · Part I
- E987 · DIGEST-EXT · Part I
- E988 · DIGEST-EXT · Part I
- E989 · DIGEST-EXT · Part I
- E990 · DIGEST-EXT · Part I
- E991 · DIGEST-EXT · Part I
- E992 · DIGEST-EXT · Part I
- E993 · DIGEST-EXT · Part I
- E994 · DIGEST-EXT · Part I
- E995 · DIGEST-EXT · Part I
- E996 · DIGEST-ART · Part I
- E997 · DIGEST-EXT · Part I
- E998 · DIGEST-EXT · Part I
- E999 · DIGEST-EXT · Part I
- E1000 · DIGEST-EXT · Part I
- E1001 · DIGEST-EXT · Part I
- E1002 · DERIVATION · Part I
- E1003 · DIGEST-EXT · Part I
- E1004 · DIGEST-EXT · Part I
- E1005 · DIGEST-EXT · Part I
- E1006 · DIGEST-EXT · Part I
- E1007 · DIGEST-EXT · Part I
- E1008 · DIGEST-EXT · Part I
- E1009 · DIGEST-EXT · Part I
- E1010 · DIGEST-EXT · Part I
- E1011 · DIGEST-EXT · Part I
- E1012 · DIGEST-EXT · Part I
- E1013 · DIGEST-EXT · Part I
- E1014 · DIGEST-EXT · Part I
- E1015 · DIGEST-EXT · Part I
- E1016 · DIGEST-EXT · Part I
- E1017 · DIGEST-EXT · Part I
- E1018 · DIGEST-EXT · Part I
- E1019 · DIGEST-EXT · Part I
- E1020 · DIGEST-EXT · Part I
- E1021 · DIGEST-ART · Part I
- E1022 · DIGEST-EXT · Part I
- E1023 · DIGEST-EXT · Part I
- E1024 · DIGEST-EXT · Part I
- E1025 · DIGEST-EXT · Part I
- E1026 · DIGEST-EXT · Part I
- E1027 · DIGEST-EXT · Part I
- E1028 · DIGEST-EXT · Part I
- E1029 · DIGEST-EXT · Part I
- E1030 · DIGEST-EXT · Part I
- E1031 · DIGEST-EXT · Part I
- E1032 · DIGEST-EXT · Part I
- E1033 · DIGEST-EXT · Part I
- E1034 · DIGEST-EXT · Part I
- E1035 · DIGEST-EXT · Part I
- E1036 · DIGEST-EXT · Part I
- E1037 · DIGEST-EXT · Part I
- E1038 · DIGEST-EXT · Part I
- E1039 · DIGEST-EXT · Part I
- E1040 · DIGEST-EXT · Part I
- E1041 · DIGEST-EXT · Part I
- E1042 · DIGEST-EXT · Part I
- E1043 · DIGEST-EXT · Part I
- E1044 · DIGEST-EXT · Part I
- E1045 · DIGEST-EXT · Part I
- E1046 · DIGEST-EXT · Part I
- E1047 · DIGEST-EXT · Part I
- E1048 · DIGEST-EXT · Part I
- E1049 · DIGEST-EXT · Part I
- E1050 · DIGEST-EXT · Part I
- E1051 · DERIVATION · Part I
- E1052 · EXTERNAL-UNVERIFIED · Part I
- E1053 · DIGEST-EXT · Part I
- E1054 · EXTERNAL-UNVERIFIED · Part I
- E1055 · EXTERNAL-UNVERIFIED · Part I
- E1056 · UNTESTED · Part I
- E1057 · UNTESTED · Part I
- E1058 · UNTESTED · Part I
- E1059 · OPEN · Part I

## Verification Ledger

Codex pane cod_4 audited this case on 2026-11-28. The purposive stratified sample covers Parts A–I and prioritizes version and source pins, implementation boundaries, data denominators, licence and regulatory terms, company disclosures, and inputs that affect a design decision. It includes every DIGEST-ART† row and a separate minimum stratum of EXTERNAL-UNVERIFIED rows. Local code findings use pinned Git objects. External findings use original documents or agency and issuer sources where accessible. Selected arithmetic is recalculated from the stated inputs. The ledger records gaps where a historical snapshot, document section, or other primary evidence could not be obtained.

### Counts by Part and outcome

| Part | VERIFIED | CORRECTED | PARTIAL | UNVERIFIABLE | STALE | Total |
|---|---:|---:|---:|---:|---:|---:|
| A | 14 | 0 | 0 | 0 | 0 | 14 |
| B | 15 | 1 | 0 | 0 | 0 | 16 |
| C | 12 | 1 | 1 | 0 | 0 | 14 |
| D | 16 | 3 | 1 | 0 | 0 | 20 |
| E | 15 | 0 | 0 | 0 | 0 | 15 |
| F | 15 | 0 | 0 | 0 | 0 | 15 |
| G | 14 | 1 | 0 | 0 | 0 | 15 |
| H | 14 | 1 | 2 | 1 | 0 | 18 |
| I | 17 | 0 | 1 | 0 | 0 | 18 |
| **Total** | 132 | 7 | 5 | 1 | 0 | 145 |

The table covers 145 sampled rows, including all 11 DIGEST-ART† rows and 35 EXTERNAL-UNVERIFIED rows (30 verified, 4 partial, 1 unverifiable). E017–E024 are addressed separately.

| ID | Outcome | Decisive evidence (quote or line) | Corrected statement (if any) |
|---|---|---|---|
| E101 | VERIFIED | franken_mining@f3134cb2, rev-list --count = 1,503 and first/last committer dates 2026-10-29 / 2026-11-28. | |
| E102 | VERIFIED | franken_mining@f3134cb2, ls-tree of crates counted 44 entries, 43 with fmine- prefix and one xtask. | |
| E106 | VERIFIED | franken_mining@f3134cb2, none of the four names appears among the 44 entries in crates. | |
| E108 | VERIFIED | franken_mining@f3134cb2 Cargo.lock has 280 exact [[package]] headers. | |
| E109 | VERIFIED | franken_mining@f3134cb2 Cargo.lock, asupersync package entry has version 0.6.2. | |
| E110 | VERIFIED | franken_mining@f3134cb2 crates/fmine-projection/Cargo.toml:19–22 gives fsqlite =0.5.1 in the non-wasm32 target section. Pinned fmine crate manifests contain no other direct suite dependency under the report's foundation definition. | |
| E112 | VERIFIED | franken_mining@f3134cb2 docs/delivery/INT-AS-001.md:33–34 gives criteria 1–8 as “PENDING, WP-05, M1.” | |
| E115 | VERIFIED | franken_mining@f3134cb2 docs/delivery/README.md:131 states both absences. Cargo.lock has asupersync 0.6.2 and the tree lists crates/fmine-projection at that same pin. | |
| E116 | VERIFIED | franken_mining@f3134cb2 crates/fmine-claim/src/lib.rs:236–268 defines the complete Claim<T> field list. It includes anchors and an optional calibration score but neither of the fields in the row. | |
| E118 | VERIFIED | franken_mining@f3134cb2 comprehensive plan:829 specifies “MUST carry exactly one” and “Only three forms are admissible.” | |
| E119 | VERIFIED | franken_mining@f3134cb2 crates/fmine-claim/src/lib.rs:596–607 checks the conjunction of non-KnownKnown status and an empty uu_terms list, then otherwise returns Ok. | |
| E190 | VERIFIED | DR1:257 cites USGS. The agency says it estimates nonrespondents’ production from MSHA worker hours. [USGS Aggregates Time Series](https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use) | |
| E197 | VERIFIED | DR1:23 is confirmed by the buyer's dated 8-K exhibit, which announces closing on October 23, 2026 and specifies approximately $8.5B total enterprise value. [CRH completion release](https://www.sec.gov/Archives/edgar/data/849395/000119312526429523/d187492dex991.htm) | |
| E198 | VERIFIED | DR2:81 is confirmed by Summit’s February 10, 2025 exhibit announcing completion at $52.50/share and approximately $11.5B enterprise value, including debt. [Summit closing exhibit](https://www.sec.gov/Archives/edgar/data/1621563/000095010325001807/dp224739_ex9901.htm) | |
| E201 | VERIFIED | franken_mining@f3134cb2 comprehensive plan:1199 assigns cover to detection and economics, never existence. | |
| E204 | VERIFIED | franken_mining@f3134cb2 comprehensive plan:1714 enumerates Extensive, MassWeighted, VolumeWeighted, NonAdditive, Ordinal, Categorical, with a blend field on NonAdditive. | |
| E226 | VERIFIED | franken_mining@f3134cb2 comprehensive plan:4182 specifies ≥200 replicates, 85–95% coverage and an 80–97% kill band after one fix cycle. | |
| E235 | VERIFIED | franken_mining@f3134cb2 crates/fmine-plant/src/flowsheet.rs:63–69 declares Mill, Classifier, Separator, Mixer and Storage. | |
| E238 | VERIFIED | franken_mining@f3134cb2 crates/fmine-numerics/src/reconciliation.rs:28–29 sets MAX_OBSERVATIONS to 128 and MAX_CONSTRAINTS to 64. | |
| E244 | VERIFIED | franken_mining@f3134cb2 crates/fmine-lp/CONTRACT.md:274 says “No QP, MILP or decomposition.” | |
| E256 | VERIFIED | franken_mining@f3134cb2 crates/fmine-plant/CONTRACT.md:158–165 lists process-model prediction, plant error-model calibration and full P754 reconciliation as remaining. | |
| E261 | VERIFIED | franken_mining@f3134cb2 Cargo.toml:56 says MIT and LICENSE:1 says MIT License (with OpenAI/Anthropic Rider). | |
| E264 | CORRECTED | frankensim@1db0c11699 data/matdb/seed-v1/granite-jining-chen-yin-2024/manifest.tsv:2 and :4 match a case-insensitive whole-word granite search. | The claimed zero-result search is false at the cited pin. At minimum the Jining granite pack and its Chen–Yin citation match. A match does not by itself establish an aggregates-grade test bundle. |
| E272 | VERIFIED | DR1:9 matches the 2025 estimate of 1.5 billion metric tons. The chapter header supplies the metric-ton basis. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf) | |
| E273 | VERIFIED | DR1:111–118 is explicitly an illustrative mass balance. 330,000 + 220,000 + 210,000 + 190,000 + 50,000 = 1,000,000 st, i.e. 33% + 22% + 21% + 19% + 5% = 100%. | |
| E274 | VERIFIED | DR1:124 explicitly distinguishes volume times assumed bulk density from an observed weight. The weight in that calculation inherits the density assumption. | |
| E276 | VERIFIED | DR1:332 gives the common 25-st payload and $120 per hour. A = 18 + 120×1.40/25 = $24.72/st. B = 16 + 120×2.00/25 = $25.60/st. | |
| E282 | VERIFIED | DR1:255 matches the employment instructions for sand and gravel operators and the coal-only production field. The dataset index expressly says metal/nonmetal operators are not required to report production. [MSHA Form 7000-2](https://arlweb.msha.gov/FORMS/7000-2.pdf), [data index](https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp) | |
| E283 | VERIFIED | DR1:257 matches the agency's nonrespondent production-estimation method using MSHA worker hours. [USGS Aggregates Time Series](https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use) | |
| E289 | VERIFIED | DR1:49 matches the June 30 BRSQC sampling requirement (at least twice yearly). The catalog retains random testing and calls for project testing on requirements it does not rate. Tex-499-A §1.3 conditions the testing exemption on meeting the project specification. The Control of Materials manual expressly permits rejection of source-approved material that fails contract requirements. [TxDOT BRSQC](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf), [Tex-499-A](https://ftp.txdot.gov/pub/txdot-info/cst/TMS/400-A_series/pdfs/cnn499.pdf), [TxDOT Control of Materials manual](https://www.txdot.gov/manuals/cst/cah/control_of_materials.html) | |
| E296 | VERIFIED | frankensim@1db0c11699, ls-tree of data/matdb/seed-v1 has 923 immediate tracked entries. | |
| E297 | VERIFIED | frankensim@1db0c11699, ls-tree gives 873 trees. Recursive ls-tree shows 873 manifest.tsv paths. | |
| E298 | VERIFIED | frankensim@1db0c11699, remaining blobs are 49 .md files and instrument-axis-convention.tsv, 873 + 49 + 1 = 923. | |
| E299 | VERIFIED | frankensim@1db0c11699, first-field tags in tracked seed-v1 pack TSVs total 5,611 scalar + 746 curve + 37 sample + 3 surface2d = 6,397. | |
| E300 | CORRECTED | frankensim@1db0c11699, uncertainty TSV field 3: 6,218 unstated + 172 absolute + 5 relative + 2 bounded = 6,397. 6,218 ÷ 6,397 = 97.20%. | Include two bounded uncertainty records. The stated percentage and the other three counts reproduce. |
| E304 | VERIFIED | frankensim@1db0c11699, case-insensitive whole-word git grep for all 18 listed designators under data/matdb returned no matches. Scope is the listed tokens at this pin. | |
| E308 | VERIFIED | frankensim@1db0c11699 Jining granite pack properties.tsv:40 gives 156270000 Pa and manifest.tsv:11 declares compressive_strength_method_unspecified. | |
| E309 | VERIFIED | frankensim@1db0c11699 xtask/tests/material_catalog_expansion/solders_minerals.rs:530–542 includes both queried names in its refuses loop. This is a source check of the test. | |
| E315 | VERIFIED | frankensim@1db0c11699 xtask/src/matdb_pack.rs:108–116 defines v1–v9 and :1053–1062 maps those headers to their versions. | |
| E316 | VERIFIED | frankensim@1db0c11699 xtask/src/matdb_pack.rs:1221–1228 returns redistribution_refused when field 2 differs from permitted. | |
| E319 | VERIFIED | frankensim@1db0c11699 xtask/src/matdb_pack.rs:107 sets MATDB_PACK_COMPILER_SEMANTICS_VERSION to 13. | |
| E390 | PARTIAL | June 2026 BRSQC pp. 2 and 6 confirm Tex-410-A and Tex-411-A, HMA/ST SAC, RSLA and RSMD. Soundness is split into RSSHM, RSSST and RSSMS in that edition. The 2025 dated catalog was not retrievable. [TxDOT BRSQC](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf) | Cite the applicable dated catalog. RSSM appears in the June 2026 concrete catalog, whose labels differ from the June 2026 bituminous catalog. [TxDOT CRSQC](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf) |
| E394 | VERIFIED | DR1:45 / DR2:23 trace to USGS's 2025 rock mix: limestone/dolomite 70%, granite 14%, traprock 6%, sandstone/quartzite 3%. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf) | |
| E395 | VERIFIED | DR1:212 matches FHWA technical advisory T 5040.37, Table 1, which puts RCA specific gravity 5–10% lower and water absorption higher than virgin aggregate. [FHWA technical advisory](https://www.fhwa.dot.gov/pavement/t504037.cfm/) | |
| E397 | VERIFIED | franken_accounting@455fd0fd comprehensive plan:49 places ERP inventory workflow, a tax engine and a GAAP interpreter outside its own scope and allows subledgers to post into it. | |
| E398 | VERIFIED | franken_accounting@455fd0fd README.md:16 labels the verified status RED at 46e48c36102d (2026-11-23). | |
| E404 | VERIFIED | franken_accounting@455fd0fd franken-stack.lock:14–20 specifies asupersync revision 78b64636e99f… and version 0.5.0. | |
| E408 | VERIFIED | franken_accounting@455fd0fd registries/units.toml:13–123 gives USD, EUR, GBP, JPY, CHF, CAD, AUD and KWD, then BTC, ETH, SHARE, HOUR and EACH (8 + 5 = 13). | |
| E409 | VERIFIED | franken_accounting@455fd0fd registries/conversion_laws.toml:43–74 references XAU_OZ, OZ, GRAM and KG. None is in the unit code list used for E408. | |
| E414 | VERIFIED | franken_accounting@455fd0fd crates/fa-journal/src/external_subledger.rs:38–40 sets the detail, summary and byte limits to 128, 32 and 8192 respectively. | |
| E416 | VERIFIED | franken_accounting@455fd0fd crates/fa-cli/src/external_subledger.rs:104–115 gives the six-field line-item allowlist. | |
| E419 | VERIFIED | franken_accounting@455fd0fd crates/fa-journal/src/external_subledger.rs:354–362 requires Reviewed for the exact document and refuses a principal equal to document.retrieved_by. | |
| E420 | VERIFIED | franken_accounting@455fd0fd crates/fa-journal/src/external_subledger.rs:341–345 expressly validates the complete gross detail fold by account, unit, side and dimensions. | |
| E457 | CORRECTED | §613(b)(7) lists all four minerals under 14%, then specifies 5% for uses such as road material and concrete aggregates unless the direct bona fide competitive bid proviso applies. [26 U.S.C. §613(b)(7)](https://www.law.cornell.edu/uscode/text/26/613) | The 14% listing is subject to the 5% aggregate-use rule and the statutory bid exception. |
| E458 | VERIFIED | §1.613-4(e)(2)(i) reduces the otherwise representative delivered price by defined purchased transportation to the customer. Subparagraph (ii) excludes those costs from both gross sales and the proportionate-profits denominator under paragraph (d). The eCFR redirected to an access-check page, so the cited regulation was read in Cornell's transcription. [26 CFR §1.613-4(e)(2)](https://www.law.cornell.edu/cfr/text/26/1.613-4) | |
| E459 | PARTIAL | §1.613-4(d)(3)(i) expressly includes the movement from a nonmining facility to first-marketable-product customers and defines mining transportation separately. [26 CFR §1.613-4(d)(3)(i)](https://www.law.cornell.edu/cfr/text/26/1.613-4) | Customer delivery is nonmining to the extent covered by the rule. The regulation distinguishes pre-cutoff extraction-to-processing movement, including the regulatory mileage and approval conditions. |
| E460 | VERIFIED | §1.613-4(d)(4)(ii) multiplies adjusted first-marketable-product gross sales by allocable mining costs divided by total adjusted mining and nonmining costs. Its worked example gives $420,000 × $95,439 ÷ $301,000 = $133,170.70 (rounded to $133,171). [26 CFR §1.613-4(d)(4)](https://www.law.cornell.edu/cfr/text/26/1.613-4) | |
| E461 | VERIFIED | §291(a)(2) limits the corporate reduction to iron ore and coal, including lignite. The 20% applies to the statutory excess over the allowance calculated without §613. [26 U.S.C. §291(a)(2)](https://www.law.cornell.edu/uscode/text/26/291) | |
| E462 | CORRECTED | IRS Notice 2026-11 §2.02 describes a permanent 100% additional first-year deduction for qualifying post-January 19, 2025 acquisitions and specified plants planted or grafted after that date. It also discusses the first-year election. [26 U.S.C. §168(k)](https://www.law.cornell.edu/uscode/text/26/168), [IRS Notice 2026-11](https://www.irs.gov/pub/irs-drop/n-26-11.pdf) | Section 168(k) applies to qualified property subject to its acquisition, placed-in-service and other conditions, with separate wording for specified plants and an available transitional election. |
| E463 | VERIFIED | Rev. Proc. 2025-32 §4.24, p. 21 gives $2,560,000 in 2026 and reduction for placed-in-service §179 cost above $4,090,000. [IRS revenue procedure](https://www.irs.gov/pub/irs-drop/rp-25-32.pdf) | |
| E464 | VERIFIED | Rev. Proc. 2025-32 §4.30 sets $32,000,000 for 2026 on average annual gross receipts over the preceding three taxable years. [IRS revenue procedure](https://www.irs.gov/pub/irs-drop/rp-25-32.pdf) | |
| E465 | VERIFIED | §168(n)(2)(E) limits the defined term “production” to agricultural and chemical production. Subparagraph (D) separately includes manufacturing and refining in qualified production activity, subject to substantial transformation. [26 U.S.C. §168(n)(2)(E)](https://www.law.cornell.edu/uscode/text/26/168) | |
| E475 | VERIFIED | CRH FY2025 10-K Item 7 identifies haulage, labour and other selling and administrative expenses as primary SG&A components. [CRH FY2025 Form 10-K](https://www.sec.gov/Archives/edgar/data/849395/000162828026009043/crh-20251231.htm) | |
| E486 | CORRECTED | Vulcan FY2025 10-K Note 19 attributes $336.4M of goodwill associated with the 2024 acquisitions primarily to carryover-basis deferred tax liabilities and expected synergies. [Vulcan FY2025 Form 10-K](https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm) | Restrict this statement to Wake Stone, Superior and the other immaterial acquisitions completed in 2024. The company names expected synergies alongside carryover-basis DTLs. |
| E496 | VERIFIED | asupersync@22b64e628 Cargo.toml:24–25 specifies 0.7.0 and edition 2024. | |
| E498 | VERIFIED | asupersync@22b64e628 rust-toolchain.toml:7 specifies nightly-2026-08-31. | |
| E505 | VERIFIED | asupersync@22b64e628 Cargo.toml:143 lists process and service-protocols in default. | |
| E506 | VERIFIED | asupersync@22b64e628 Cargo.toml:227 makes service-protocols include full-runtime. v0.7.0:Cargo.toml:178 gives an empty list. | |
| E514 | VERIFIED | asupersync@22b64e628 README.md:358–366 says every LabRuntime report checks 12 of 24 from runtime state. It flags the other 12 as unfed even though the report lists them as passed. | |
| E515 | VERIFIED | asupersync@22b64e628 README.md:1232 reports 4.4–10.7 µs versus 0.30–0.74 µs, or 12–23× the time, for spawn and join from a task with four workers. These are the README's reported measurements. | |
| E516 | VERIFIED | asupersync@22b64e628 README.md:55 explicitly says most public I/O entry points take no Cx and check no capability, and gives TCP connect and file open as examples. | |
| E517 | VERIFIED | asupersync@22b64e628 README.md:549 says “Experimental, pre-1.0” and “no known independent production user.” | |
| E521 | VERIFIED | frankensqlite@17176dfe4 Cargo.toml:216 declares asupersync 0.7.0 with default-features = false. | |
| E524 | VERIFIED | frankensqlite@17176dfe4 README.md:208–216 calls the ladder dormant and describes same-page base-drift handling as abort/retry with SQLITE_BUSY_SNAPSHOT. | |
| E526 | VERIFIED | fastmcp_rust@83e91863 Cargo.toml:44 pins =0.6.2. The crates.io 0.14.0 dependency endpoint independently lists that same requirement on the normal dependency. [crates.io dependency record](https://crates.io/api/v1/crates/fastmcp-rust/0.14.0/dependencies) | |
| E530 | VERIFIED | frankentui@0cfce8dd crates/ftui-runtime/Cargo.toml:57 enables dep:asupersync on request and :82 declares version 0.7.0 with optional = true. | |
| E567 | VERIFIED | franken_networkx@16d42659c docs/coverage.md:13 defines present as import/binding-kind/signature parity and disclaims exhaustive behavioral conformance. | |
| E579 | VERIFIED | frankenscipy@f16c708bc Cargo.toml:29 declares MIT and LICENSE:1 includes the OpenAI/Anthropic Rider. | |
| E591 | VERIFIED | asupersync@22b64e628 LICENSE:18–27 defines Restricted Parties and denies rights absent express prior written permission. Lines 34–39 list incorporation into an evaluation harness among covered uses. | |
| E640 | VERIFIED | The Chalmers 2000 thesis abstract describes a series of crushing events, each expressed with a selection and breakage function. [Evertsson, Cone Crusher Performance](https://research.chalmers.se/publication/759) | |
| E642 | VERIFIED | The Chalmers 2015 thesis abstract describes dynamic estimation of crusher wear, segmented conveyors with variable-speed drives and bins with differing flow behavior. [Asbjörnsson, Crushing Plant Dynamics](https://research.chalmers.se/publication/224408) | |
| E647 | VERIFIED | FHWA-RD-97-148 gives the historical annual U.S. estimate of at least 159 million metric tons (175 million short tons), mostly from crushed stone. The quoted figure is a historical guideline estimate. [FHWA guideline chapter](https://www.fhwa.dot.gov/publications/research/infrastructure/structures/97148/qbp121.cfm), [USDOT-hosted copy](https://rosap.ntl.bts.gov/view/dot/38365/dot_38365_DS1.pdf) | |
| E665 | VERIFIED | §229.1303(b)(3)(i) explicitly lists states and groups of states among possible geographic breakdowns, subject to investor materiality and understanding. [17 CFR §229.1303](https://www.law.cornell.edu/cfr/text/17/229.1303) | |
| E666 | VERIFIED | §229.1303(b)(3) requires disclosure for each property with at least 10% of combined measured and indicated resources or of reserves. [17 CFR §229.1303](https://www.law.cornell.edu/cfr/text/17/229.1303) | |
| E667 | VERIFIED | §229.1302(b)(1)–(2)(i) requires a qualified person's technical report summary for each material property and filing on initial reserves/resources disclosure or a material change from the last filed report for that property. Paragraph (b)(3) provides royalty/streaming exceptions. [17 CFR §229.1302](https://www.law.cornell.edu/cfr/text/17/229.1302) | |
| E668 | VERIFIED | §229.1302(e)(4) calls for a commodity price providing a reasonable economic basis, with the selected price and material assumptions current at the most recent fiscal year-end. [17 CFR §229.1302](https://www.law.cornell.edu/cfr/text/17/229.1302) | |
| E675 | VERIFIED | ATRI reported $2.336/vehicle-mile for 2025 and $2.260 for 2024. 2.336 ÷ 2.260 − 1 ≈ 3.36%, consistent with the reported 3.4%. [ATRI 2026 update](https://truckingresearch.org/2026/07/new-atri-report-details-accelerating-costs-and-low-profitability-despite-cuts/), [ATRI 2025 update](https://truckingresearch.org/2025/07/new-atri-report-shows-trucking-profitability-severly-squeezed-by-high-costs-low-rates/) | |
| E676 | VERIFIED | ATRI reported 2025 non-fuel cost of $1.854/vehicle-mile, up 4.2%. The prior release gives $1.779, and 1.854 ÷ 1.779 − 1 ≈ 4.22%. [ATRI 2026 update](https://truckingresearch.org/2026/07/new-atri-report-details-accelerating-costs-and-low-profitability-despite-cuts/), [ATRI 2025 update](https://truckingresearch.org/2025/07/new-atri-report-shows-trucking-profitability-severly-squeezed-by-high-costs-low-rates/) | |
| E679 | VERIFIED | ATRI's 2025 report, p. 14 before Tables 8–9, gives 2024 costs of $90.89/hour including fuel and $71.57/hour excluding fuel. [ATRI original report](https://truckingresearch.org/wp-content/uploads/2025/07/ATRI-Operational-Costs-of-Trucking-07-2025.pdf) | |
| E680 | VERIFIED | §127(a)(2) sets the ordinary 20,000 lb single-axle, 34,000 lb tandem and 80,000 lb overall maxima, with enforcement tolerances included, a bridge-formula constraint and statutory exceptions. [23 U.S.C. §127(a)(2)](https://www.law.cornell.edu/uscode/text/23/127) | |
| E700 | VERIFIED | The old CRSQC filename returns 404. Its June 30, 2026 replacement says rated sources are sampled and tested at least twice a year. [TxDOT CRSQC](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf) | |
| E701 | VERIFIED | The BRSQC expressly retains project-level quality assurance. Tex-499-A §1.3 and BRSQC p. 2 allow skipping a catalog-listed project test when its published rating satisfies the specification, and retain project testing for requirements the catalog does not rate. [Tex-499-A](https://ftp.txdot.gov/pub/txdot-info/cst/TMS/400-A_series/pdfs/cnn499.pdf), [TxDOT BRSQC](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf) | |
| E714 | VERIFIED | DR1:57–63 uses a 12-ft width, 8-inch depth and 1.45 short tons/yd³. Exact conversion gives 5,280 × 12 × (8/12) ÷ 27 × 1.45 = 2,268.44 short tons, approximately 2,270. | |
| E715 | VERIFIED | DR1:15 and DR2:56 trace to Knife River FY2025 Form 10-K Item 1, which gives about 35% of 2025 aggregates volume used internally. [Knife River FY2025 Form 10-K](https://www.sec.gov/Archives/edgar/data/1955520/000195552026000003/knf-20251231.htm) | |
| E716 | VERIFIED | MSHA Open Government index lines 13 and 112 of the fetched text specify Friday afternoon updates unless noted, ZIP compression, pipe-delimited text and a header. The listing includes all named datasets. [MSHA data index](https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp) | |
| E717 | VERIFIED | HTTP headers report 7,323,049 bytes and 2026-11-27 09:07:47 GMT. Streaming Mines.txt from the ZIP gave 92,143 data rows: COAL_METAL_IND M = 56,405 and C = 35,738. [MSHA Mines.zip](https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip) | |
| E718 | VERIFIED | PRIMARY_CANVASS=Stone and CURRENT_MINE_STATUS in Active, Intermittent gives 2,882 + 1,452 = 4,334, including 162 Facility and 108 Underground by CURRENT_MINE_TYPE. [MSHA Mines.zip](https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip) | |
| E719 | VERIFIED | PRIMARY_CANVASS=SandAndGravel gives 2,399 Active + 3,630 Intermittent = 6,029, with 5,572 SIC 144200 and 457 SIC 144201. Another 443 are Temporarily Idled. [MSHA Mines.zip](https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip) | |
| E720 | VERIFIED | Active/intermittent Stone: PRIMARY_SIC_CD 142200 = 1,906, 142900 = 904, 142300 = 316, 142902 = 150, 142904 = 94, 1411xx = 335+149+145+52+32+10+6+4+3 = 736, 324100 = 97, 327400 = 70. [MSHA Mines.zip](https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip) | |
| E721 | VERIFIED | PORTABLE_OPERATION=Y gives 2,963/6,029 = 49.15% for SandAndGravel and 1,059/4,334 = 24.43% for Stone under the active/intermittent filter. Interpreted as a portable-operation flag at mine-ID grain. [MSHA Mines.zip](https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip) | |
| E724 | VERIFIED | §50.30(a) requires Form 7000-2 within 15 days after quarter end for a mine where anyone worked that quarter. Paragraph (b) specifically requires coal mine operators to report coal production. [30 CFR §50.30](https://www.law.cornell.edu/cfr/text/30/50.30) | |
| E725 | VERIFIED | MSHA's field definition says ANNUAL_COAL_PRODUCTION, and the ZIP header contains all seven listed names including ANNUAL_COAL_PROD. It also contains MINE_ID, SUBUNIT_CD, SUBUNIT_DESC and AVG_EMPLOYEE_HOURS. [Definition file](https://arlweb.msha.gov/OpenGovernmentData/DataSets/MineSProdYearly_Definition_File.txt), [Yearly ZIP](https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdYearly.zip) | |
| E726 | VERIFIED | Streaming the November 27 yearly ZIP gave 589,105 C_M_IND=M rows. Exactly 113 had a populated numeric ANNUAL_COAL_PROD distinct from zero (0.0192%). This is a coal field even on those records. [MSHA yearly ZIP](https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdYearly.zip) | |
| E733 | VERIFIED | MCS crushed stone, domestic production and salient-statistics table: 1,500 Mt, $27B rounded, ~1,400 companies, 3,500 quarries, >180 yards, and $18.50/t. The use split gives 72% construction aggregate, 17% cement and 6% lime. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf) | |
| E734 | VERIFIED | MCS construction S&G gives 870 Mt and $12.6B in 2025, 3,400 companies, 6,500 pits, >200 yards and $14.50/t. The salient table shows 967 Mt for 2023 and 880 Mt for 2024, and its employment footnote cites MSHA. [USGS MCS construction sand and gravel](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf) | |
| E735 | VERIFIED | The agency page names the April 3, 2025 file and describes estimating nonresponse with MSHA worker hours. [USGS Aggregates Time Series](https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use) | |
| E736 | VERIFIED | The agency page's 2023 paragraph gives crushed stone 1,322 companies, 3,531 quarries, 389 yards and S&G 3,100 companies, 6,324 pits, 319 yards. [USGS Aggregates Time Series](https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use) | |
| E740 | VERIFIED | The September 2026 MIS first page and Tables 1, 3 and 5 give 413 Mt (+6.8%), 261 Mt (+4.0%) and 674 Mt (+5.7%). Page 1 identifies voluntary reporting by a limited sample of producers. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf) | |
| E775 | CORRECTED | Arcosa 8-K Item 2.01 records October 23, 2026 and $150.00 cash per eligible common share. The merger subsidiary merged with and into Arcosa, which survived. [Arcosa closing Form 8-K](https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm) | Arcosa survived the reverse subsidiary merger and became a wholly owned subsidiary of CRH Americas. |
| E833 | CORRECTED | The ECCC guide dated 2017-05-12 confirms the 500,000-tonne threshold and variable emissions factors. Its reporting sentence also requires the relevant substance-specific threshold criteria. [ECCC pits and quarries guide](https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/pits-quarries-guide.html) | At or above 500,000 tonnes per year, the worker-hours threshold is waived. Applicable substance-specific reporting criteria must still be met. |
| E834 | VERIFIED | Schedule 3 §§1(1)(a)(viii), 1(2)(c) gives the 500,000-tonne trigger and the under-threshold exception where that production is the facility's only activity. Schedule 2 defines pit and quarry without a separate definition of pit/quarry production, and Schedule 4 §7(k) requests activity identification without a quarry-tonnage reporting field. [Canada Gazette NPRI notice](https://gazette.gc.ca/rp-pr/p1/2025/2025-03-08/html/sup1-eng.html) | |
| E835 | VERIFIED | The ECCC reporting history lists the 500,000-tonne pit/quarry criterion under the 2007 reporting year, subject to substance thresholds. [ECCC reporting history](https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/substances-list/history-reporting-requirements.html) | |
| E839 | VERIFIED | The February 25, 2026 Daily release gives 2024 survey and 2025 preliminary estimates, tables 16-10-0022-01/-02 and the stated Québec and Newfoundland and Labrador collection arrangements. [Statistics Canada release](https://www150.statcan.gc.ca/n1/daily-quotidien/260225/dq260225f-eng.htm) | |
| E840 | VERIFIED | NRCan preliminary rows show Canadian S&G 238,786,221 tonnes and C$2,575,485 thousand in shipment value, stone 147,031,995 tonnes, Ontario S&G 100,389,915 and stone 69,960,641 tonnes. The table uses x for suppression and marks these figures preliminary. [NRCan annual mineral production](https://sead.nrcan-rncan.gc.ca/prod-prod/ann-ann-eng.aspx) | |
| E845 | VERIFIED | The government dataset description says MTO-regulated sites are excluded and distinguishes active and inactive sites, with partial surrender as a subdivision of active sites. [Ontario Aggregate Site Authorized catalog](https://open.canada.ca/data/dataset/69b95513-a28a-4d0c-b70c-483ea17882f3) | |
| E846 | VERIFIED | TOARC's index runs from Download 1998 through Download 2025 Prelim. The 2024 link targets the final report. [TOARC production statistics](https://toarc.com/production-statistics/) | |
| E847 | VERIFIED | 2024 report pp. 1–2 gives Ontario production slightly above 161.3 Mt, 150.3 Mt from licensed operations and 6.52 Mt from Crown permits. It gives 3,555 licences, 2,415 Crown permits and the 2012–2024 series. [TOARC 2024 final report](https://toarc.com/wp-content/uploads/2026/02/Stats_-2024_-Final.pdf) | |
| E848 | VERIFIED | TOARC Table 2 grouping guidelines require 3 clients with at least 2 reporting tonnage and prefer geographic proximity for combining lower tiers. If proximity does not resolve grouping, the guidelines use historical grouping. [TOARC 2024 final report](https://toarc.com/wp-content/uploads/2026/02/Stats_-2024_-Final.pdf) | |
| E853 | VERIFIED | Québec gives the 2027 municipal rate of C$0.73 per metric tonne, gazetted June 13, 2026. It separately specifies the volume and dimension-stone rates. [Québec municipal quarry and sand-pit duties](https://www.quebec.ca/nouvelles/actualites/details/montants-applicables-au-calcul-des-droits-municipaux-relatifs-a-lexploitation-dune-carriere-ou-dune-sabliere-pour-lannee-2027-72130) | |
| E855 | VERIFIED | BC package metadata lists 1930–2019 quantities and values for both products, CSV and XLS resources, OGL-BC and metadata_modified 2023-08-29. [BC open data package](https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=bc-annual-construction-aggregate-production-from-1930-onwards) | |
| E858 | VERIFIED | BC package metadata gives license_title “Access Only” and outlines Historic, Primary, Secondary and Tertiary rankings, plus Unclassified. [BC aggregate potential maps](https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=aggregate-resource-potential-maps) | |
| E861 | VERIFIED | ICSID ARB/19/1 records the July 27 award and attached Tawil dissent, and the November 23 registration of Legacy Vulcan’s application for partial annulment. [ICSID docket](https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB/19/1) | |
| E868 | VERIFIED | DR1:23 is confirmed by Note 2 of Martin Marietta's Q3 Form 10-Q: the February 23, 2026 exchange closed and included Vancouver aggregates operations, plus an asphalt and paving business there. [Martin Marietta Q3 2026 Form 10-Q](https://www.sec.gov/Archives/edgar/data/916076/000119312526447418/mlm-20260930.htm) | |
| E899 | PARTIAL | Direct fetch returned HTTP 403, but the web reader opened the same official PDF. It is expressly an environmental clearance list, and its served copy includes new entries or updates as late as May 15, 2025. [ADOT clearance list](https://azdot.gov/sites/default/files/2024-07/ClearedMSList.pdf) | The March 19, 2024 date is unverified as a vintage of this changing list. The served copy contains later records. |
| E900 | UNVERIFIABLE | The state’s cited PDF returned an HTTP 403 challenge. Its filename contains 2017 but does not establish Q1. The state index also denied access. [ASMI cited PDF](https://asmi.az.gov/sites/default/files/documents/files/Approved%20Reclamation%20Plans%202017%20ASMI%20Website.pdf) | |
| E902 | VERIFIED | NDEP's Reclamation Branch expressly excludes aggregate or sand pit operations from this reclamation permit and cites NAC 519A.045. [NDEP Reclamation Branch](https://ndep.nv.gov/land/mining/reclamation) | |
| E904 | PARTIAL | The cited Colorado ArcGIS layer is a polygon parcel composite with display field countyName. Its description is blank and the service metadata does not state an opt-in rule. [Colorado Public Parcels layer](https://gis.colorado.gov/Public/rest/services/Address_and_Parcel/Colorado_Public_Parcels/MapServer/0) | The parcel service exists. County coverage and the stated collection rule need independent metadata before being relied on. |
| E945 | VERIFIED | Q2 2026 MIS Table 1 total: 1,480,000 thousand metric tons and 26,900,000 thousand dollars for 2025. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf) | |
| E946 | VERIFIED | Q2 2026 MIS Table 3 total: 923,000 thousand metric tons and 13,100,000 thousand dollars for 2025. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf) | |
| E947 | VERIFIED | Q2 2026 MIS Table 5 total: 2,400,000 thousand metric tons and 40,000,000 thousand dollars for 2025. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf) | |
| E948 | VERIFIED | MCS stone chapter states approximately 1.5 billion metric tons and $27 billion for 2025. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf) | |
| E949 | VERIFIED | Both DR1:9 and the MCS S&G domestic-production paragraph give the 2025 estimate of 870 million metric tons valued at $12.6 billion. [USGS MCS construction sand and gravel](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf) | |
| E950 | VERIFIED | MCS stone chapter reports 72% for construction aggregate, 17% for cement, and 6% for lime in 2025. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf) | |
| E951 | VERIFIED | MCS stone chapter gives approximately 1,400 companies, 3,500 quarries and more than 180 sales or distribution yards. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf) | |
| E952 | VERIFIED | MCS S&G chapter gives approximately 3,400 companies, 6,500 pits and more than 200 sales or distribution yards. [USGS MCS construction sand and gravel](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf) | |
| E953 | VERIFIED | MCS crushed-stone salient-statistics unit-value line gives $13.26 in 2021 and estimated $18.50 per metric ton in 2025. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf) | |
| E954 | VERIFIED | MCS S&G salient-statistics unit-value line gives $10.52 in 2021 and estimated $14.50 per metric ton in 2025. [USGS MCS construction sand and gravel](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf) | |
| E966 | VERIFIED | MIS Table 2 North Carolina row gives 62,700 thousand metric tons and 1,810,000 thousand dollars. 1,810,000 ÷ 62,700 = $28.8676/metric ton, or $28.87 from the displayed rounded inputs. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf) | |
| E967 | VERIFIED | MIS Table 2 Georgia row gives 59,500 thousand metric tons and 1,690,000 thousand dollars. 1,690,000 ÷ 59,500 = $28.4034/metric ton, or $28.40. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf) | |
| E968 | VERIFIED | MIS Table 2 Missouri row gives 91,700 thousand metric tons and 846,000 thousand dollars. 846,000 ÷ 91,700 = $9.22574/metric ton, or $9.23. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf) | |
| E976 | VERIFIED | MIS Table 5 and Census workbook H5 give 2,400,000,000 metric tons ÷ 341,784,857 residents = 7.02196 metric tons/person. Dividing by 0.90718474 metric tons/short ton gives 7.74039 short tons/person. [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf), [Census Vintage 2025](https://www2.census.gov/programs-surveys/popest/tables/2020-2025/state/totals/NST-EST2025-POP.xlsx) | |
| E1018 | VERIFIED | Martin Marietta Q3 10-Q MD&A Building Materials table gives 22.41 vs 23.24 reported (−3.6%) and 23.48 vs 23.24 organic (+1.0%), dollars per ton. [Martin Marietta Q3 2026 Form 10-Q](https://www.sec.gov/Archives/edgar/data/916076/000119312526447418/mlm-20260930.htm) | |
| E1020 | VERIFIED | CRH 8-K exhibit reports closing October 23, 2026 at $8.5B approximate enterprise value. Arcosa 8-K Item 2.01 gives $150.00 per eligible common share. [CRH completion release](https://www.sec.gov/Archives/edgar/data/849395/000119312526429523/d187492dex991.htm), [Arcosa closing Form 8-K](https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm) | |
| E1054 | VERIFIED | Summit's closing exhibit dated February 10, 2025 gives approximately $11.5B enterprise value including debt and confirms completion. DR2:81 gives the same transaction. [Summit closing exhibit](https://www.sec.gov/Archives/edgar/data/1621563/000095010325001807/dp224739_ex9901.htm) | |
| E1055 | PARTIAL | DR1:23 agrees with the buyer's announcement on 109 quarries and yards, 19 terminals and approximately 35 million tons of 2025 aggregates shipments. The announcement calls the unit “tons (mt)” without defining short versus metric in that statement. [CRH announcement](https://www.crh.com/media/press-releases/2026/crh-to-acquire-arcosa-leading-u-s-provider-of-aggregates-and-critical-infrastructure-products-for-8-5b/) | Retain the issuer's unit as “million tons” until the short-ton basis is substantiated. |

### Discrepancies E017–E024

- **E017** — Both numbers reproduce in their named publications. MCS 2026 estimates 870 million metric tons of construction sand and gravel for 2025. Table 3 of the September 2026 quarterly MIS estimates 923 million metric tons produced and shipped for consumption, a 53 Mt or 6.09% difference relative to MCS (53 ÷ 870). MIS identifies its dollar figures as estimates based on the 2024 Minerals Yearbook. Maintain both publication vintages and the reported quantity basis. The publications do not decompose the 53 Mt difference. DR1’s relevant statement is line 9 at audit time. [USGS MCS construction sand and gravel](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf), [USGS Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf)
- **E018** — Martin Marietta's Q3 2026 10-Q gives reported ASP of $22.41 per ton (−3.6% YoY) and organic ASP of $23.48 per ton (+1.0% YoY). DR2:15 already calls the $23.48 figure organic. The discrepancy is a metric-basis distinction, and DR2 agrees with the filing on the metric it names. [Martin Marietta Q3 2026 Form 10-Q](https://www.sec.gov/Archives/edgar/data/916076/000119312526447418/mlm-20260930.htm)
- **E019** — The July 27, 2026 decision was the NAFTA award in Legacy Vulcan v. Mexico, ARB/19/1, with a Tawil dissent. The award's §XVIII ¶1553(C)–(D) orders $15,884,117 plus compound interest. “Negligible” is Vulcan management’s description in the Q3 10-Q. The 10-Q says the Dutch subsidiaries requested arbitration in October under the Netherlands–Mexico BIT over later measures. ICSID registered Legacy Vulcan's partial-annulment application in ARB/19/1 on November 23 and the separate Dutch-claimant arbitration, ARB/26/44, on November 24. The October request and November registration are different procedural events. [ICSID ARB/19/1](https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB/19/1), [Award ¶1553](https://icsidfiles.worldbank.org/icsid/ICSIDBLOBS/OnlineAwards/C7613/DS21899_En.pdf), [Vulcan Q3 2026 Form 10-Q](https://www.sec.gov/Archives/edgar/data/1396009/000162828026068102/vmc-20260930.htm), [ICSID ARB/26/44](https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB%2F26%2F44)
- **E020** — DR1:343 specifies $10M development today. In millions, using t = 1…10, the present value is −10 + Σ[2 × (22 × 1.02^(t−1) − 12 × 1.025^(t−1)) − 2 − 8 × I(t = 10)] ÷ 1.10^t = $104.0692M. The land adds 15 ÷ 1.10^10 = $5.7831M, for $109.8523M. Omitting the development outlay gives $114.0692M and $119.8523M, which reproduce DR1's printed approximations. R1 finding 10 and R2 finding 12 reconcile to the stated cash flows.
- **E021** — Arcosa's 8-K says the merger subsidiary merged into Arcosa on October 23, 2026 and Arcosa survived as a wholly owned subsidiary of CRH Americas. CRH's closing release gives ~$8.5B enterprise value. DR2:80's separate profile is useful as historical operating context. Its standalone table position does not establish independent ownership after close. [Arcosa closing Form 8-K](https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm), [CRH completion release](https://www.sec.gov/Archives/edgar/data/849395/000119312526429523/d187492dex991.htm)
- **E022** — Both $9.46/ton figures are correct for the metric and period DR2 attaches. FY2025 Form 10-K Item 7 gives $9.46 for FY2023 aggregates **cash gross profit** per ton (FY2025 $11.33). The Q3 2026 release gives $9.46 for Q3 2026 aggregates **gross profit** per ton and $11.95 for that quarter’s **cash gross profit** per ton. The two figures belong to distinct series. [Vulcan FY2025 Form 10-K](https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm), [Vulcan Q3 2026 release](https://www.sec.gov/Archives/edgar/data/1396009/000114036126041095/ef20084525_ex99-1.htm)
- **E023** — USGS estimates 3,500 crushed-stone quarries and 6,500 construction S&G pits in 2025. The November 27, 2026 MSHA build yielded 4,334 active/intermittent **Stone-canvass** IDs and 6,029 active/intermittent **SandAndGravel-canvass** IDs. Stone includes dimension, cement and lime SICs and facility/underground IDs. Portable-operation flags total 1,059 ÷ 4,334 = 24.43% and 2,963 ÷ 6,029 = 49.15%. Those flags describe records with portable operations and do not establish the number of distinct portable plants or host sites. The universes, grains and observation dates differ. [USGS MCS crushed stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf), [USGS MCS construction sand and gravel](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf), [MSHA Mines.zip](https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip)
- **E024** — R1 §3.1 (line 424) proposes `fagg-` / `fagg`. R2 (lines 155 and 1013) proposes `fquarry-*`; R5 finding 18 (lines 160–162) proposes `fquarry` as the prefix and main binary. These are design proposals. The checked evidence establishes the divergence and leaves the selection with the decision owner.

### Systematic problems

- Evidence kind sometimes conveys the wrong verification boundary. R4’s eleven DIGEST-ART† entries are external law, regulation or filings, while the R5 EXTERNAL-UNVERIFIED rows checked here are pinned README and coverage-document claims. Distinguish verification of what the author reported from independent verification of measured behaviour (E514–E517, E524, E567).
- Narrative and inventory can drift at the same pin. The mining delivery index retained absence claims after both objects landed (E115). The mining plan’s unknowns rule (E118) and the implementation’s actual refusal scope (E119) also differ.
- R2’s alleged FrankenSim negative search has an immediate reproducible counterexample at the cited pin (E264). R3’s counted inventory omitted a small uncertainty class even though the total denominator and the three listed classes reproduced (E300).
- Several high-stakes shorthand claims dropped conditions or changed the object being described. R4’s aggregate-use exception, customer haul scope, qualified-property conditions and time-specific purchase-price allocation matter (E457, E459, E462, E486). R6b’s reporting trigger additionally requires substance criteria (E833). R6a’s Arcosa summary inverted the direction of the merger (E775).
- Several dated endpoints are mutable or moved. The TxDOT shorthand CRSQC URL fails and the current official catalogs use different soundness labels by catalog. ADOT’s served PDF contains updates after its claimed March 2024 date and ASMI’s cited vintage was inaccessible (E390, E700, E899, E900). Treat historical file identity as evidence alongside the URL.
- Denominator differences drive several apparent disagreements. USGS samples, canvass and site estimates, MSHA mine IDs, company organic/reported ASP and cash/standard gross profit answer different questions (E017–E018, E022–E023). Keep the basis and vintage wherever those numbers are used.

## Part A — Model project cross-cutting architecture and the sibling gym pattern

Source report: `planning/research/R1_mining_architecture_and_gym_pattern.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E101 | DIGEST-ART | franken_mining has 1,503 commits from 2026-10-29 to 2026-11-28 at f3134cb2 | `franken_mining` git rev-list --count @ f3134cb2 (count) | R1:R1-E001 |
| E102 | DIGEST-ART | Mining has 44 crate directories: 43 `fmine-*` plus xtask | `franken_mining/crates/` @ f3134cb2 (count) | R1:R1-E002 |
| E103 | DIGEST-ART | Tracked crate Rust totals 584,479 nonblank lines with 4,469 `#[test]` lines | `franken_mining/crates/**/*.rs` @ f3134cb2 (count) | R1:R1-E003 |
| E104 | DIGEST-ART | xtask is the largest crate at 129,829 nonblank lines (22.2% of the total) | `franken_mining/crates/xtask` @ f3134cb2 (count) | R1:R1-E004 |
| E105 | DIGEST-ART | fmine-public has 26,339 nonblank lines and 10 `#[test]` lines | `franken_mining/crates/fmine-public` @ f3134cb2 (count) | R1:R1-E005 |
| E106 | DIGEST-ART | No fmine-mcp, fmine-tui, fmine-fa-bridge or fmine-oracles crate exists | `franken_mining/crates/` @ f3134cb2 (count) | R1:R1-E006 |
| E107 | DIGEST-ART | fmine-recon exists with 9,626 nonblank lines, contradicting FR1 | `franken_mining/crates/fmine-recon` @ f3134cb2 (count) | R1:R1-E007 |
| E108 | DIGEST-ART | Mining's Cargo.lock lists 280 packages | `franken_mining/Cargo.lock` @ f3134cb2 (count) | R1:R1-E008 |
| E109 | DIGEST-ART | Mining's Cargo.lock contains asupersync 0.6.2 | `franken_mining/Cargo.lock` @ f3134cb2 (`name = "asupersync"`, `version = "0.6.2"`) | R1:R1-E009 |
| E110 | DIGEST-ART | fmine-projection's fsqlite store is native-only and is the only fmine foundation dependency | `franken_mining/crates/fmine-projection/Cargo.toml:19` @ f3134cb2 | R1:R1-E010 |
| E111 | DIGEST-ART | fmine-runtime "Reads the actual host wall clock" | `franken_mining/crates/fmine-runtime/src/lib.rs:36` @ f3134cb2 | R1:R1-E011 |
| E112 | DIGEST-ART | INT-AS-001b criteria 1–8 are PENDING (WP-05, M1) | `franken_mining/docs/delivery/INT-AS-001.md:34` @ f3134cb2 | R1:R1-E012 |
| E113 | DIGEST-ART | The mining asupersync pin moved from =0.5.0 (78b64636e) to =0.6.2 (a5d23e8dd) | `franken_mining/docs/delivery/INT-AS-001.md:18` @ f3134cb2 | R1:R1-E013 |
| E114 | DIGEST-ART | The delivery index still says "Admission records (none admitted)" | `franken_mining/docs/delivery/README.md:5` @ f3134cb2 | R1:R1-E014 |
| E115 | DIGEST-ART | The delivery index says "Cargo.lock has no asupersync package" and that the projection crate is absent, both now false | `franken_mining/docs/delivery/README.md:131` @ f3134cb2 | R1:R1-E015 |
| E116 | DIGEST-ART | The implemented `Claim<T>` has no time-stamp or forecast-record field | `franken_mining/crates/fmine-claim/src/lib.rs:236` @ f3134cb2 | R1:R1-E016 |
| E117 | DIGEST-ART | The implemented `UuTerm` is free text with `downside_exposure_usd_m: f64` | `franken_mining/crates/fmine-claim/src/lib.rs:88` @ f3134cb2 | R1:R1-E017 |
| E118 | DIGEST-ART | The plan requires exactly one `UuTerm` of three admissible forms on decision-facing claims | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:829` @ f3134cb2 | R1:R1-E018 |
| E119 | DIGEST-ART | `verify_uu_slot_for_decision` refuses only an empty term list on non-KnownKnown claims | `franken_mining/crates/fmine-claim/src/lib.rs:596` @ f3134cb2 | R1:R1-E019 |
| E120 | DIGEST-ART | The plan says the four flags are always false and the envelope has no setter (INV-002) | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6745` @ f3134cb2 | R1:R1-E020 |
| E121 | DIGEST-ART | The flags are emitted from a string literal `FLAGS_JSON` | `franken_mining/crates/fmine-cli/src/lib.rs:334` @ f3134cb2 | R1:R1-E021 |
| E122 | DIGEST-ART | Exit code 1 is never emitted, by plan | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6765` @ f3134cb2 | R1:R1-E022 |
| E123 | DIGEST-ART | `ScoringHarness::new(seed_root, harness_tag)` is public | `franken_mining/crates/fmine-gen/src/harness.rs:85` @ f3134cb2 | R1:R1-E023 |
| E124 | DIGEST-ART | `SealedTruth::seed_root()` is a public const fn | `franken_mining/crates/fmine-gen/src/seal.rs:112` @ f3134cb2 | R1:R1-E024 |
| E125 | DIGEST-ART | `SealKey::mint` derives the key from only seed_root and harness_tag | `franken_mining/crates/fmine-gen/src/seal.rs:55` @ f3134cb2 | R1:R1-E025 |
| E126 | DIGEST-ART | `MisspecKind` has five variants (WrongVariogram … BiasedCapexProcess) | `franken_mining/crates/fmine-gen/src/worlds.rs:17` @ f3134cb2 | R1:R1-E026 |
| E127 | DIGEST-ART | `WorldCondition` is CorrectlySpecified, Misspecified(MisspecKind) or IdentifiabilityProbe | `franken_mining/crates/fmine-gen/src/worlds.rs:27` @ f3134cb2 | R1:R1-E027 |
| E128 | DIGEST-ART | verbs.toml has 105 `[[verb]]` rows, 27 with mutates_authority = true | `franken_mining/registries/verbs.toml` @ f3134cb2 (count) | R1:R1-E028 |
| E129 | DIGEST-ART | refusals.toml has 33 `[[refusal]]` rows | `franken_mining/registries/refusals.toml` @ f3134cb2 (count) | R1:R1-E029 |
| E130 | DIGEST-ART | The owner authorized a LOC-budget change by writing that LOC budgets "are dumb" | `franken_mining/docs/delivery/BUDGET-AMEND-017-fmine-cli.md:34` @ f3134cb2 | R1:R1-E030 |
| E131 | DIGEST-ART | The fmine-cli budget row reads planned_loc = 54000 in the registry | `franken_mining/registries/loc_budget.toml:460` @ f3134cb2 | R1:R1-E031 |
| E132 | DIGEST-ART | GATE-PLUMB-E3: switching the e-processes off left coverage in band, so an alarm requirement of ≥ 190/200 was added (observed 196) | `franken_mining/docs/delivery/GATE-PLUMB-E3.md:55` @ f3134cb2 | R1:R1-E032 |
| E133 | DIGEST-ART | GATE-PLUMB-E3 dispersion regime: layered coverage 0.80395 vs global posterior 0.58312 (FAIL) | `franken_mining/docs/delivery/GATE-PLUMB-E3.md:51` @ f3134cb2 | R1:R1-E033 |
| E134 | DIGEST-ART | fsqlite FTS5: a MATCH with 100 hits takes 59 ms at 10⁵ rows and 0.67 s at 10⁶ | `franken_mining/docs/delivery/INT-FSQL-001.md:78` @ f3134cb2 | R1:R1-E034 |
| E135 | DIGEST-ART | GATE-DET-01 pins 18 BitwisePortable families across 14 crates | `franken_mining/docs/delivery/GATE-DET-01.md:8` @ f3134cb2 | R1:R1-E035 |
| E136 | DIGEST-ART | The threat model says mining record times are whatever the host clock says (T9) | `franken_mining/docs/security/THREAT-MODEL-M0.md:62` @ f3134cb2 | R1:R1-E036 |
| E137 | DIGEST-ART | Authority tokens are first-party HMAC-SHA256 macaroons | `franken_mining/crates/fmine-authz/src/macaroon.rs:3` @ f3134cb2 | R1:R1-E037 |
| E138 | DIGEST-ART | The FD-FMD-00 suite pin is "OPEN" | `franken_mining/franken-stack.lock:148` @ f3134cb2 | R1:R1-E038 |
| E139 | DIGEST-ART | Median time to alarm is about 26 months when 80% coverage slips to about 58% | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1001` @ f3134cb2 | R1:R1-E039 |
| E140 | DIGEST-ART | GATE-ROBOT-01: a fresh agent with only robot-docs completes 20 tasks, ≥ 18 correct, 0 authority writes | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6866` @ f3134cb2 | R1:R1-E040 |
| E141 | DIGEST-ART | NONGOAL-002: no write conduit to ISA-95 Levels 0–2 exists or will exist | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:426` @ f3134cb2 | R1:R1-E041 |
| E142 | DIGEST-ART | Appendix K: the Barrick figures came from an in-code stand-in, and missing files were silently replaced with exit 0 | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:9263` @ f3134cb2 | R1:R1-E042 |
| E143 | DIGEST-ART | Appendix K: 87 closed beads shared one close reason and were closed within 12 seconds | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:9266` @ f3134cb2 | R1:R1-E043 |
| E144 | DIGEST-ART | Appendix K: INT records said PASS while no external crate was in the build graph | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:9267` @ f3134cb2 | R1:R1-E044 |
| E145 | DIGEST-ART | The mining plan's crate map is "59 crates, 7 layers" | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6426` @ f3134cb2 | R1:R1-E045 |
| E146 | DIGEST-ART | The plan states "There is never a silent retrain" | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1053` @ f3134cb2 | R1:R1-E046 |
| E147 | DIGEST-ART | GATE-GEN-01: a test that reads truth outside the scoring harness fails CI | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:7268` @ f3134cb2 | R1:R1-E047 |
| E148 | DIGEST-ART | The plan's UU form 3 uses `fs_evidence::uncertainty::FlippingUnknown` | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:845` @ f3134cb2 | R1:R1-E048 |
| E149 | DIGEST-ART | frankensim defines `pub struct FlippingUnknown` | `frankensim/crates/fs-evidence/src/uncertainty.rs:847` @ 1db0c11699 | R1:R1-E049 |
| E150 | DIGEST-ART | frankensim defines `pub struct UnknownPlausibilityBound` | `frankensim/crates/fs-evidence/src/uncertainty.rs:788` @ 1db0c11699 | R1:R1-E050 |
| E151 | DIGEST-ART | fs-eproc defines `BettingEProcess` (line 60) and `PairwiseRace` (line 171) | `frankensim/crates/fs-eproc/src/lib.rs:60` @ 1db0c11699 | R1:R1-E051 |
| E152 | DIGEST-ART | fs-eproc provides `e_benjamini_hochberg` | `frankensim/crates/fs-eproc/src/lib.rs:483` @ 1db0c11699 | R1:R1-E052 |
| E153 | DIGEST-ART | fs-matdb holds "typed property claims with validity domains, uncertainty, and receipts" | `frankensim/crates/fs-matdb/Cargo.toml:8` @ 1db0c11699 | R1:R1-E053 |
| E154 | DIGEST-ART | asupersync HEAD is version 0.7.0 | `asupersync/Cargo.toml:24` @ 22b64e628 | R1:R1-E054 |
| E155 | DIGEST-ART | franken_accounting pins asupersync =0.5.0 at git rev 78b64636 | `franken_accounting/Cargo.toml:64` @ 455fd0fd | R1:R1-E055 |
| E156 | DIGEST-ART | fastmcp_rust pins asupersync =0.6.2 | `fastmcp_rust/Cargo.toml:44` @ 83e91863 | R1:R1-E056 |
| E157 | DIGEST-ART | frankensqlite depends on asupersync 0.7.0 | `frankensqlite/Cargo.toml:216` @ 17176dfe4 | R1:R1-E057 |
| E158 | DIGEST-ART | frankenscipy depends on asupersync 0.7.0 | `frankenscipy/Cargo.toml:55` @ f16c708bc | R1:R1-E058 |
| E159 | DIGEST-ART | frankentui's runtime takes asupersync 0.7.0 as an optional dependency | `frankentui/crates/ftui-runtime/Cargo.toml:82` @ 0cfce8dd | R1:R1-E059 |
| E160 | DIGEST-ART | Forestry L1: bind work to the wedge with milestone-locked allowlists (GATE-SCOPE-01) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:551` (wt 2026-11-28) | R1:R1-E060 |
| E161 | DIGEST-ART | Forestry's confirmation alpha spending is α_i = α/[i(i+1)] | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:343` (wt 2026-11-28) | R1:R1-E061 |
| E162 | DIGEST-ART | Forestry: 14 null requests without spending give a 51.23% false promotion | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:5538` (wt 2026-11-28) | R1:R1-E062 |
| E163 | DIGEST-ART | Forestry: α_i spending over 200 fresh requests gives 4.86% (bound 4.98%) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:5539` (wt 2026-11-28) | R1:R1-E063 |
| E164 | DIGEST-ART | Forestry: fixed-n one-sided α = 0.05, power 0.8 gives n = 6.18/δ² (δ = 0.2 → 155) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1190` (wt 2026-11-28) | R1:R1-E064 |
| E165 | DIGEST-ART | Forestry: lane n_eff = periods × m/(1 + (m − 1)ρ) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1202` (wt 2026-11-28) | R1:R1-E065 |
| E166 | DIGEST-ART | Forestry NL-12: hindcast scores yield HindcastOnly, never Calibrated | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:726` (wt 2026-11-28) | R1:R1-E066 |
| E167 | DIGEST-ART | Forestry's NoClaimFlags is zero-sized and serializes six constant false fields | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1484` (wt 2026-11-28) | R1:R1-E067 |
| E168 | DIGEST-ART | Forestry promotion is intersection-union with non-inferiority against BL-2 (ADR-GYM-07) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:241` (wt 2026-11-28) | R1:R1-E068 |
| E169 | DIGEST-ART | Forestry runs the sealer under a separate OS user | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1578` (wt 2026-11-28) | R1:R1-E069 |
| E170 | DIGEST-ART | Forestry BET-2: every reachable planted exploit is refused 20 of 20 | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:424` (wt 2026-11-28) | R1:R1-E070 |
| E171 | DIGEST-ART | Forestry dispatch: δ $0.50/t needs 283/343/681 effective loads (SD $3/t) at α = 0.05 / request 1 / request 10 | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:6686` (wt 2026-11-28) | R1:R1-E071 |
| E172 | DIGEST-ART | Forestry: dispatch mandates need a registered effect ≥ $1.50/t or pooled owners | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:6403` (wt 2026-11-28) | R1:R1-E072 |
| E173 | DIGEST-ART | Forestry's autonomy ladder starts at L0 Sim (sealed worlds only) and runs to L4 Delegate | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:6407` (wt 2026-11-28) | R1:R1-E073 |
| E174 | DIGEST-ART | Forestry's V_cont reference grid uses G = 975 cells, H_c = 60, K = 9 | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:2406` (wt 2026-11-28) | R1:R1-E074 |
| E175 | DIGEST-ART | Railroads: "Agents fork belief, never truth" | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:924` (wt 2026-11-28) | R1:R1-E075 |
| E176 | DIGEST-ART | Railroads BET-11: requirements-then-value scoring resists gaming | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:799` (wt 2026-11-28) | R1:R1-E076 |
| E177 | DIGEST-ART | Refining season kinds: Ops 30–90 d, Planning 1–2 yr, Reliability 4–6 yr, Capital 10–20 yr | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:5726` (wt 2026-11-28) | R1:R1-E077 |
| E178 | DIGEST-ART | Refining requires neighbouring cadences to differ by ≥ 4× | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:5736` (wt 2026-11-28) | R1:R1-E078 |
| E179 | DIGEST-ART | Pipelines GATE-GYM-VALIDITY-01: ≥ 8 agents, ρ ≥ 0.5, lower 90% bound above zero | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:2247` (wt 2026-11-28) | R1:R1-E079 |
| E180 | DIGEST-ART | Pipelines designs each family for ≥ 35 resolutions per participant-year | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:2249` (wt 2026-11-28) | R1:R1-E080 |
| E181 | DIGEST-ART | Pipelines cites Skalse et al. (NeurIPS 2022): no non-trivial score is unhackable | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:9309` (wt 2026-11-28) | R1:R1-E081 |
| E182 | DIGEST-ART | Chemistry defines null comparators NULL-0/1/2/R | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:107` (wt 2026-11-28) | R1:R1-E082 |
| E183 | DIGEST-ART | DR1's depleting-quarry DCF states NPV ≈ $114M | DR1:343 | R1:R1-E083 |
| E184 | DIGEST-ART | Recomputed under DR1:343's stated inputs (end-of-year, 10%), NPV = $104.07M, or $109.85M with land; DR1 omits the $10M t = 0 development | DR1:343; recomputation 2026-11-28 | R1:R1-E084 |
| E185 | DIGEST-ART | Delivered cost: quarry A $24.72/t beats quarry B $25.60/t despite a $2/t higher gate price | DR1:332; recomputed | R1:R1-E085 |
| E186 | DIGEST-ART | Haul at $110/h, 24 t, 35 mph, 0.5 h fixed: $4.91, $7.53, $12.77 per t at 10, 20, 40 miles | DR2:142; recomputed | R1:R1-E086 |
| E187 | DIGEST-ART | DR1 names five incentive pathologies (tons, average price, EBITDA, unit cost, short-term return) | DR1:220 | R1:R1-E087 |
| E188 | DIGEST-ART | DR1 lists three accounting errors, including overproducing inventory to lower absorbed cost | DR1:132 | R1:R1-E088 |
| E189 | DIGEST-ART | DR1 says every per-ton statistic must state its denominator (five bases) | DR1:365 | R1:R1-E089 |
| E190 | EXTERNAL-UNVERIFIED | USGS estimates aggregate production partly from MSHA hours for nonrespondents | DR1:257 | R1:R1-E090 |
| E191 | DIGEST-ART | DR1 lists traps: DOT bid prices include trucking and margin; hours are not tonnage; stockpile is not sales | DR1:261 | R1:R1-E091 |
| E192 | DIGEST-EXT | MSHA OGI: M/NM operators are not required to report production; files refresh every Friday | https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp (accessed 2026-11-28) | R1:R1-E092 |
| E193 | DIGEST-EXT | The USGS crushed stone page lists the 2026 Q2 quarterly MIS as the most recent | https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information (accessed 2026-11-28) | R1:R1-E093 |
| E194 | DIGEST-EXT | BLS WPU1321 is monthly, base 1982, and its latest observation is Oct 2026 (preliminary) | https://data.bls.gov/timeseries/WPU1321 (accessed 2026-11-28) | R1:R1-E094 |
| E195 | DIGEST-EXT | Vulcan Q3 2026: 62.7 Mt shipped vs 64.7 Mt; freight-adjusted ASP $22.84 vs $22.01; +5% mix-adjusted | https://www.sec.gov/Archives/edgar/data/0001396009/000114036126041095/ef20084525_ex99-1.htm (accessed 2026-11-28) | R1:R1-E095 |
| E196 | DIGEST-ART | Vulcan Q3 2026 cash gross profit was $11.95/t vs $11.84/t; unit cash cost +7%, or $0.72/t; released 2026-10-29 | same URL as R1-E095 (accessed 2026-11-28) | R1:R1-E096 |
| E197 | EXTERNAL-UNVERIFIED | CRH completed its $8.5B acquisition of Arcosa on 2026-10-23 | DR1:23 | R1:R1-E097 |
| E198 | EXTERNAL-UNVERIFIED | Quikrete took Summit Materials private in 2025 at about $11.5B EV | DR2:81 | R1:R1-E098 |
| E199 | DIGEST-ART | Vulcan's 16.6 Bt reserves against 227.7 Mt of 2025 production is about 73 years | DR2:152; recomputed 72.9 | R1:R1-E099 |
| E200 | DIGEST-ART | DR2 lists antitrust controls among the risks of dynamic quote and pricing AI | DR2:282 | R1:R1-E100 |

## Part B — Model project domain subsystems and aggregates analogues; reusable mining code

Source report: `planning/research/R2_mining_subsystems_to_aggregates_analogues.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E201 | DIGEST-ART | The Lodestar rule reads "Cover enters detection (q) and economics, never existence (λ)." | FMP:1199 | R2:R2A-001 |
| E202 | DIGEST-ART | Corebox `AssayResult` defines "method = measurand" and says different methods measure different things. | FMP:1507 | R2:R2A-002 |
| E203 | DIGEST-ART | The Corebox measurement table lists drone/LiDAR stockpile surveys with registration accuracy, bulking factor and base-surface uncertainty, routed to Touchstone. | FMP:1621 | R2:R2A-003 |
| E204 | DIGEST-ART | Strata's `Additivity` enum has six variants: Extensive, MassWeighted, VolumeWeighted, NonAdditive{blend}, Ordinal, Categorical. | FMP:1714 | R2:R2A-004 |
| E205 | DIGEST-ART | Strata refuses naive averaging of non-additive variables. | FMP:1768 | R2:R2A-005 |
| E206 | DIGEST-ART | The mining plan states that the matdb seed corpus has no rock, ore, soil or tailings bundles. | FMP:1910 | R2:R2A-006 |
| E207 | DIGEST-ART | INV-002 fixes four flags (`reserve_disclosure_claim`, `execution_authorized`, `geotechnical_signoff`, `regulatory_compliance_claim`) to false in every envelope. | FMP:602 | R2:R2A-007 |
| E208 | DIGEST-ART | NL-1 says a derived claim's colour never exceeds its weakest input. | FMP:662 | R2:R2A-008 |
| E209 | DIGEST-ART | Highwall states that `geotechnical_signoff` never appears as true. | FMP:2053 | R2:R2A-009 |
| E210 | DIGEST-ART | The plan gives Lane's mine-, mill- and market-limited cut-off formulas with F = δ·V. | FMP:2451–2454 | R2:R2A-010 |
| E211 | DIGEST-ART | Cortez cut-offs reproduce only with the ×0.90718 $/t-to-$/st conversion. | FMP:2461 | R2:R2A-011 |
| E212 | DIGEST-ART | PO-PUSH-15 requires the LP mill-hour dual to equal (f+F)/H in a single-mill toy with endogenous life. | FMP:2553 | R2:R2A-012 |
| E213 | DIGEST-ART | G-PUSH-1 refuses when a safety constraint would be priced. | FMP:2523 | R2:R2A-013 |
| E214 | DIGEST-ART | The plan's Kuz-Ram form is x50 = A·K^−0.8·Q^(1/6)·(115/RWS)^(19/30). | FMP:2721 | R2:R2A-014 |
| E215 | DIGEST-ART | The plan's Swebrec form is P(x) = 1/{1+[ln(x_max/x)/ln(x_max/x50)]^b}. | FMP:2723 | R2:R2A-015 |
| E216 | DIGEST-ART | The plan states that image-based fragmentation methods under-count fines. | FMP:2724–2725 | R2:R2A-016 |
| E217 | DIGEST-ART | The plan states the PPV site law PPV = k·(D/√W)^−β, fitted per monitoring location. | FMP:2735 | R2:R2A-017 |
| E218 | EXTERNAL-UNVERIFIED | A fleet can show 95.7% availability with 28.1% utilization (plan's R7 citation). | FMP:2786 | R2:R2A-018 |
| E219 | DIGEST-ART | The plan defines match factor as (N_trucks × loader cycle)/(N_loaders × truck cycle). | FMP:2813 | R2:R2A-019 |
| E220 | DIGEST-ART | The plan gives the PK wait W = ρs(1 + C_s²)/(2(1 − ρ)) with ρ = λs. | FMP:3042 | R2:R2A-020 |
| E221 | DIGEST-ART | The plan's Bond card is W = 10·Wi·(1/√P80 − 1/√F80) kWh/t and notes that Wi depends on the closing screen. | FMP:3131 | R2:R2A-021 |
| E222 | DIGEST-ART | Crucible stores nameplate and demonstrated capacity as two numbers. | FMP:3233 | R2:R2A-022 |
| E223 | DIGEST-ART | G-CRUC-6 refuses a precision claim when one weightometer stream is both numerator and denominator. | FMP:3300 | R2:R2A-023 |
| E224 | DIGEST-ART | Touchstone R1 is WLS x̂ = x − ΣAᵀ(AΣAᵀ)⁻¹Ax with posterior covariance and χ². | FMP:4002 | R2:R2A-024 |
| E225 | DIGEST-ART | FMINE-REF-104 fires when two biases have posterior abs(corr) > 0.8 and the split is prior-dominated. | FMP:4085 | R2:R2A-025 |
| E226 | DIGEST-ART | GATE-TOUCH-02 targets 85–95% coverage over ≥ 200 replicates and kills outside 80–97%. | FMP:4182 | R2:R2A-026 |
| E227 | DIGEST-ART | NS-10 admits stockpile tonnage only when survey, dispatch and weightometer agree within tolerance; otherwise the state is `conflicted`. | FMP:482–484 | R2:R2A-027 |
| E228 | DIGEST-ART | Bullion's doctrine says "Never fork FA, never build a GL." | FMP:4407 | R2:R2A-028 |
| E229 | EXTERNAL-UNVERIFIED | The plan cites Bertisen & Davis: 63 projects, mean overrun +14%, about half outside ±15%. | FMP:5155 | R2:R2A-029 |
| E230 | DIGEST-ART | M-HELM-8 fires when a KPI's shadow price exceeds 5% of programme E[NAV]. | FMP:5210 | R2:R2A-030 |
| E231 | DIGEST-ART | G-HELM-1 refuses a card when a safety or hard constraint would be priced. | FMP:4907 | R2:R2A-031 |
| E232 | DIGEST-ART | The plan's S-K 1300 row says cut-off grade and price must be disclosed. | FMP:5383 | R2:R2A-032 |
| E233 | DIGEST-ART | G-HALL-4 refuses an S-K 1300 render without cut-off grade and price. | FMP:5563 | R2:R2A-033 |
| E234 | DIGEST-ART | Muster's StatutoryAppointment examples include "quarry manager". | FMP:3754 | R2:R2A-034 |
| E235 | DIGEST-ART | `fmine-plant` UnitKind has exactly five variants: Mill, Classifier, Separator, Mixer, Storage. | fm:crates/fmine-plant/src/flowsheet.rs:63–69 @ f3134cb2 | R2:R2A-035 |
| E236 | DIGEST-ART | `fmine-plant` refuses a channel symbol unless it is 1–2 bytes with an uppercase first letter. | fm:crates/fmine-plant/src/flowsheet.rs:787–792 @ f3134cb2 | R2:R2A-036 |
| E237 | DIGEST-ART | `fmine-flow` accepts any non-empty, trimmed element key up to MAX_ID_BYTES. | fm:crates/fmine-flow/src/balance.rs:495–497 @ f3134cb2 | R2:R2A-037 |
| E238 | DIGEST-ART | `fmine-numerics` reconciliation caps are MAX_OBSERVATIONS = 128 and MAX_CONSTRAINTS = 64. | fm:crates/fmine-numerics/src/reconciliation.rs:28–29 @ f3134cb2 | R2:R2A-038 |
| E239 | DIGEST-ART | `fmine-recon` stockpile defines GRAMS_PER_TROY_OZ = 31.1034768. | fm:crates/fmine-recon/src/stockpile.rs:19 @ f3134cb2 | R2:R2A-039 |
| E240 | DIGEST-ART | `fmine-recon` caps one stockpile trajectory at 48 periods. | fm:crates/fmine-recon/src/stockpile.rs:22 @ f3134cb2 | R2:R2A-040 |
| E241 | DIGEST-ART | The `fmine-recon` stockpile prior state is [dry_tonnes, contained_metal]. | fm:crates/fmine-recon/src/stockpile.rs:24–37 @ f3134cb2 | R2:R2A-041 |
| E242 | DIGEST-ART | `VolumetricSurvey` (H = [1,0]) updates tonnage uncertainty while preserving conditional grade uncertainty. | fm:crates/fmine-recon/src/stockpile.rs:41–47 @ f3134cb2 | R2:R2A-042 |
| E243 | DIGEST-ART | `fmine-recon` defines a `MiningSourceKind` enum for bias sources. | fm:crates/fmine-recon/src/bias.rs:78 @ f3134cb2 | R2:R2A-043 |
| E244 | DIGEST-ART | The `fmine-lp` contract states "No QP, MILP or decomposition". | fm:crates/fmine-lp/CONTRACT.md:274 @ f3134cb2 | R2:R2A-044 |
| E245 | DIGEST-ART | `fmine-econ` hard-codes `Commodity {Au, Cu, Ag, Sn}`. | fm:crates/fmine-econ/src/price_deck.rs:14–19 @ f3134cb2 | R2:R2A-045 |
| E246 | DIGEST-ART | `fmine-capital` caps exact enumeration at 8 candidates and 256 states. | fm:crates/fmine-capital/src/lib.rs:38–39 @ f3134cb2 | R2:R2A-046 |
| E247 | DIGEST-ART | `fmine-capital` KPI metrics accept only gold_aisc, copper_aisc, roce or geo. | fm:crates/fmine-capital/src/model/kpi.rs:37–44 @ f3134cb2 | R2:R2A-047 |
| E248 | DIGEST-ART | `fmine-decide` requires USD for both NPV amounts. | fm:crates/fmine-decide/src/lib.rs:51–56 @ f3134cb2 | R2:R2A-048 |
| E249 | DIGEST-ART | The `fmine-metrics` LMDI is defined on the six-factor AISC identity. | fm:crates/fmine-metrics/src/lmdi.rs:19–31 @ f3134cb2 | R2:R2A-049 |
| E250 | DIGEST-ART | `fmine-metrics` exposes `logarithmic_mean(a, b)`. | fm:crates/fmine-metrics/src/lmdi.rs:128 @ f3134cb2 | R2:R2A-050 |
| E251 | DIGEST-ART | `fmine-io` LAS refuses compressed LAZ and caps input at 2,000,000 points. | fm:crates/fmine-io/src/las.rs:11–12, 29 @ f3134cb2 | R2:R2A-051 |
| E252 | DIGEST-ART | `fmine-geom` `volcert` computes an exact divergence-theorem volume of a certified closed mesh, rounded outward. | fm:crates/fmine-geom/src/lib.rs:15–16 @ f3134cb2 | R2:R2A-052 |
| E253 | DIGEST-ART | `fmine-materials` emits the `frankensim.matdb-manifest.v1` schema. | fm:crates/fmine-materials/src/corpus.rs:21 @ f3134cb2 | R2:R2A-053 |
| E254 | DIGEST-ART | `fmine-gen` defines `SealKey` and `SealedTruth::open`. | fm:crates/fmine-gen/src/seal.rs:50, 123 @ f3134cb2 | R2:R2A-054 |
| E255 | DIGEST-ART | `fmine-optimize/src` contains no module named bz, lag, milp or stoch. | `git ls-tree f3134cb2 crates/fmine-optimize/src` | R2:R2A-055 |
| E256 | DIGEST-ART | The `fmine-plant` contract lists process-model prediction, plant error-model calibration and full P754 reconciliation as remaining gaps. | fm:crates/fmine-plant/CONTRACT.md:158–166 @ f3134cb2 | R2:R2A-056 |
| E257 | DIGEST-ART | The 17 surveyed fmine crates total 269,367 .rs LOC and 1,425 `#[test]` attributes. | loc.py over git ls-tree @ f3134cb2 | R2:R2A-057 |
| E258 | DIGEST-ART | `fmine-plant` has 39,765 .rs LOC and 245 `#[test]` attributes. | loc.py @ f3134cb2 | R2:R2A-058 |
| E259 | DIGEST-ART | `fmine-recon` has 10,171 .rs LOC and 17 `#[test]` attributes. | loc.py @ f3134cb2 | R2:R2A-059 |
| E260 | DIGEST-ART | franken_mining pins `asupersync_pin = "=0.6.2"`. | fm:Cargo.toml:77 @ f3134cb2 | R2:R2A-060 |
| E261 | DIGEST-ART | franken_mining's manifest says `license = "MIT"` while LICENSE line 1 reads "MIT License (with OpenAI/Anthropic Rider)". | fm:Cargo.toml:56; fm:LICENSE:1 @ f3134cb2 | R2:R2A-061 |
| E262 | DIGEST-ART | Mining's lifts registry marks rider acceptability as RISK-17. | fm:registries/lifts.toml:5–6 @ f3134cb2 | R2:R2A-062 |
| E263 | DIGEST-ART | `fmine-numerics/src/sparse.rs` is a lift of frankensim `fs-sparse/src/lib.rs` @ 20463525d. | fm:registries/lifts.toml:65–70 @ f3134cb2 | R2:R2A-063 |
| E264 | DIGEST-ART | No file in frankensim matches granite, limestone, basalt, dolomite, quartzite, traprock or "crushed stone" (case-insensitive word grep). | `git grep` @ 1db0c11699 | R2:R2A-064 |
| E265 | DIGEST-ART | fs-tribo defines `pub struct ArchardLaw`. | fs:crates/fs-tribo/src/lib.rs:1980 @ 1db0c11699 | R2:R2A-065 |
| E266 | DIGEST-ART | frankensim has 195 crate directories under `crates/`. | `git ls-tree -d` @ 1db0c11699 | R2:R2A-066 |
| E267 | DIGEST-ART | FA `UnitKind` has six variants: Currency{iso4217}, Commodity, Share, Time, Count, Custom. | fa:crates/fa-money/src/unit.rs:23–30 @ 455fd0fd | R2:R2A-067 |
| E268 | DIGEST-ART | FA treats Commodity units as balanced and Custom units as single-sided. | fa:crates/fa-money/src/unit.rs:39–40 @ 455fd0fd | R2:R2A-068 |
| E269 | DIGEST-ART | FA's default unit table registers no mass unit (currencies, BTC, ETH, SHARE, HOUR, EACH only). | fa:crates/fa-money/src/unit.rs:183–240 @ 455fd0fd | R2:R2A-069 |
| E270 | DIGEST-ART | asupersync is version 0.7.0. | as:Cargo.toml:24 @ 22b64e628 | R2:R2A-070 |
| E271 | DIGEST-ART | franken_decision defines `LossMatrix`. | as:franken_decision/src/lib.rs:247 @ 22b64e628 | R2:R2A-071 |
| E272 | EXTERNAL-UNVERIFIED | USGS estimates 2025 U.S. crushed-stone production at 1.50 billion metric tons. | DR1:9 | R2:R2A-072 |
| E273 | EXTERNAL-UNVERIFIED | DR1's illustrative plant balance splits 1,000,000 st of feed into 33% premium coarse, 22% intermediate, 21% manufactured sand, 19% base/screenings and 5% loss. | DR1:111–118 | R2:R2A-073 |
| E274 | EXTERNAL-UNVERIFIED | DR1 states that drone volume × assumed bulk density is not a weight observation. | DR1:124 | R2:R2A-074 |
| E275 | EXTERNAL-UNVERIFIED | DR1 gives delivered cost D_i = P_i + (C_truck·T_i + Tolls_i + Detention_i)/Payload_i + Terminal_i. | DR1:71–75 | R2:R2A-075 |
| E276 | DIGEST-ART | DR1's two-quarry example reproduces exactly: A = $24.72/st, B = $25.60/st. | DR1:332 (recomputed) | R2:R2A-076 |
| E277 | DIGEST-ART | DR2's 40-mile haul cost recomputes to $12.77/st against the printed "~$12.70". | DR2:142 (recomputed) | R2:R2A-077 |
| E278 | EXTERNAL-UNVERIFIED | DR1's integration rule: sell internally when downstream incremental contribution plus avoided outside cost exceeds the external contribution forgone. | DR1:180 | R2:R2A-078 |
| E279 | EXTERNAL-UNVERIFIED | DR1 decomposes reserves into seven layers, from owned/leased mineral to product absorbable by the market. | DR1:83–85 | R2:R2A-079 |
| E280 | DIGEST-ART | DR1's reserve bridge gives 178.5 Mst with additive deductions; the same percentages applied multiplicatively give 186.8 Mst. | DR1:89 (recomputed) | R2:R2A-080 |
| E281 | DIGEST-ART | DR1's depleting-quarry NPV ≈ $114m reproduces ($114.07m) only without the stated $10m day-0 development; with it, NPV is $104.07m. | DR1:343 (recomputed, end-year, growth from year 2) | R2:R2A-081 |
| E282 | EXTERNAL-UNVERIFIED | DR1 states that MSHA Form 7000-2 does not publish quarry-level M/NM tonnage. | DR1:255 | R2:R2A-082 |
| E283 | EXTERNAL-UNVERIFIED | DR1 states that USGS estimates nonrespondent production using MSHA hours. | DR1:257 | R2:R2A-083 |
| E284 | DIGEST-ART | DR2 labels Vulcan's $9.46/st as Q3 2026 aggregate gross profit in one place and as 2023 cash gross profit in another. | DR2:15; DR2:226 | R2:R2A-084 |
| E285 | DIGEST-ART | DR1 says CRH completed its Arcosa acquisition on 23 Oct 2026, while DR2 lists Arcosa as a standalone platform. | DR1:23; DR2:80 | R2:R2A-085 |
| E286 | EXTERNAL-UNVERIFIED | DR2 defines quote expected contribution as P(win) × (net price − marginal cost − logistics − opportunity cost of constrained capacity) × tons. | DR2:317 | R2:R2A-086 |
| E287 | EXTERNAL-UNVERIFIED | DR2 says pricing software should use the company's own data and not facilitate competitor information exchange. | DR2:323 | R2:R2A-087 |
| E288 | EXTERNAL-UNVERIFIED | DR2 states that a crusher cannot usually produce only the SKU that is short. | DR2:327 | R2:R2A-088 |
| E289 | EXTERNAL-UNVERIFIED | DR1 says TxDOT samples rated sources at least semiannually and that delivered material can be rejected. | DR1:49 | R2:R2A-089 |
| E290 | DIGEST-ART | DR1's crusher example: a 600→750 tph primary upgrade behind a 520 tph screen gains ≤ 20 tph, ≈ 36,000 st/yr at 1,800 h. | DR1:336 (recomputed) | R2:R2A-090 |
| E291 | DIGEST-ART | DR1's terminal example needs 750,000 st/yr to absorb $3m fixed cost at $4/st. | DR1:156 (recomputed) | R2:R2A-091 |
| E292 | EXTERNAL-UNVERIFIED | MLM's FY2021 10-K prices reserves at the 2021 average selling price per ton by product category and geographic division. | https://sec.gov/Archives/edgar/data/916076/000156459022005965/mlm-10k_20211231.htm (accessed 2026-11-28) | R2:R2A-092 |
| E293 | DIGEST-EXT | A crates.io search for "fquarry" and for "fagg" each returned 0 crates. | https://crates.io/api/v1/crates?q=fquarry ; ?q=fagg (accessed 2026-11-28) | R2:R2A-093 |
| E294 | DIGEST-ART | Forestry R2 marks Kuz-Ram, Swebrec, PPV and Bond as "No" for forestry. | FR2:1126 (working tree 2026-11-28) | R2:R2A-094 |
| E295 | DIGEST-ART | The forestry plan caps the main workspace at ≤ 12 crates through M1 (ADR-SCOPE-02). | FFP:7333 (working tree 2026-11-28) | R2:R2A-095 |

## Part C — FrankenSim and its materials database

Source report: `planning/research/R3_frankensim_matdb_and_aggregates_expansion.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E296 | DIGEST-ART | seed-v1 has 923 tracked entries at HEAD | `git ls-tree --name-only 1db0c11699 data/matdb/seed-v1/ \\| wc -l` = 923 | R3:E01 |
| E297 | DIGEST-ART | 873 of them are pack directories, each with a manifest.tsv | `git ls-tree -d … \\| wc -l` = 873; `grep -c manifest.tsv$` = 873 @ fs@1db0c116 | R3:E02 |
| E298 | DIGEST-ART | The other 50 entries are 49 .md guides plus `instrument-axis-convention.tsv` | `git ls-tree` non-tree entries @ fs@1db0c116 | R3:E03 |
| E299 | DIGEST-ART | seed-v1 holds 6,397 claims: 5,611 scalar, 746 curve, 37 sample, 3 surface2d | awk row-kind count over `seed-v1/*/*.tsv` @ fs@1db0c116 | R3:E04 |
| E300 | DIGEST-ART | 6,218 of 6,397 uncertainty rows (97.2 %) are `unstated`; 172 absolute; 5 relative | awk count of `uncertainty` field 3 @ fs@1db0c116 | R3:E05 |
| E301 | DIGEST-ART | 3,854 of 6,397 claims carry at least one `*known*` validity axis fixed at [0,0] | awk count @ fs@1db0c116 | R3:E06 |
| E302 | DIGEST-ART | Manifest headers: v1 228, v3 637, v5 3, v6 1, v9 4 | first-line count of `seed-v1/*/manifest.tsv` @ fs@1db0c116 | R3:E07 |
| E303 | DIGEST-ART | seed-v1 has 0 constitutive-v1 and 0 kinetics-v1 packs; kitchen-v1 has 116 constitutive-v1 manifests | grep of manifests @ fs@1db0c116 | R3:E08 |
| E304 | DIGEST-ART | No ASTM/AASHTO aggregate test method (C131, C535, C88, C127, C128, C136, C117, C29, C1260, C1293, C1252, D4791, D2419, D6928, D3042, D5821, T96, T327) appears anywhere in data/matdb | `grep -rhoE` over `data/matdb` @ fs@1db0c116 (no matches) | R3:E09 |
| E305 | DIGEST-ART | The only "soundness" in matdb is particleboard `surface_soundness` in MPa | `seed-v1/egger-p5-particleboard-18mm-2026/properties.tsv` @ fs@1db0c116 | R3:E10 |
| E306 | DIGEST-ART | The expansion plan lists asphalt, sand, gravel, clay/soil, granite and limestone as "No dedicated bulk bundles", priority B–C, high effort | `docs/MATERIAL_DATA_EXPANSION_PLAN.md:316` @ fs@1db0c116 | R3:E11 |
| E307 | DIGEST-ART | The granite pack requires `source_test_method_known=0` for its strength claim | `seed-v1/granite-jining-chen-yin-2024/properties.tsv:47` @ fs@1db0c116 | R3:E12 |
| E308 | DIGEST-ART | Granite compressive strength is stored as 156270000 Pa under property `compressive_strength_method_unspecified` | `granite-…/properties.tsv:40`; `manifest.tsv:11` @ fs@1db0c116 | R3:E13 |
| E309 | DIGEST-ART | The granite test refuses `uniaxial-compressive-strength` and `young-modulus-static` queries | `xtask/tests/material_catalog_expansion/solders_minerals.rs:528-543` @ fs@1db0c116 | R3:E14 |
| E310 | DIGEST-ART | Dolomite mineral measured density 2.86 g/cm³ "does not identify a dolostone, limestone aggregate…" | `seed-v1/dolomite-handbook-mineralogy-reference/properties.tsv:2-4` @ fs@1db0c116 | R3:E15 |
| E311 | DIGEST-ART | Calcite crystal pack: "No limestone, marble, cement, aggregate porosity or crystal failure law is inferred" | `seed-v1/calcite-caco3-crystran-reference/properties.tsv:2` @ fs@1db0c116 | R3:E16 |
| E312 | DIGEST-ART | NISTIR 6475 Mixture IV used coarse limestone aggregate 854 kg/m³, w/c 0.57, and reports 51.9 MPa for ST-IV-25-1 | `seed-v1/concrete-nsc-mix-iv-nistir6475/properties.tsv:2-3` @ fs@1db0c116 | R3:E17 |
| E313 | DIGEST-ART | The CFAST normal-weight concrete row is "a CFAST textbook/model input, not a measured specimen" (1.75 W/m/K, 1000 J/kg/K, 2200 kg/m³) | `seed-v1/concrete-normalweight-cfast-sp1041/properties.tsv:3` @ fs@1db0c116 | R3:E18 |
| E314 | DIGEST-ART | Quikrete 5000 fresh density 2242.5 kg/m³ is an ASTM C138 fresh value; 28-d strength 34.4 MPa per C39 | `seed-v1/quikrete-5000-concrete-1007-2022/properties.tsv:3-4` @ fs@1db0c116 | R3:E19 |
| E315 | DIGEST-ART | The compiler accepts manifest headers v1–v9 | `xtask/src/matdb_pack.rs:108-116` @ fs@1db0c116 | R3:E20 |
| E316 | DIGEST-ART | A redistribution record other than `permitted` is refused | `xtask/src/matdb_pack.rs:1221-1227` @ fs@1db0c116 | R3:E21 |
| E317 | DIGEST-ART | Uncertainty kinds are only `unstated`, `absolute`, `relative` | `xtask/src/matdb_pack.rs:2131-2163` @ fs@1db0c116 | R3:E22 |
| E318 | DIGEST-ART | Confidence must be strictly between zero and one | `xtask/src/matdb_pack.rs:2985` @ fs@1db0c116 | R3:E23 |
| E319 | DIGEST-ART | Compiler semantics version is 13 | `xtask/src/matdb_pack.rs:107` @ fs@1db0c116 | R3:E24 |
| E320 | DIGEST-ART | The store refuses only empty licence or redistribution text (no allowlist) | `crates/fs-matdb-store/src/lib.rs:1007-1060` @ fs@1db0c116 | R3:E25 |
| E321 | DIGEST-ART | 461 packs use the `Attributed-Numerical-Facts-Only-No-Source-Document-License` string | awk tally of `license` records @ fs@1db0c116 | R3:E26 |
| E322 | DIGEST-ART | 110 packs use `Work-of-the-US-Government-Public-Use-Permitted` | same tally @ fs@1db0c116 | R3:E27 |
| E323 | DIGEST-ART | `material_answer` always sets a non-empty model card list | `crates/fs-matdb/src/query.rs:1971-1986` @ fs@1db0c116 | R3:E28 |
| E324 | DIGEST-ART | `color_of` gives Estimated for any carded ModelEvidence; Validated awaits "a future typed anchored-source receipt" | `crates/fs-evidence/src/color.rs:728-735` @ fs@1db0c116 | R3:E29 |
| E325 | DIGEST-ART | `Unstated` uncertainty maps to `NumericalCertificate::no_claim()` | `crates/fs-matdb/src/query.rs:1478-1486` @ fs@1db0c116 | R3:E30 |
| E326 | DIGEST-ART | A hardness query must name the complete test, not only its scale | `crates/fs-matdb/src/lib.rs:143` @ fs@1db0c116 | R3:E31 |
| E327 | DIGEST-ART | `constitutive-v1` rows are model / parameter / validity, and "the runtime registry owns parameter physics" | `xtask/src/matdb_pack/constitutive.rs:1-13` @ fs@1db0c116 | R3:E32 |
| E328 | DIGEST-ART | capability-maturity.json has 27 capabilities: 17 at L2, 10 at L1 | parsed `capability-maturity.json` @ fs@1db0c116 | R3:E33 |
| E329 | DIGEST-ART | The maturity note says nothing is L4 or L5 because no external V&V corpus exists | `capability-maturity.json:4` @ fs@1db0c116 | R3:E34 |
| E330 | DIGEST-ART | `thermal.conduction-solve` was demoted L3→L2 on 2026-11-24 | `capability-maturity.json` promotion_events @ fs@1db0c116 | R3:E35 |
| E331 | DIGEST-ART | L4 is the first level at which "validated" may appear in user prose | `docs/MATURITY_LEVELS.md:74` @ fs@1db0c116 | R3:E36 |
| E332 | DIGEST-ART | Neither matdb nor comminution has its own capability-maturity entry | grep of `capability-maturity.json` @ fs@1db0c116 | R3:E37 |
| E333 | DIGEST-ART | Upstream accepted work until Component v1: compile repairs, Components, adapters, kernel slices, card data, oracle tests | `AGENTS.md:262-265` @ fs@1db0c116 | R3:E38 |
| E334 | DIGEST-ART | The Component contract is still v0 | `crates/fs-ports/CONTRACT.md:99` @ fs@1db0c116 | R3:E39 |
| E335 | DIGEST-ART | Enumeration ratchet caps fs-material errors at 303 and traits at 62 | `enumeration-ratchet.json` @ fs@1db0c116 | R3:E40 |
| E336 | DIGEST-ART | Uncompiled Rust source may not land on main; it goes as an UNCOMPILED patch | `AGENTS.md:283-297` @ fs@1db0c116 | R3:E41 |
| E337 | DIGEST-ART | The toolchain is nightly-2026-07-06 and fs-qty uses `generic_const_exprs` | `rust-toolchain.toml`; `crates/fs-qty/src/lib.rs:20` @ fs@1db0c116 | R3:E42 |
| E338 | DIGEST-ART | FrankenSim depends on asupersync by path `../asupersync`, whose working tree is version 0.7.0 | `Cargo.toml:201` @ fs@1db0c116; `asupersync/Cargo.toml` working tree 2026-11-28 | R3:E43 |
| E339 | DIGEST-ART | The Bond card refuses P80 below 70 µm | `crates/fs-material/src/comminution.rs:11,68,199` @ fs@1db0c116 | R3:E44 |
| E340 | DIGEST-ART | The Bond work-index key is ball-mill specific (`bond-ball-mill-work-index-metric-tonne` / `-short-ton`) | `crates/fs-material/src/comminution/source.rs:28-35` @ fs@1db0c116 | R3:E45 |
| E341 | DIGEST-ART | `resolve_bond_ball_mill` takes an explicit `BondSizeDomain` | `comminution/source.rs:143`; `MINING_BOND_WORK_INDEX.md:32-35` @ fs@1db0c116 | R3:E46 |
| E342 | DIGEST-ART | The Joanna pack has 20 claims over 5 observations, e.g. Comp 1 Wi 12.6 kW*h/Mg | `seed-v1/joanna-hosco-sgs-bond-2011/properties.tsv:7`; `xtask/tests/mining_bond_sources.rs:49-50` @ fs@1db0c116 | R3:E47 |
| E343 | DIGEST-ART | The Bond test checks the card against an independent textbook expression 10·Wi(1/√P − 1/√F) | `xtask/tests/mining_bond_sources.rs:130-135` @ fs@1db0c116 | R3:E48 |
| E344 | DIGEST-ART | The JK drop-weight b is converted from (kWh/t)⁻¹ to kg/J via 3600 J/kg per kWh/t | `seed-v1/MINING_DROP_WEIGHT.md:25-28` @ fs@1db0c116 | R3:E49 |
| E345 | DIGEST-ART | `resolve_jk_drop_weight` exists and `energy_for_t10` refuses targets ≥ A | `comminution/drop_weight.rs:223,264`; `MINING_DROP_WEIGHT.md:58-61` @ fs@1db0c116 | R3:E50 |
| E346 | DIGEST-ART | The Austin pack supplies 3 calibrations and 24 claims over six sieve classes 0.850–0.150 mm | `seed-v1/MINING_AUSTIN_GRINDING.md:3-6,25-28` @ fs@1db0c116 | R3:E51 |
| E347 | DIGEST-ART | The PBM uses Poisson uniformization with L1 error ≤ twice the Poisson tail | `crates/fs-material/src/comminution/kinetics.rs:10-16` @ fs@1db0c116 | R3:E52 |
| E348 | DIGEST-ART | `time_to_target` inverts the PBM for a cumulative target and returns no time on ambiguity or exhausted budget | `comminution/kinetics/target.rs:170`; `MINING_AUSTIN_GRINDING.md:91-100` @ fs@1db0c116 | R3:E53 |
| E349 | DIGEST-ART | The closed circuit solves x = f + s·diag(r)·B·x triangularly, with no fixed-point iteration | `crates/fs-material/src/comminution/circuit.rs:1-12` @ fs@1db0c116 | R3:E54 |
| E350 | DIGEST-ART | Continuous-circuit example: full return at 10 kg/s fresh feed gives 33.333333333 kg/s mill feed and 333.333333333 kg hold-up | `seed-v1/MINING_CONTINUOUS_GRINDING_CIRCUIT.md:50-53` @ fs@1db0c116 | R3:E55 |
| E351 | DIGEST-ART | The only classifier law id is `rosin-rammler-water-bypass-classifier` (a cyclone partition) | `crates/fs-material/src/separation.rs:1-27` @ fs@1db0c116 | R3:E56 |
| E352 | DIGEST-ART | The per-pass breakage card admits at most 128 size classes | `crates/fs-material/src/comminution/breakage.rs:22` @ fs@1db0c116 | R3:E57 |
| E353 | DIGEST-ART | No crusher, screen-efficiency, crushing work index or abrasion-index code exists in crates | grep `crusher\\|crushing work index\\|abrasion index` over `crates/*/src` @ fs@1db0c116 (only "crushing" in brittle/foam senses) | R3:E58 |
| E354 | DIGEST-ART | No granular/DEM/repose/hopper/Janssen/stockpile code exists; "granular" and "Janssen" hits are unrelated | grep over `crates/*/src` @ fs@1db0c116 | R3:E59 |
| E355 | DIGEST-ART | `fs-aeroac` "peak particle velocity" is an acoustic observable | `crates/fs-aeroac/src/observation.rs:57` @ fs@1db0c116 | R3:E60 |
| E356 | DIGEST-ART | Deshpande–Fleck porous plasticity "is not an asymmetric soil cap" | `crates/fs-material/src/plastic/porous.rs:13` @ fs@1db0c116 | R3:E61 |
| E357 | DIGEST-ART | The wet-liquid branch is "not … a Richards solver"; saturation is prescribed | `crates/fs-material/src/porous/wet/liquid.rs:10-11` @ fs@1db0c116 | R3:E62 |
| E358 | DIGEST-ART | fs-porous is 1D [S] (3D [F] opt-in), with HACCP no-claims | `crates/fs-porous/CONTRACT.md:214-230` @ fs@1db0c116 | R3:E63 |
| E359 | DIGEST-ART | The slurry module has "no … settling" | `crates/fs-material/src/slurry.rs:3-7` @ fs@1db0c116 | R3:E64 |
| E360 | DIGEST-ART | fs-material slurry has Herschel–Bulkley/Bingham laminar pipe rheology | `crates/fs-material/src/slurry.rs:36` @ fs@1db0c116 | R3:E65 |
| E361 | DIGEST-ART | fs-lbm has regularized Herschel–Bulkley rheology, added 2026-11-02 | `crates/fs-lbm/src/rheology.rs:97`; commit `6cf66ee60e` | R3:E66 |
| E362 | DIGEST-ART | fs-tribo Archard law takes a caller-supplied coefficient with no calibration claim | `crates/fs-tribo/src/lib.rs:1978-1980` @ fs@1db0c116 | R3:E67 |
| E363 | DIGEST-ART | fs-dimine fits power laws by log-linear least squares, Estimated colour, refusing extrapolation | `crates/fs-dimine/src/lib.rs:1-23` @ fs@1db0c116 | R3:E68 |
| E364 | DIGEST-ART | fs-lattice is lattice/infill optimization (L4), not lattice statistics | `crates/fs-lattice/src/lib.rs:1-14` @ fs@1db0c116 | R3:E69 |
| E365 | DIGEST-ART | fs-system exposes `step(dt_max_s, cx)`; fs-ledger exposes `fork` | `crates/fs-system/src/system.rs:4650`; `crates/fs-ledger/src/travel.rs:410` @ fs@1db0c116 | R3:E70 |
| E366 | DIGEST-ART | fs-geocon offers `volume_certified`, a rigorous volume enclosure | `crates/fs-geocon/src/lib.rs:25` @ fs@1db0c116 | R3:E71 |
| E367 | DIGEST-ART | D6: correlation predictions are never promoted by code verification alone | `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:244-251` @ fs@1db0c116 | R3:E72 |
| E368 | DIGEST-ART | "A source citation alone does not automatically make a handbook value Validated" | `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1805-1807` @ fs@1db0c116 | R3:E73 |
| E369 | DIGEST-ART | Field monitoring alone cannot support Validated | `docs/EVIDENCE_PORTFOLIO_DOCTRINE.md:73` @ fs@1db0c116 | R3:E74 |
| E370 | DIGEST-ART | The comminution module did not exist at mining's pin; it was first added 2026-11-02 | `git cat-file -e 20463525d:crates/fs-material/src/comminution.rs` fails; commit `6454d962fe` | R3:E75 |
| E371 | DIGEST-ART | The Bond source pack, resolver and test landed in frankensim commit `197a837fca` on 2026-11-03 | `git show 197a837fca` | R3:E76 |
| E372 | DIGEST-ART | The granite pack was added 2026-10-28 in `8458a5ae38` | `git log --diff-filter=A` @ fs@1db0c116 | R3:E77 |
| E373 | DIGEST-ART | HEAD is 10,907 commits after mining's frankensim pin | `git rev-list --count 20463525d..1db0c11699` | R3:E78 |
| E374 | DIGEST-ART | Mining pins frankensim at `20463525d9` with posture `lift` and fallback KILL-3 | `franken_mining/franken-stack.lock:22-29` @ fm@f3134cb2 | R3:E79 |
| E375 | DIGEST-ART | Mining's lifts.toml has 14 `[[lift]]` and 5 `[[analogue]]` rows | `franken_mining/registries/lifts.toml` @ fm@f3134cb2 | R3:E80 |
| E376 | DIGEST-ART | 4 of the 14 lifted sources changed between the pin and HEAD (det.rs; fs-sparse lib/direct/precond) | blob-id comparison `git rev-parse 20463525d:<p>` vs `1db0c11699:<p>` | R3:E81 |
| E377 | DIGEST-ART | The mining plan states the matdb seed has no rock, ore, soil or tailings bundles | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1910` @ fm@f3134cb2 | R3:E82 |
| E378 | DIGEST-ART | The mining plan states fs-lbm has no Bingham/Herschel–Bulkley | `…FRANKENMINING.md:1942` @ fm@f3134cb2 | R3:E83 |
| E379 | DIGEST-ART | fmine-materials renders JSON with `"schema":"frankensim.matdb-manifest.v1"` | `franken_mining/crates/fmine-materials/src/corpus.rs:21,229-240` @ fm@f3134cb2 | R3:E84 |
| E380 | DIGEST-ART | Mining's UCS card is 22·Is50 ± 12 MPa for Is50 ∈ [1,10] MPa, uncalibrated | `franken_mining/crates/fmine-materials/src/cards.rs:213` @ fm@f3134cb2 | R3:E85 |
| E381 | DIGEST-ART | The chemistry plan forbids writing under `frankensim/data/matdb` (NONGOAL-05) | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:676` (working tree 2026-11-28) | R3:E86 |
| E382 | DIGEST-ART | The chemistry plan emits FrankenSim TSV and checks parity with the pinned xtask | `franken_chemistry/…:5775` (working tree 2026-11-28) | R3:E87 |
| E383 | DIGEST-ART | The chemistry plan asks upstream for a machine-readable licence id (UA-26) | `franken_chemistry/…:5904` (working tree 2026-11-28) | R3:E88 |
| E384 | DIGEST-ART | The TxDOT CRSQC is dated June 30, 2026, and is run under Tex-499-A (AQMP) | TxDOT CRSQC p.1 (fetched 2026-11-28) | R3:E89 |
| E385 | DIGEST-ART | CRSQC sources are sampled at least twice a year and the catalogue is published bi-annually | TxDOT CRSQC p.1 | R3:E90 |
| E386 | DIGEST-ART | CRSQC columns are RSLA, RSSM, RSMD, CA-RSAI, CoTE, FA-RSAI | TxDOT CRSQC p.4-5 legend and Table 1 | R3:E91 |
| E387 | DIGEST-ART | The CRSQC legend defines FA-RSAI as "Coarse Aggregate Rated Source Acid Insoluble" (an apparent erratum) | TxDOT CRSQC p.4 | R3:E92 |
| E388 | DIGEST-ART | CRSQC example row: Alamo Concrete, Weir, 1424603, material 018/061, RSLA 34, RSSM 19*, RSMD 24, CA-RSAI 3, CoTE 4.4 | TxDOT CRSQC Table 1 p.5 | R3:E93 |
| E389 | DIGEST-ART | The CRSQC contains about 204 producer-code rows | count of lines with 7-digit codes in extracted text (approximate) | R3:E94 |
| E390 | EXTERNAL-UNVERIFIED | TxDOT BRSQC legend: SAC, RSLA, RSSM, RSMD; Tex-410-A LA, Tex-411-A Mg soundness | web search snippet of TxDOT BRSQC (2025 edition) | R3:E95 |
| E391 | EXTERNAL-UNVERIFIED | TxDOT Item 3065 estimates MgSO₄ loss as RSSM × MD/RSMD, with project testing if RSSM > 15 | web search snippet of TxDOT SS3065 | R3:E96 |
| E392 | EXTERNAL-UNVERIFIED | C131 (older editions): single-operator CV 2.0 % (d2s 5.7 %), multilab d2s 12.7 % | secondary copies of ASTM C131-03/-06 via search | R3:E97 |
| E393 | EXTERNAL-UNVERIFIED | D6928 calibration aggregate: mean 19.1 % loss, acceptance 17.5–20.7 % | ASTM D6928-03 copy via search | R3:E98 |
| E394 | EXTERNAL-UNVERIFIED | USGS 2025 crushed stone is about 70 % limestone/dolomite, 14 % granite, 6 % traprock, 3 % sandstone/quartzite | DR1:45; DR2:23 | R3:E99 |
| E395 | EXTERNAL-UNVERIFIED | FHWA notes RCA has higher absorption and lower specific gravity than conventional aggregate | DR1:212 | R3:E100 |

## Part D — franken_accounting; accounting and tax rules for aggregates

Source report: `planning/research/R4_franken_accounting_and_aggregates_pack.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E396 | DIGEST-ART | FA has no domain-pack concept | `git grep -i "domain.pack"` empty @ 455fd0fd | R4:E01 |
| E397 | DIGEST-ART | FA anti-goals exclude "a tax engine or a GAAP interpreter" and ERP inventory workflow | franken_accounting/COMPREHENSIVE_PLAN…:49 @ 455fd0fd | R4:E02 |
| E398 | DIGEST-ART | Latest verified README status is RED at 46e48c36 (2026-11-23) | franken_accounting/README.md:16 @ 455fd0fd | R4:E03 |
| E399 | DIGEST-ART | V34 Performance UNPROVEN, 0/20 slo rows active | plan:1598 @ 455fd0fd | R4:E04 |
| E400 | DIGEST-ART | V38 Real-book operability UNPROVEN | plan:1602 @ 455fd0fd | R4:E05 |
| E401 | DIGEST-ART | FA Rust source totals 1,177,197 lines | `git grep -c '' 455fd0fd -- '*.rs'` | R4:E06 |
| E402 | DIGEST-ART | FA has 7,530 test attributes | `git grep -c '#[test…'` @ 455fd0fd | R4:E07 |
| E403 | DIGEST-ART | FA history has 3,404 commits at the pin | `git rev-list --count 455fd0fd` | R4:E08 |
| E404 | DIGEST-ART | FA pins asupersync 78b64636, version 0.5.0 | franken_accounting/franken-stack.lock @ 455fd0fd | R4:E09 |
| E405 | DIGEST-ART | asupersync 22b64e628 is version 0.7.0 | asupersync/Cargo.toml @ 22b64e628 | R4:E10 |
| E406 | DIGEST-ART | 78b64636 is an ancestor of 22b64e628, 4,053 commits earlier | `git merge-base`/`rev-list` in asupersync | R4:E11 |
| E407 | DIGEST-ART | Amount is `{unit: UnitId, mantissa: i128}` | crates/fa-money/src/amount.rs:30–33 @ 455fd0fd | R4:E12 |
| E408 | DIGEST-ART | units.toml registers 13 units (8 currencies, BTC, ETH, SHARE, HOUR, EACH) | registries/units.toml:13–123 @ 455fd0fd | R4:E13 |
| E409 | DIGEST-ART | Conversion laws reference XAU_OZ/OZ/GRAM/KG codes absent from units.toml | registries/conversion_laws.toml:41–76 @ 455fd0fd | R4:E14 |
| E410 | DIGEST-ART | Eight non-entity dimension kinds incl. fund and grant | crates/fa-model/src/ids.rs:444–484 @ 455fd0fd | R4:E15 |
| E411 | DIGEST-ART | Eight REA event kinds; no Custom | crates/fa-model/src/rea.rs:707–716 @ 455fd0fd | R4:E16 |
| E412 | DIGEST-ART | Canon amount nodes: Literal, Resource, Input, Slot, Add, Sub, Scale | crates/fa-canon/src/ir.rs:60–83 @ 455fd0fd | R4:E17 |
| E413 | DIGEST-ART | Canon rules produce only Original or Adjusting | ir.rs:185–188 @ 455fd0fd | R4:E18 |
| E414 | DIGEST-ART | External feed limits 128 rows / 32 legs / 8,192 bytes | crates/fa-journal/src/external_subledger.rs:38–40 @ 455fd0fd | R4:E19 |
| E415 | DIGEST-ART | Kernel feed detail carries `dimensions: Vec<(u32, VId)>` | external_subledger.rs:46–52 @ 455fd0fd | R4:E20 |
| E416 | DIGEST-ART | CLI feed rows admit only source_digest, account, side, amount, entity, party | crates/fa-cli/src/external_subledger.rs:104–115 @ 455fd0fd | R4:E21 |
| E417 | DIGEST-ART | CLI refuses other fields with "unsupported field" | fa-cli/src/external_subledger.rs:60–71 @ 455fd0fd | R4:E22 |
| E418 | DIGEST-ART | Ordinary post legs accept `"dimensions": {"cost_center": …}` for the 8 kinds | README.md:2566 @ 455fd0fd | R4:E23 |
| E419 | DIGEST-ART | Feed review must be `Reviewed` by a principal ≠ document.retrieved_by | external_subledger.rs:354–362 @ 455fd0fd | R4:E24 |
| E420 | DIGEST-ART | Feed summary must equal the complete gross detail fold by account, unit, side, dimensions | external_subledger.rs:341–345 @ 455fd0fd | R4:E25 |
| E421 | DIGEST-ART | fa consolidate posts nothing; cross-book, CTA and posted elims stay with fa-76hy | crates/fa/src/consolidation.rs:1–20 @ 455fd0fd | R4:E26 |
| E422 | DIGEST-ART | Unrealized profit in inventory not eliminated | consolidation.rs:206 @ 455fd0fd | R4:E27 |
| E423 | DIGEST-ART | Goodwill and pre-acquisition RE not modeled | consolidation.rs:209 @ 455fd0fd | R4:E28 |
| E424 | DIGEST-ART | Multi-parent ownership refused | consolidation.rs:366 @ 455fd0fd | R4:E29 |
| E425 | DIGEST-ART | Book-to-book reason codes are a closed enum of nine | crates/fa-statements/src/concordat.rs:45–64 @ 455fd0fd | R4:E30 |
| E426 | DIGEST-ART | Nine rounding laws registered; no TaxAuthority regime law | registries/rounding_laws.toml:12–52 @ 455fd0fd | R4:E31 |
| E427 | DIGEST-ART | TaxAuthority exists only as an IssuedTo audience | crates/fa-journal/src/issuance.rs:80–87 @ 455fd0fd | R4:E32 |
| E428 | DIGEST-ART | Six allocation laws registered | registries/allocation_laws.toml:8–63 @ 455fd0fd | R4:E33 |
| E429 | DIGEST-ART | LIFO admitted for US-GAAP and US-TAX only; refused under IFRS citing IAS 2.25 | registries/lot_laws.toml:25–33 @ 455fd0fd | R4:E34 |
| E430 | DIGEST-ART | Asset schedules are straight-line, ≤1,200 periods, kinds Depreciation and Amortization | crates/fa-model/src/asset_cost.rs:1,18,23–25 @ 455fd0fd | R4:E35 |
| E431 | DIGEST-ART | Asset-schedule terms cannot be amended | crates/fa/src/asset_cost.rs:82 @ 455fd0fd | R4:E36 |
| E432 | DIGEST-ART | No depletion code in FA crates or registries | `git grep -i depletion` @ 455fd0fd | R4:E37 |
| E433 | DIGEST-ART | max_close_run_tasks = 16 | registries/limits.toml:200–201 @ 455fd0fd | R4:E38 |
| E434 | DIGEST-ART | 71 Lantern procedures incl. aging.inventory and expense.capitalization | registries/procedures.toml @ 455fd0fd | R4:E39 |
| E435 | DIGEST-ART | 75 invariant clauses live, 8 dormant | registries/invariants.toml @ 455fd0fd | R4:E40 |
| E436 | DIGEST-ART | 22 document kinds; 5 provenance grades | registries/evidence_policy.toml:42–137 @ 455fd0fd | R4:E41 |
| E437 | DIGEST-ART | Exit codes 0, 2–8; 1 never emitted | plan:2862; registries/exit_codes.toml @ 455fd0fd | R4:E42 |
| E438 | DIGEST-ART | Dry runs consume no idempotency key | README.md:1793 @ 455fd0fd | R4:E43 |
| E439 | DIGEST-ART | File I/O confined to caller's working directory or daemon file root | README.md:1935–1936 @ 455fd0fd | R4:E44 |
| E440 | DIGEST-ART | Invoice lines carry declared tax_amount/tax_account; no rate inferred | README.md:519–524 @ 455fd0fd | R4:E45 |
| E441 | DIGEST-ART | Fixture approvals are "same-harness fixture roles, not independent human audits" | README.md:748 @ 455fd0fd | R4:E46 |
| E442 | DIGEST-ART | Bundles are deterministic; producer and time in detached ProductionReceipt | plan:871 @ 455fd0fd | R4:E47 |
| E443 | DIGEST-ART | V19 SoD PARTIAL, incl. keyless `--as` bypass | plan:1583 @ 455fd0fd | R4:E48 |
| E444 | DIGEST-ART | FM: FA via fad + `fa --json` subprocess, signed outbox, identical bytes and keys | franken_mining/COMPREHENSIVE_PLAN…:4307–4315 @ f3134cb2 | R4:E49 |
| E445 | DIGEST-ART | FM: one summary per (site, flow family, month, book); truck/assay/shift posting prohibited | FM plan:4326–4335 @ f3134cb2 | R4:E50 |
| E446 | DIGEST-ART | FM key grammar `fmine1:<book>:<slot_kind>:<site>:<family \| step>:<period>:g<gen>` | FM plan:4343–4344 @ f3134cb2 | R4:E51 |
| E447 | DIGEST-ART | FM writer model t(n) = 0.118 s + 1.07 ms·n; review ρ 7.5 daily vs 0.25 monthly | FM plan:4699–4713 @ f3134cb2 | R4:E52 |
| E448 | DIGEST-ART | FM 17-part pack table | FM plan:4439–4461 @ f3134cb2 | R4:E53 |
| E449 | DIGEST-ART | FD-FA-00: posture subprocess, pin git:41363acb, confined to fmine-fa-bridge | franken_mining/franken-stack.lock:31–39 @ f3134cb2 | R4:E54 |
| E450 | DIGEST-ART | No fmine-fa-bridge, fmine-metalacct or fmine-acctpack crate exists | `git ls-tree f3134cb2 crates/` | R4:E55 |
| E451 | DIGEST-ART | FM synthetic FA book folds with SHA-256 | crates/fmine-gen/src/fa_book.rs:7,161 @ f3134cb2 | R4:E56 |
| E452 | DIGEST-ART | FF ADR-ACCT-10: fresh working dir per fa call; Unknown reconciled by key | franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:5081–5091 (working tree 2026-11-28) | R4:E57 |
| E453 | DIGEST-ART | FF ADR-FA-05: bridge checks FA revision, binary and exit-table digests every call | FF plan:8224–8229 (working tree 2026-11-28) | R4:E58 |
| E454 | DIGEST-ART | §613(b)(6)(A): 5% for gravel, sand, stone (except stone in (7)) | law.cornell.edu/uscode/text/26/613 (fetched 2026-11-28) | R4:E59 |
| E455 | DIGEST-ART | §613(b)(7): 5% when used as rip rap, ballast, road material, rubble, concrete aggregates, unless sold on bid vs a (3) mineral | same | R4:E60 |
| E456 | DIGEST-ART | §613(a): allowance ≤ 50% of taxable income from the property, computed without depletion and §199A | same | R4:E61 |
| E457 | DIGEST-ART† | §613(b)(7) lists limestone, dolomite, granite, calcium carbonates at 14% | same (agent) | R4:E62 |
| E458 | DIGEST-ART† | Purchased transportation to customer reduces delivered price for gross income from mining | ecfr 26 CFR 1.613-4(e)(2) | R4:E63 |
| E459 | DIGEST-ART† | Hauling to customers is nonmining transportation | 26 CFR 1.613-4(d)(3)(i) | R4:E64 |
| E460 | DIGEST-ART† | Proportionate profits: (mining costs ÷ total costs) × gross sales | 26 CFR 1.613-4(d)(4) | R4:E65 |
| E461 | DIGEST-ART† | §291(a)(2) 20% cutback applies only to iron ore and coal | law.cornell.edu/uscode/text/26/291 | R4:E66 |
| E462 | DIGEST-ART† | 100% bonus permanent for property acquired after 2025-01-19 | 26 USC 168(k); IRS Notice 2026-11 | R4:E67 |
| E463 | DIGEST-ART† | 2026 §179 limit $2,560,000, phase-out above $4,090,000 | Rev. Proc. 2025-32 §4.24 | R4:E68 |
| E464 | DIGEST-ART† | 2026 §448(c) gross-receipts threshold $32,000,000 | Rev. Proc. 2025-32 §4.30 | R4:E69 |
| E465 | DIGEST-ART† | §168(n): "production" excludes activities other than agricultural and chemical production | 26 USC 168(n)(2)(E) | R4:E70 |
| E466 | DIGEST-ART | Vulcan: freight "accounted for as a fulfillment activity"; costs in cost of revenues | VMC FY2025 10-K Note 2 (vmc10k.txt:2888) | R4:E71 |
| E467 | DIGEST-ART | Vulcan consolidated freight & delivery revenues $1,008.3M (2025) | VMC 10-K (vmc10k.txt:2897) | R4:E72 |
| E468 | DIGEST-ART | Vulcan aggregates freight-adjusted revenues $4,985.4M; $21.98/t on 226.8M t | VMC 10-K Item 7 (vmc10k.txt:1670–1680) | R4:E73 |
| E469 | DIGEST-ART | Vulcan segment freight $1,215.2M includes intersegment and remote-site freight eliminated in consolidation | vmc10k.txt:1674–1680 | R4:E74 |
| E470 | DIGEST-ART | Vulcan cash GP $2,568.3M; reported $11.33/t | vmc10k.txt:1690–1705 | R4:E75 |
| E471 | DIGEST-ART | Rounded-input 2,568.3/226.8 = $11.32; consistent tons interval (226.764, 226.781] Mt | computed from E78/E80 (KAT-AGG-14) | R4:E76 |
| E472 | DIGEST-ART | ~80% of Vulcan aggregates shipments go by truck from producing location to customer | vmc10k.txt:532 | R4:E77 |
| E473 | DIGEST-ART | Martin Marietta elected delivery as fulfillment activity, principal, gross | MLM FY2025 10-K Note A (mlm10k.txt:8417) | R4:E78 |
| E474 | DIGEST-ART | Knife River ASP includes freight and delivery and other revenues | KNF 10-K (knf10k.txt:1003); KNF 8-K | R4:E79 |
| E475 | DIGEST-ART† | CRH haulage costs are in SG&A | CRH FY2025 10-K MD&A | R4:E80 |
| E476 | DIGEST-ART | Vulcan uses LIFO for most inventories; reserve $407.8M | vmc10k.txt:2564,2947 | R4:E81 |
| E477 | DIGEST-ART | Martin Marietta reserves finished goods in excess of one year's sales (2-yr avg) | mlm10k.txt:8508 | R4:E82 |
| E478 | DIGEST-ART | Vulcan production-phase stripping inventoried; pre-production capitalized, unit-of-sales | vmc10k.txt:2675–2676 | R4:E83 |
| E479 | DIGEST-ART | Vulcan depletion: unit-of-sales on estimated recoverable units | vmc10k.txt:2589 | R4:E84 |
| E480 | DIGEST-ART | Vulcan: "Mineral leases are exempt from balance sheet recognition" | vmc10k.txt:2584 | R4:E85 |
| E481 | DIGEST-ART | Martin Marietta royalties "prescriptively excluded from the scope of ASC 842"; expense $104M | mlm10k.txt:15766 | R4:E86 |
| E482 | DIGEST-ART | Vulcan aggregates intersegment sales $497.1M at local market prices | vmc10k.txt:2846,3984 | R4:E87 |
| E483 | DIGEST-ART | Knife River: ~35% of 2025 aggregates used internally | knf10k.txt:401 | R4:E88 |
| E484 | DIGEST-ART | Vulcan tax benefit of depletion $(43.1)M, (3.1)% | vmc10k.txt:3258 | R4:E89 |
| E485 | DIGEST-ART | Vulcan VPP: unit-of-sales recognition; purchaser's share excluded from revenue | vmc10k.txt:2904–2910 | R4:E90 |
| E486 | DIGEST-ART† | Vulcan PPA: goodwill primarily represents DTLs from carryover basis | VMC 10-K Note 19 | R4:E91 |
| E487 | DIGEST-ART | S-K 1302(e)(4): QP price current as of fiscal year-end; no trailing average mandated | law.cornell.edu/cfr/text/17/229.1302 | R4:E92 |
| E488 | DIGEST-ART | S-K 1303: summary for ≥2 properties incl. 3-year aggregate production | law.cornell.edu/cfr/text/17/229.1303 | R4:E93 |
| E489 | DIGEST-EXT | MN §298.75: county option, 21.5¢/yd³ or 15¢/t excavated, quarterly | revisor.mn.gov/statutes/cite/298.75 | R4:E94 |
| E490 | DIGEST-EXT | OH 5749.02: 2¢/t sand and gravel and limestone or dolomite; eff. 2025-09-30 | codes.ohio.gov/ohio-revised-code/section-5749.02 | R4:E95 |
| E491 | DIGEST-ART | TX: seller-billed delivery charges taxable even if separately stated | 34 TAC §3.303(a) (Cornell LII) | R4:E96 |
| E492 | DIGEST-ART | CA: separately stated post-sale carrier charges excluded up to cost | CDTFA Reg. 1628(a),(b)(2) | R4:E97 |
| E493 | EXTERNAL-UNVERIFIED | ASC 930-330-25-1: production-phase stripping is an inventory cost | FASB ASC (not retrieved) | R4:E98 |
| E494 | EXTERNAL-UNVERIFIED | ASC 842-10-15-1 excludes leases to explore for or use minerals | FASB ASC (not retrieved) | R4:E99 |
| E495 | DIGEST-ART | Mineral-pack known answers KAT-AGG-01…15 computed exactly | scratchpad kat.py run 2026-11-28 | R4:E100 |

## Part E — asupersync and the franken suite

Source report: `planning/research/R5_asupersync_suite_inventory_for_aggregates.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E496 | DIGEST-ART | asupersync workspace version is 0.7.0, edition 2024 | `asupersync/Cargo.toml:24-25 @ 22b64e628` | R5:E01 |
| E497 | DIGEST-ART | asupersync HEAD is 231 commits past tag v0.7.0 | `git describe` → `v0.7.0-231-g22b64e628 @ 22b64e628` | R5:E02 |
| E498 | DIGEST-ART | asupersync toolchain is nightly-2026-08-31 | `asupersync/rust-toolchain.toml:7 @ 22b64e628` | R5:E03 |
| E499 | DIGEST-ART | crates.io asupersync max version is 0.7.0, published 2026-11-21, not yanked | `crates.io:asupersync` (2026-11-28) | R5:E04 |
| E500 | DIGEST-ART | franken-kernel, franken-evidence, franken-decision, frankenlab and asupersync-macros are on crates.io at 0.7.0 | `crates.io:<each>` (2026-11-28) | R5:E05 |
| E501 | DIGEST-ART | franken-evidence 0.7.0's normal dependencies are only serde and serde_json | `crates.io:franken-evidence/0.7.0/dependencies` | R5:E06 |
| E502 | DIGEST-ART | franken-decision 0.7.0's normal dependencies are franken-evidence, franken-kernel and serde | `crates.io:franken-decision/0.7.0/dependencies` | R5:E07 |
| E503 | DIGEST-ART | The asupersync v0.6.0 changelog says a `Cx<cap::None>` could open a child region and get `Cx<cap::All>` in v0.5.0, and that this was the escalation that was fixed | `asupersync/CHANGELOG.md:776-783 @ 22b64e628` | R5:E08 |
| E504 | DIGEST-ART | The v0.7.0 changelog reports zero removed public items against v0.6.2 | `asupersync/CHANGELOG.md:257 @ 22b64e628` | R5:E09 |
| E505 | DIGEST-ART | asupersync default features include `process` and `service-protocols` | `asupersync/Cargo.toml:143 @ 22b64e628` | R5:E10 |
| E506 | DIGEST-ART | At HEAD, `service-protocols = ["full-runtime"]`; at tag v0.7.0, `service-protocols = []` | `asupersync/Cargo.toml:227 @ 22b64e628`; `git show v0.7.0:Cargo.toml:178` | R5:E11 |
| E507 | DIGEST-ART | The asupersync `sqlite` feature depends on rusqlite | `asupersync/Cargo.toml:385 @ 22b64e628` | R5:E12 |
| E508 | DIGEST-ART | `slim-runtime-profile = ["runtime-core", "native-runtime"]` | `asupersync/Cargo.toml:248 @ 22b64e628`; tag `:199` | R5:E13 |
| E509 | DIGEST-ART | `Cx` is `pub struct Cx<Caps = cap::All>` | `asupersync/src/cx/cx.rs:470 @ 22b64e628` | R5:E14 |
| E510 | DIGEST-ART | `LabConfig` has `seed`, `entropy_seed`, `worker_count`, `max_steps`, `chaos` and `auto_advance_time` fields | `asupersync/src/lab/config.rs:123-167 @ 22b64e628` | R5:E15 |
| E511 | DIGEST-ART | `assert_deterministic_for_seeds` exists | `asupersync/src/lab/oracle/determinism.rs:779 @ 22b64e628` | R5:E16 |
| E512 | DIGEST-ART | `UtcTimestamp` covers years 0000–9999 with no leap seconds and is separate from runtime `Time` | `asupersync/src/time/utc.rs:3-6 @ 22b64e628` | R5:E17 |
| E513 | DIGEST-ART | asupersync's `record` module is internal and not public API | `asupersync/src/record/mod.rs:1-6 @ 22b64e628` | R5:E18 |
| E514 | EXTERNAL-UNVERIFIED | The README says 12 of 24 lab oracles are fed from runtime state | `asupersync/README.md:358-366 @ 22b64e628` | R5:E19 |
| E515 | EXTERNAL-UNVERIFIED | The README reports spawn+join at 4.4–10.7 µs, 12–23× tokio | `asupersync/README.md:1232 @ 22b64e628` | R5:E20 |
| E516 | EXTERNAL-UNVERIFIED | The README says most IO entry points take no `Cx` and check no capability | `asupersync/README.md:55 @ 22b64e628` | R5:E21 |
| E517 | EXTERNAL-UNVERIFIED | The README calls maturity "Experimental, pre-1.0 … no known independent production user" | `asupersync/README.md:549 @ 22b64e628` | R5:E22 |
| E518 | DIGEST-ART | The asupersync beads JSONL shows 722 open, 206 in progress and 31 blocked | `asupersync/.beads/issues.jsonl @ 22b64e628` (mtime 2026-11-27) | R5:E23 |
| E519 | DIGEST-ART | crates.io fsqlite 0.5.1 requires asupersync `^0.6.2` | `crates.io:fsqlite/0.5.1/dependencies` | R5:E24 |
| E520 | DIGEST-ART | crates.io fsqlite-core 0.5.1 requires asupersync `^0.6.2` as a non-optional normal dependency | `crates.io:fsqlite-core/0.5.1/dependencies` | R5:E25 |
| E521 | DIGEST-ART | frankensqlite HEAD declares asupersync 0.7.0, defaults off | `frankensqlite/Cargo.toml:216 @ 17176dfe4` | R5:E26 |
| E522 | DIGEST-ART | frankensqlite tag v0.5.1 declares asupersync 0.6.2 | `git show v0.5.1:Cargo.toml:216` (frankensqlite) | R5:E27 |
| E523 | DIGEST-ART | Commit 2fd94f0f7 (2026-11-27) aligned frankensqlite with asupersync 0.7.0 | `git log -S` in frankensqlite | R5:E28 |
| E524 | EXTERNAL-UNVERIFIED | The frankensqlite README says the write-merge ladder is dormant and same-page conflicts abort and retry | `frankensqlite/README.md:208-216 @ 17176dfe4` | R5:E29 |
| E525 | DIGEST-ART | The fsqlite facade's default features include `native`, which brings asupersync | `frankensqlite/crates/fsqlite/Cargo.toml:47-48 @ 17176dfe4` | R5:E30 |
| E526 | DIGEST-ART | fastmcp-rust 0.14.0 pins asupersync `=0.6.2` | `fastmcp_rust/Cargo.toml:44 @ 83e91863`; `crates.io:fastmcp-rust/0.14.0` | R5:E31 |
| E527 | DIGEST-ART | fastmcp's root `PROTOCOL_VERSION` is 2024-11-05 | `fastmcp_rust/crates/fastmcp-protocol/src/types.rs:20 @ 83e91863` | R5:E32 |
| E528 | DIGEST-ART | frankensearch declares asupersync 0.6.2 | `frankensearch/Cargo.toml:72 @ 59e8cb14` | R5:E33 |
| E529 | DIGEST-ART | fgdb pins asupersync git 3d0151aec `=0.6.0` and is `publish = false` | `frankengraphdb/crates/fgdb/Cargo.toml:6, 12 @ 2be9e1312` | R5:E34 |
| E530 | DIGEST-ART | ftui-runtime's optional asupersync is 0.7.0 | `frankentui/crates/ftui-runtime/Cargo.toml:82 @ 0cfce8dd` | R5:E35 |
| E531 | DIGEST-ART | Mining's stack lock row FD-AS-00 pins asupersync `=0.6.2` at git a5d23e8dd | `franken_mining/franken-stack.lock:11-19 @ f3134cb2` | R5:E36 |
| E532 | DIGEST-ART | Mining plan §26.6 states the runtime is asupersync 0.5.0 | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:5947 @ f3134cb2` | R5:E37 |
| E533 | DIGEST-ART | Mining's `Cargo.toml` patches crates.io asupersync to git rev a5d23e8dd | `franken_mining/Cargo.toml:86-87 @ f3134cb2` | R5:E38 |
| E534 | DIGEST-ART | No fmine crate source outside xtask contains `asupersync::` | grep `crates/*/src @ f3134cb2` | R5:E39 |
| E535 | DIGEST-ART | fsqlite `=0.5.1` is a direct dependency of fmine-projection | `franken_mining/crates/fmine-projection/Cargo.toml:22 @ f3134cb2` | R5:E40 |
| E536 | DIGEST-ART | Mining's `Cargo.lock` has no fsci-*, fnx-*, fp-*, fj-* or fnp-* packages | `franken_mining/Cargo.lock @ f3134cb2` | R5:E41 |
| E537 | DIGEST-ART | `fmined` uses `std::os::unix::net::UnixListener` | `franken_mining/crates/fmine-service/src/socket.rs:7 @ f3134cb2` | R5:E42 |
| E538 | DIGEST-ART | Mining lifted 14 files from frankensim at 20463525d | `franken_mining/registries/lifts.toml @ f3134cb2` | R5:E43 |
| E539 | DIGEST-ART | Mining's `deny.toml` bans tokio, rusqlite, petgraph, arrow and openssl | `franken_mining/deny.toml:262-294 @ f3134cb2` | R5:E44 |
| E540 | DIGEST-ART | Mining's `deny.toml` marks the rider licence "pending RISK-17 owner/counsel decision" | `franken_mining/deny.toml:28 @ f3134cb2` | R5:E45 |
| E541 | DIGEST-ART | Mining's lockfile lists tokio 1.54.1 as a dependency of wasm-bindgen-futures | `franken_mining/Cargo.lock:2491-2497, 2598-2606 @ f3134cb2` | R5:E46 |
| E542 | DIGEST-ART | Mining's xtask checks closures per target because the tokio edge exists only under emscripten cfg | `franken_mining/crates/xtask/src/int_as.rs:228-237 @ f3134cb2` | R5:E47 |
| E543 | DIGEST-ART | fmine-lp is a restarted PDHG (PDLP) LP on sparse CSR | `franken_mining/crates/fmine-lp/Cargo.toml` (description) `@ f3134cb2` | R5:E48 |
| E544 | DIGEST-ART | fmine-flow refuses to assume zero inventory change at stockpile nodes | `franken_mining/crates/fmine-flow/src/balance.rs:377-380 @ f3134cb2` | R5:E49 |
| E545 | DIGEST-ART | fmine-units `Money` stores i128 in 10⁻⁴ units | `franken_mining/crates/fmine-units/src/lib.rs:612-616 @ f3134cb2` | R5:E50 |
| E546 | DIGEST-ART | Forestry L3: "Consume, never fork" became "consume nothing" | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:553` (working tree 2026-11-28) | R5:E51 |
| E547 | DIGEST-ART | Forestry plans asupersync `=0.7.0` with fsqlite `=0.5.1` in a separate ingest closure | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:7107, 7111` (working tree 2026-11-28) | R5:E52 |
| E548 | DIGEST-ART | FA pins asupersync `=0.5.0` at git 78b64636e | `franken_accounting/Cargo.toml:64 @ 455fd0fd` | R5:E53 |
| E549 | DIGEST-ART | FA patches crates.io asupersync to the same rev for fastmcp 0.12.0 | `franken_accounting/Cargo.toml:85, 140-141 @ 455fd0fd` | R5:E54 |
| E550 | DIGEST-ART | FA's README verified status is RED at 46e48c36102d (2026-11-23) | `franken_accounting/README.md:16 @ 455fd0fd` | R5:E55 |
| E551 | DIGEST-ART | FA's CLI binary is named `fa` | `franken_accounting/crates/fa-cli/Cargo.toml:18-19 @ 455fd0fd` | R5:E56 |
| E552 | DIGEST-ART | FA's daemon binary is named `fad` | `franken_accounting/crates/fad/Cargo.toml:17-18 @ 455fd0fd` | R5:E57 |
| E553 | DIGEST-ART | FA refusal codes use the form `FA-REF-nnn` | `franken_accounting/crates/fa-verbs/src/lib.rs:1798 @ 455fd0fd` | R5:E58 |
| E554 | DIGEST-ART | FA defines the format `fa:external-subledger-detail:v1` | `franken_accounting/crates/fa-journal/src/external_subledger.rs:41 @ 455fd0fd` | R5:E59 |
| E555 | DIGEST-ART | FA account roles include `inventory` and `fixed_asset` | `franken_accounting/crates/fa-registry/src/account_roles.rs:192 @ 455fd0fd` | R5:E60 |
| E556 | DIGEST-ART | 326 FA source files reference `asupersync::` | `git grep -l 'asupersync::' 455fd0fd -- crates` | R5:E61 |
| E557 | DIGEST-ART | `network_simplex_int` takes i64 demands, capacities and weights | `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs:799-805 @ 16d42659c` | R5:E62 |
| E558 | DIGEST-ART | `network_simplex_int.rs` has 15 `#[test]` and 1,138 lines at HEAD | `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs @ 16d42659c` | R5:E63 |
| E559 | DIGEST-ART | At tag v0.4.1, `network_simplex_int.rs` has 877 lines and 6 tests | `git show v0.4.1:crates/fnx-algorithms/src/network_simplex_int.rs` | R5:E64 |
| E560 | DIGEST-ART | Commit 23519093f "make native integer simplex overflow-safe" is dated 2026-11-22 | `git log` (franken_networkx) | R5:E65 |
| E561 | DIGEST-ART | crates.io fnx-algorithms 0.4.1 was published 2026-11-21 | `crates.io:fnx-algorithms` | R5:E66 |
| E562 | DIGEST-ART | fnx Dijkstra uses weight 1.0 when a weight is missing, negative or non-finite | `franken_networkx/crates/fnx-algorithms/src/lib.rs:1928-1933 @ 16d42659c` | R5:E67 |
| E563 | DIGEST-ART | fnx Edmonds-Karp capacity helpers default to 1.0 | `franken_networkx/crates/fnx-algorithms/src/lib.rs:11937-11958 @ 16d42659c` | R5:E68 |
| E564 | DIGEST-ART | `multi_source_dijkstra_nearest_source` exists | `franken_networkx/crates/fnx-algorithms/src/lib.rs:1884 @ 16d42659c` | R5:E69 |
| E565 | DIGEST-ART | `shortest_simple_paths` caps results at 1,000 paths | `franken_networkx/crates/fnx-algorithms/src/lib.rs:33865 @ 16d42659c` | R5:E70 |
| E566 | DIGEST-ART | fnx `Graph` stores string-named nodes and `AttrMap` attribute vectors | `franken_networkx/crates/fnx-classes/src/lib.rs:802`; `fnx-runtime/src/lib.rs:213-220 @ 16d42659c` | R5:E71 |
| E567 | EXTERNAL-UNVERIFIED | The fnx coverage doc says "present" means signature parity, not behavioural conformance | `franken_networkx/docs/coverage.md:13 @ 16d42659c` | R5:E72 |
| E568 | DIGEST-ART | fsci `linprog` takes dense `&[Vec<f64>]` constraint matrices | `frankenscipy/crates/fsci-opt/src/linprog.rs:208-216 @ f16c708bc` | R5:E73 |
| E569 | DIGEST-ART | fsci `linprog` has no presolve | `frankenscipy/crates/fsci-opt/src/linprog.rs:38-39 @ f16c708bc` | R5:E74 |
| E570 | DIGEST-ART | fsci `milp` defaults to a maximum of 2,048 nodes | `frankenscipy/crates/fsci-opt/src/lib.rs:1800 @ f16c708bc` | R5:E75 |
| E571 | DIGEST-ART | fsci `milp` branches on the first fractional integer variable | `frankenscipy/crates/fsci-opt/src/lib.rs:1945-1966 @ f16c708bc` | R5:E76 |
| E572 | DIGEST-ART | The largest fsci linprog differential case has 50 variables | `frankenscipy/crates/fsci-conformance/tests/diff_opt_linprog_highs.rs:447 @ f16c708bc` | R5:E77 |
| E573 | DIGEST-ART | fsci-sparse `maximum_flow` uses SciPy's int32 capacity arithmetic | `frankenscipy/crates/fsci-sparse/src/linalg.rs:44525-44541 @ f16c708bc` | R5:E78 |
| E574 | DIGEST-ART | `MAX_RBF_POINTS = 4096` | `frankenscipy/crates/fsci-interpolate/src/lib.rs:6500 @ f16c708bc` | R5:E79 |
| E575 | DIGEST-ART | `fit_mle_censored` exists in fsci-stats and is present at tag v0.5.1 | `frankenscipy/crates/fsci-stats/src/mle.rs:2889 @ f16c708bc`; `git show v0.5.1:…` | R5:E80 |
| E576 | DIGEST-ART | fsci-spatial source contains no haversine | grep `frankenscipy/crates/fsci-spatial/src @ f16c708bc` | R5:E81 |
| E577 | DIGEST-ART | fsci-linalg and fsci-spatial require `#![feature(portable_simd)]` | `frankenscipy/crates/fsci-linalg/src/lib.rs:1`, `fsci-spatial/src/lib.rs:1 @ f16c708bc` | R5:E82 |
| E578 | DIGEST-ART | The frankenscipy workspace version is 0.5.2 while crates.io has 0.5.1 | `frankenscipy/Cargo.toml:28 @ f16c708bc`; `crates.io:fsci-opt` | R5:E83 |
| E579 | DIGEST-ART | frankenscipy declares `license = "MIT"` while its LICENSE carries the rider | `frankenscipy/Cargo.toml:29`; `frankenscipy/LICENSE:1 @ f16c708bc` | R5:E84 |
| E580 | DIGEST-ART | frankensim's toolchain is nightly-2026-07-06 | `frankensim/rust-toolchain.toml:15 @ 1db0c11699` | R5:E85 |
| E581 | DIGEST-ART | frankensim's lock resolves asupersync 0.6.2 and 0.7.0 | `frankensim/Cargo.lock:117-119, 169-170 @ 1db0c11699` | R5:E86 |
| E582 | DIGEST-ART | fs-qty requires `generic_const_exprs` | `frankensim/crates/fs-qty/src/lib.rs:20 @ 1db0c11699` | R5:E87 |
| E583 | DIGEST-ART | fs-matdb `PropertyKey` is a free-form name plus a quantity spec | `frankensim/crates/fs-matdb/src/lib.rs:581-603 @ 1db0c11699` | R5:E88 |
| E584 | DIGEST-ART | frankensim's capability registry has 27 capabilities: 10 at L1, 17 at L2 | `frankensim/capability-maturity.json @ 1db0c11699` | R5:E89 |
| E585 | DIGEST-ART | The fdgr README says sparse and dense reconstruction and metric pose are not yet claimed | `franken_drone_geometry_reconstruction/README.md:7 @ db45703` | R5:E90 |
| E586 | DIGEST-ART | The franken_railroads plan states that no code exists | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:13` (working tree 2026-11-28) | R5:E91 |
| E587 | DIGEST-ART | The frr `TariffItem` rate basis includes PerTon, and `DemurrageRule` cites 49 CFR Part 1333 | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:9198-9220` (working tree 2026-11-28) | R5:E92 |
| E588 | DIGEST-ART | fdis `Money` is i128 minor units plus currency | `franken_distributor/crates/fdis-types/src/lib.rs:1422-1426 @ 02222df` | R5:E93 |
| E589 | DIGEST-ART | fdis `Uom` has no ton or cubic-yard unit | `franken_distributor/crates/fdis-types/src/quantity.rs:63-85 @ 02222df` | R5:E94 |
| E590 | DIGEST-ART | sec_full_text_search_api imports `openai` | `sec_full_text_search_api/sec_agent_server.py:55 @ a329272` | R5:E95 |
| E591 | DIGEST-ART | The asupersync rider includes "evaluation harness" in "use" and denies rights to Restricted Parties | `asupersync/LICENSE:18-39 @ 22b64e628` | R5:E96 |
| E592 | DIGEST-ART | crates.io returns 404 for fagg, fagg-core, faggr, fagr, fstone, fquarry and fagx | `crates.io:<each>` (2026-11-28) | R5:E97 |
| E593 | DIGEST-ART | crates.io names `fa` and `fad` are owned by unrelated projects | `crates.io:fa` (dtrebbien/fa-rs), `crates.io:fad` (bearcove/fad) | R5:E98 |
| E594 | DIGEST-ART | crates.io returns 404 for fquarryd, fquarry-mcp, fquarry-tui, fquarry-verify and fquarry-cli | `crates.io:<each>` (2026-11-28) | R5:E99 |
| E595 | DIGEST-ART | The chemistry plan places fchem-mcp in its own workspace because fastmcp pins asupersync `=0.6.2` | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:234` (working tree 2026-11-28) | R5:E100 |

## Part F — Technical methods, regulation and the vendor landscape

Source report: `planning/research/R7_technical_methods_and_vendor_landscape.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E596 | DIGEST-EXT | The Eighth Circuit stayed compliance with MSHA's 2024 Silica Rule on 2025-04-11. | https://www.msha.gov/compliance-and-enforcement/compliance-assistance/program-information-bulletins/p26-01 | R7:R7-001 |
| E597 | DIGEST-EXT | MSHA PIB P26-01 was issued 2026-04-09. | same as R7-001 | R7:R7-002 |
| E598 | DIGEST-EXT | Under P26-01, MSHA continues to enforce existing MNM standards 30 CFR 56.5001, 56.5005, 57.5001, 57.5005. | same as R7-001 | R7:R7-003 |
| E599 | DIGEST-EXT | The 2024 rule's MNM part 56/57 amendments had been scheduled to take effect 2026-04-08. | same as R7-001 | R7:R7-004 |
| E600 | DIGEST-EXT | MSHA announced on 2026-11-10 a silica proposal retaining the 50 µg/m³ 8-h TWA PEL. | https://www.safetyandhealthmagazine.com/msha-set-to-publish-updated-proposed-rule-on-silica/ | R7:R7-005 |
| E601 | DIGEST-EXT | The 2026-11 proposal would issue citations only on MSHA's own samples and remove periodic-evaluation sampling. | same as R7-005 | R7:R7-006 |
| E602 | DIGEST-EXT | The 2026-11 proposal's comment period closes January 11, with a virtual hearing on December 15. | same as R7-005 | R7:R7-007 |
| E603 | DIGEST-EXT | NSSGA's silica lawsuit in the 8th Circuit was pending with no reported ruling as of 2026-11-11. | same as R7-005 | R7:R7-008 |
| E604 | DIGEST-ART | DR1 states the MNM silica compliance date as 2026-04-08 without the court stay; it is outdated. | DR1:95 vs R7-001 | R7:R7-009 |
| E605 | DIGEST-EXT | 30 CFR 56.23000 requires a written safety program for surface mobile equipment at surface MNM mines. | https://www.law.cornell.edu/cfr/text/30/56.23000 | R7:R7-010 |
| E606 | DIGEST-EXT | 30 CFR 56.9300 requires berms at least mid-axle height of the largest self-propelled mobile equipment that usually travels the road. | https://www.law.cornell.edu/cfr/text/30/56.9300 | R7:R7-011 |
| E607 | DIGEST-EXT | 30 CFR 816.67 limits PPV to 1.25 in/s at 0–300 ft, 1.00 at 301–5,000 ft, 0.75 beyond 5,000 ft. | https://www.law.cornell.edu/cfr/text/30/816.67 | R7:R7-012 |
| E608 | DIGEST-EXT | 30 CFR 816.67 scaled-distance factors are 50, 55, 65 for those distance bands, with W = (D/Ds)² per 8 ms. | same as R7-012 | R7:R7-013 |
| E609 | DIGEST-EXT | 30 CFR 816.67 airblast limits are 134/133/129 dB peak for 0.1/2/6 Hz flat systems and 105 dBC slow. | same as R7-012 | R7:R7-014 |
| E610 | DIGEST-EXT | 30 CFR 816.67 bars flyrock beyond half the distance to the nearest dwelling or beyond the permit boundary. | same as R7-012 | R7:R7-015 |
| E611 | EXTERNAL-UNVERIFIED | USBM RI 8507 found threshold damage typically at ~2–3 in/s and never below 0.5 in/s. | Johnson Hannen summary (wje.com) via search; Siskind et al. 1980 | R7:R7-016 |
| E612 | DIGEST-EXT | In 12 limestone-quarry blasts, uncalibrated Kuz-Ram over-predicted X50 by 32.6–39.9% vs WipFrag. | Tosun et al. 2014, Arch. Min. Sci. 59(2):477–488, DOI 10.2478/amsc-2014-0034 | R7:R7-017 |
| E613 | DIGEST-EXT | Tosun et al. recalibrated the Kuz-Ram rock-mass coefficient from 0.06 to 0.0383 for that quarry. | same as R7-017 | R7:R7-018 |
| E614 | DIGEST-EXT | Kuznetsov's X50 uses the ANFO-strength term (S_ANFO/115)^(−19/30) and a 0.8 exponent on V0/Qe. | same as R7-017 | R7:R7-019 |
| E615 | DIGEST-EXT | Lilly's rock factor is A = 0.06·(RMD + JF + RDI + HF); practical A is ~7/10/13 for medium-hard/fissured/low-fissure hard rock. | same as R7-017 | R7:R7-020 |
| E616 | EXTERNAL-UNVERIFIED | Kuz-Ram is known to under-predict fines. | Cunningham 2005 "Kuz-Ram 20 years on" via search | R7:R7-021 |
| E617 | EXTERNAL-UNVERIFIED | The Swebrec function is P(x) = 1/{1 + [ln(x_max/x)/ln(x_max/x50)]^b}. | Ouchterlony 2005, Mining Technology 114(1):29–44 | R7:R7-022 |
| E618 | DIGEST-EXT | Typical F80/P80 reduction ratios: primary gyratory 6–8, jaw 3–5, HSI 5–8. | Metso CSH5 §6 (AusIMM PDF) | R7:R7-023 |
| E619 | DIGEST-EXT | Typical F80/P80 reduction ratios: secondary cone 3–4, tertiary cone 2–3.5, VSI 1.5–2 (rock-on-rock) / 1.5–3 (rock-on-anvil). | Metso CSH5 §6 | R7:R7-024 |
| E620 | DIGEST-EXT | Metso recommends no −5 mm feed and max 3% feed moisture for cone crushers. | Metso CSH5 §6 | R7:R7-025 |
| E621 | DIGEST-EXT | Metso rule of thumb: final crushing stage at 100% load, secondary 80%, primary 70%. | Metso CSH5 §6 | R7:R7-026 |
| E622 | DIGEST-EXT | Compressive crushers give best product shape at reduction ratio 1.5–2.5. | Metso CSH5 §6 | R7:R7-027 |
| E623 | DIGEST-EXT | Choke (full-cavity) feed lowers nominal kWh/t and wear g/t and improves shape vs half-full feed. | Metso CSH5 §6 cavity-filling table | R7:R7-028 |
| E624 | DIGEST-EXT | In Metso's granite example, 4–16 mm product flakiness was 29.3% vs 14.0% depending on which stages produced it. | Metso CSH5 §6 | R7:R7-029 |
| E625 | DIGEST-EXT | EN 933-3 flakiness index 10% roughly equals BS 812 flakiness index 12%. | Metso CSH5 | R7:R7-030 |
| E626 | DIGEST-EXT | Metso screen sizing: Area = Qu·S/Qspec with Qspec = A·B·C·D·E·F·G·H·I·J·K·L and S = 1–1.4. | Metso CSH5 §4 | R7:R7-031 |
| E627 | DIGEST-EXT | Metso screen moisture factor L is 1.0 (≤3%), 0.85 (3–5%), 0.7 (6–8%). | Metso CSH5 §4 | R7:R7-032 |
| E628 | DIGEST-EXT | Metso screen efficiency factor J is 1.4 at 70%, 1.0 at 90%, 0.9 at 96% efficiency. | Metso CSH5 §4 | R7:R7-033 |
| E629 | DIGEST-EXT | Metso deck-position factor D is 1, 0.9, 0.8, 0.7 for decks 1–4. | Metso CSH5 §4 | R7:R7-034 |
| E630 | DIGEST-EXT | In Metso's example, +1% yield raises profit 5.2% and +1 point availability raises profit 4.3%. | Metso CSH5 §6 | R7:R7-035 |
| E631 | DIGEST-EXT | Metso states a ten-day stoppage can wipe out the entire annual profit (example plant). | Metso CSH5 §6 | R7:R7-036 |
| E632 | DIGEST-EXT | Bond's law: E = 10·Wi·(1/√P80 − 1/√F80) with P80, F80 in µm. | Metso CSH5 §13 | R7:R7-037 |
| E633 | DIGEST-EXT | Metso's Bond work-index test database: n = 1,432, mean 12.8, sd 5.6. | Metso CSH5 §13 histogram | R7:R7-038 |
| E634 | DIGEST-EXT | Metso's five-case flowsheet example draws 279–389 kW of crusher power at 363,200–468,800 t over 1,600 h. | Metso CSH5 §6 | R7:R7-039 |
| E635 | DERIVATION | Implied crusher-only specific energy in that example is ~1.23–1.33 kWh/t. | derived from R7-039 | R7:R7-040 |
| E636 | DIGEST-EXT | Metso's example cost pie: capital 39%, wear parts 21%, other 15% (energy the remainder). | Metso CSH5 §6 | R7:R7-041 |
| E637 | DIGEST-EXT | A larger drill pattern lowers drilling/blasting cost but raises hammering, loading and crushing cost (Metso dependency table). | Metso CSH5 Table 1 | R7:R7-042 |
| E638 | EXTERNAL-UNVERIFIED | Whiten crusher model: p = (I − C)(I − BC)⁻¹f with classification parameters K1, K2, K3. | Whiten 1972; R. P. King crusher notes (911metallurgist) via search | R7:R7-043 |
| E639 | EXTERNAL-UNVERIFIED | Andersen–Napier-Munn regress K1/K2 on CSS, throughput, F80, liner age and eccentric throw. | MDPI Minerals 14(9):919 abstract; SysCAD help via search | R7:R7-044 |
| E640 | EXTERNAL-UNVERIFIED | Evertsson's 2000 Chalmers PhD "Cone Crusher Performance" models crushing events with selection and breakage functions. | https://research.chalmers.se/publication/759 | R7:R7-045 |
| E641 | EXTERNAL-UNVERIFIED | Evertsson & Bearman 1997 report selection values 0.05 < S < 0.4 linked to stroke/bed-height. | Minerals Eng. 10:199–214 via search | R7:R7-046 |
| E642 | EXTERNAL-UNVERIFIED | Asbjörnsson's 2015 Chalmers PhD "Crushing Plant Dynamics" models wear, conveyors and bins dynamically. | https://research.chalmers.se/publication/224408 | R7:R7-047 |
| E643 | EXTERNAL-UNVERIFIED | AggFlow is supplied by BedRock Software (since 1993) and covers >2,500 equipment models. | aggflow.com; hub-4.com via search | R7:R7-048 |
| E644 | EXTERNAL-UNVERIFIED | Metso's free My Plant Planner (2020) is based on Metso Outotec VPS and Bruno. | engineeringnews.co.za 2020-06-03 via search | R7:R7-049 |
| E645 | EXTERNAL-UNVERIFIED | Limn is an Excel add-in steady-state flowsheet tool, not a dynamic simulator. | OneMine (Leroux & Hardie); Bennett MRes via search | R7:R7-050 |
| E646 | EXTERNAL-UNVERIFIED | Plitt's 1976 hydrocyclone model gives empirical equations for cut size, flow split, throughput and sharpness. | CIM Bull. 69(776) (store.cim.org listing) | R7:R7-051 |
| E647 | EXTERNAL-UNVERIFIED | FHWA estimates at least 159 Mt (175 Mst) of quarry by-products generated per year in the U.S. | https://www.fhwa.dot.gov/publications/research/infrastructure/structures/97148/qbp121.cfm via search | R7:R7-052 |
| E648 | EXTERNAL-UNVERIFIED | Tertiary cone circuits run reduction ratios below 2:1 with generally high circulating loads. | Handbook text via 911metallurgist search snippet | R7:R7-053 |
| E649 | DIGEST-EXT | USGS: 2025 U.S. crushed stone 1.5 Gt worth $27B from ~3,500 quarries. | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf | R7:R7-054 |
| E650 | DIGEST-EXT | USGS: 72% of 2025 crushed stone went to construction aggregate, 17% cement, 6% lime. | same as R7-054 | R7:R7-055 |
| E651 | DIGEST-EXT | USGS: 2025e average unit value of crushed stone $18.50/t vs $13.26/t in 2021. | same as R7-054 | R7:R7-056 |
| E652 | DIGEST-EXT | USGS: 37 Mt of recycled material and 10 Mt of imports in 2025e for crushed stone. | same as R7-054 | R7:R7-057 |
| E653 | DIGEST-EXT | USGS: crushed-stone import sources 2021–24 were Canada 42%, Mexico 23%, Bahamas 15%, Honduras 15%. | same as R7-054 | R7:R7-058 |
| E654 | DIGEST-EXT | USGS: IIJA authorized $56.8B in FY2026 for Federal-aid highways, expiring at end of FY2026. | same as R7-054 | R7:R7-059 |
| E655 | DIGEST-EXT | USGS expects urban aggregate shortages to continue due to zoning and land-development alternatives. | same as R7-054 | R7:R7-060 |
| E656 | DERIVATION | Derived U.S. 2025 construction-aggregate intensity is ≈5.7 t (≈6.3 st) per person per year. | R7-055, DR2:5, Census V2024 ≈340.1M | R7:R7-061 |
| E657 | DIGEST-EXT | Vulcan states no individual mining property is individually material. | VMC-10K-2025 | R7:R7-062 |
| E658 | DIGEST-EXT | Vulcan's 2025 reserves/resources use average price assumptions of ~$14.30–$28.10/t by market. | VMC-10K-2025 | R7:R7-063 |
| E659 | DIGEST-EXT | Vulcan: 13.8 Bt (83%) of 16.6 Bt reserves are on production-stage properties. | VMC-10K-2025 | R7:R7-064 |
| E660 | DIGEST-EXT | Vulcan: 10.5 Bt (63%) of reserves are on owned land and 6.1 Bt (37%) on leased land. | VMC-10K-2025 | R7:R7-065 |
| E661 | DIGEST-EXT | Vulcan reports reserves only where zoning and permits are in place, estimated by internal experts with QP review. | VMC-10K-2025 | R7:R7-066 |
| E662 | DIGEST-EXT | Martin Marietta states no individual quarry or mine is material; reserves average ~85 years at 2025 production. | MLM-10K-2025 | R7:R7-067 |
| E663 | DIGEST-EXT | Martin Marietta reserve tons are net of mining and plant-processing losses and exclude setbacks and plant-configuration areas. | MLM-10K-2025 | R7:R7-068 |
| E664 | DIGEST-EXT | Martin Marietta has drill samples tested by an accredited lab for soundness and abrasion resistance. | MLM-10K-2025 | R7:R7-069 |
| E665 | DIGEST-EXT | S-K 1300 §229.1303 allows summary reserve tables by geographic areas including states or groups of states. | https://www.law.cornell.edu/cfr/text/17/229.1303 | R7:R7-070 |
| E666 | DIGEST-EXT | §229.1303 tables must include properties with ≥10% of combined M&I resources or reserves. | same as R7-070 | R7:R7-071 |
| E667 | DIGEST-EXT | §229.1302 requires a TRS for each material property when first disclosing reserves/resources or after material change. | https://www.law.cornell.edu/cfr/text/17/229.1302 | R7:R7-072 |
| E668 | DIGEST-EXT | §229.1302 requires the reserve price to provide a reasonable basis and be current as of fiscal year-end. | same as R7-072 | R7:R7-073 |
| E669 | DIGEST-EXT | Vulcan: a truck carries 20–25 t; a railcar holds 4–5 truckloads; a barge 65 truckloads; its ocean vessels 2,500 truckloads. | VMC-10K-2025 | R7:R7-074 |
| E670 | DIGEST-EXT | Vulcan: ~80% of aggregates shipments go directly from producing location to customer by truck. | VMC-10K-2025 | R7:R7-075 |
| E671 | DIGEST-EXT | Vulcan: Calica (Mexico) and Puerto Cortés (Honduras) production and sales are halted. | VMC-10K-2025 | R7:R7-076 |
| E672 | DIGEST-EXT | Martin Marietta's Bahamas and Nova Scotia contracts of affreightment are take-or-pay with min/max volumes, expiring 2026 and 2027. | MLM-10K-2025 | R7:R7-077 |
| E673 | DIGEST-EXT | Martin Marietta met its shipping-contract minimum requirements in 2025. | MLM-10K-2025 | R7:R7-078 |
| E674 | DIGEST-EXT | Martin Marietta cites rail risks including congestion, crew, railcar and locomotive availability. | MLM-10K-2025 | R7:R7-079 |
| E675 | DIGEST-EXT | ATRI: 2025 average truck operating cost was $2.336/mi, up 3.4% from $2.260. | https://truckingresearch.org/2026/07/new-atri-report-details-accelerating-costs-and-low-profitability-despite-cuts/ | R7:R7-080 |
| E676 | DIGEST-EXT | ATRI: 2025 cost excluding fuel was $1.854/mi, up 4.2%. | same as R7-080 | R7:R7-081 |
| E677 | DIGEST-EXT | ATRI: tolls (+13.2%), repair and maintenance (+8.6%) and tires (+6.4%) had the largest 2025 increases. | same as R7-080 | R7:R7-082 |
| E678 | DIGEST-EXT | ATRI's 2026 update was released 2026-07-15; the 2025 update was released 2025-07-01. | R7-080; https://truckingresearch.org/2025/07/new-atri-report-shows-trucking-profitability-severly-squeezed-by-high-costs-low-rates/ | R7:R7-083 |
| E679 | EXTERNAL-UNVERIFIED | ATRI's 2024 per-hour operating cost was $90.89 with fuel and $71.57 without. | CDLLife summary via search | R7:R7-084 |
| E680 | DIGEST-EXT | Federal Interstate limits are 20,000 lb single axle, 34,000 lb tandem, 80,000 lb gross, including tolerances. | https://www.law.cornell.edu/uscode/text/23/127 | R7:R7-085 |
| E681 | DIGEST-EXT | The Federal Bridge Formula is W = 500·(LN/(N−1) + 12N + 36). | same as R7-085 | R7:R7-086 |
| E682 | DIGEST-EXT | 23 U.S.C. 127 allows New Hampshire dump-trailer combinations with ≥6 axles up to 99,000 lb. | same as R7-085 | R7:R7-087 |
| E683 | DIGEST-EXT | 23 U.S.C. 127 lets certain Kentucky segments carry vehicles up to 120,000 lb gross. | same as R7-085 | R7:R7-088 |
| E684 | DIGEST-EXT | STB URCS Phase III is an Excel workbook that costs individual rail shipments; latest data year 2024. | https://www.stb.gov/reports-data/uniform-rail-costing-system/ | R7:R7-089 |
| E685 | DIGEST-EXT | The latest STB Public Use Waybill Sample is 2024, and its revenue field may be masked. | https://www.stb.gov/reports-data/waybill/ | R7:R7-090 |
| E686 | DIGEST-EXT | Autonomous Cat trucks went live at Luck Stone's Bull Run in November 2024 and hauled >3.5 Mt by September 2026. | https://www.globalminingreview.com/mining/16092026/luck-stone-builds-on-autonomous-hauling-success-with-caterpillar/ | R7:R7-091 |
| E687 | DIGEST-EXT | On 2026-09-16 Cat and Luck Stone announced two autonomous Cat 775 fleets at Boscobel and Bealeton, Cat's first 775 AHS deployment. | same as R7-091 | R7:R7-092 |
| E688 | DIGEST-EXT | The Cat/Luck Stone 2026 announcement reported no productivity, safety or utilization figures for Bull Run. | same as R7-091 | R7:R7-093 |
| E689 | EXTERNAL-UNVERIFIED | Pronto acquired SafeAI in July 2025. | TechCrunch 2025-07-15; e-mj via search | R7:R7-094 |
| E690 | EXTERNAL-UNVERIFIED | Heidelberg Materials' Lake Bridgeport, TX quarry hauled >2 Mt autonomously with a mixed Cat/Komatsu fleet using Pronto. | BusinessWire 2026-01-15 via search | R7:R7-095 |
| E691 | EXTERNAL-UNVERIFIED | Komatsu and Pronto launched "Komatsu Smart Quarry Autonomous" for quarry-size trucks in August 2025. | BusinessWire 2025-08-07 via search | R7:R7-096 |
| E692 | EXTERNAL-UNVERIFIED | Command Alkon's acquisition of Trimble's Construction Logistics business was completed around 2020-11-02. | thomabravo.com press release via search | R7:R7-097 |
| E693 | EXTERNAL-UNVERIFIED | Libra Systems (Harleysville, PA) became a wholly owned Command Alkon subsidiary in December 2020. | equipmentworld.com; globenewswire 2020-11-20 via search | R7:R7-098 |
| E694 | EXTERNAL-UNVERIFIED | Command Alkon acquired Marcotte Systems in July 2024. | thomabravo.com; cemnet via search | R7:R7-099 |
| E695 | EXTERNAL-UNVERIFIED | Command Alkon announced a $20M investment (Sep 2024) to finish Aggregates and Asphalt Cloud Dispatch and Scale Ticketing. | theasphaltpro.com 2024-09-18 via search | R7:R7-100 |
| E696 | EXTERNAL-UNVERIFIED | Metso Metrics Production Tracker reports conveyor mass flow and Metrics data can feed customer systems via an external API. | https://rockproducts.com/2024/05/06/metso-presents-innovations-technologies-at-agg1/ via search | R7:R7-101 |
| E697 | EXTERNAL-UNVERIFIED | Weir's acquisition of Motion Metrics was announced in November 2021 for an initial ~CAD$150M. | e-mj; heavyequipmentguide.ca via search | R7:R7-102 |
| E698 | DIGEST-EXT | Propeller claims 1–3 cm vertical accuracy and 97–99% volumetric accuracy for stockpile measurement. | https://www.propelleraero.com/workflows/inventory-volume-measurements-workflow/ | R7:R7-103 |
| E699 | EXTERNAL-UNVERIFIED | A coal-stockpile study found UAV-vs-TLS volume deviations of −0.87% to −1.50% with 6 GCPs. | journal.ugm.ac.id (JGST) via search | R7:R7-104 |
| E700 | EXTERNAL-UNVERIFIED | TxDOT AQMP rated sources are sampled and tested at least twice a year. | https://www.txdot.gov/content/dam/docs/division/mtd/mpl/crsqc.pdf via search | R7:R7-105 |
| E701 | EXTERNAL-UNVERIFIED | TxDOT's AQMP does not exempt sources from project-level QA testing. | TxDOT Tex-499-A via search | R7:R7-106 |
| E702 | EXTERNAL-UNVERIFIED | ASTM C33 (C33-01) class 4S coarse aggregate limits: LA abrasion ≤50% and MgSO₄ soundness ≤18%. | iteh C33-01 sample via search | R7:R7-107 |
| E703 | EXTERNAL-UNVERIFIED | ASTM C33 fine aggregate −75 µm limits are 3.0% (abrasion exposure) and 5.0% (other concrete). | iteh C33 samples via search | R7:R7-108 |
| E704 | EXTERNAL-UNVERIFIED | ASTM C1293 concrete-prism expansion limit is 0.04% at one year for aggregate reactivity. | NCHRP 1083D / FHWA ASR materials via search | R7:R7-109 |
| E705 | EXTERNAL-UNVERIFIED | AASHTO T380 miniature concrete prism ≤0.030% at 56 days indicates non-deleteriously reactive aggregate. | https://onlinepubs.trb.org/onlinepubs/nchrp/nchrp_rpt_1083D.pdf via search | R7:R7-110 |
| E706 | EXTERNAL-UNVERIFIED | Strayos reports a 30% reduction in secondary breakage and 25% lower operating cost at one site. | quarrymagazine.com via search (vendor case) | R7:R7-111 |
| E707 | EXTERNAL-UNVERIFIED | Tread's e-ticketing integrates with Command Alkon CONNEX, Sage Intacct and QuickBooks. | forconstructionpros.com via search | R7:R7-112 |
| E708 | EXTERNAL-UNVERIFIED | HaulHub Technologies has raised ~$35M through a Series B per CB Insights. | cbinsights.com via search | R7:R7-113 |
| E709 | DIGEST-EXT | Syverson (2008) describes ready-mix as facing greater transport barriers than almost any other manufacturing industry. | https://www.aeaweb.org/articles?id=10.1257/jep.22.1.217 | R7:R7-114 |
| E710 | EXTERNAL-UNVERIFIED | Miller & Osborne (2014) find spatial price discrimination (freight absorption) in U.S. cement. | RAND J. Econ. 45(2):221–247 | R7:R7-115 |
| E711 | EXTERNAL-UNVERIFIED | Ryan (2012) finds the 1990 CAA Amendments raised sunk entry costs in U.S. cement. | Econometrica 80(3):1019–1061 | R7:R7-116 |
| E712 | EXTERNAL-UNVERIFIED | Salop-circle free-entry firm count is n* = √(t/F) with markup t/n. | Salop 1979, Bell J. Econ. 10(1) | R7:R7-117 |
| E713 | EXTERNAL-UNVERIFIED | Erlang-C mean wait in M/M/c is W_q = P_W/(cμ − λ). | Standard queueing texts (Gross & Harris) | R7:R7-118 |
| E714 | EXTERNAL-UNVERIFIED | A one-lane-mile 12-ft lane with 8-inch base holds ~2,270 short tons at 1.45 st/yd³. | DR1:57–63 | R7:R7-119 |
| E715 | EXTERNAL-UNVERIFIED | Knife River internally consumed ~35% of its 2025 aggregates. | DR1:15; DR2:56 | R7:R7-120 |

## Part G — U.S. federal and national public data

Source report: `planning/research/R6a_us_federal_public_data.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E716 | DIGEST-EXT | MSHA open data are pipe-delimited zipped text files with a header row, "updated every Friday afternoon". The list includes Mines, Controller/Operator History, quarterly and yearly employment/production, contractor files, accidents, inspections, violations, assessed violations and address of record. | https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp (2026-11-28) | R6a:E001 |
| E717 | DIGEST-EXT | `Mines.zip` is 7,323,049 bytes, last modified 2026-11-27 09:07 GMT, and holds 92,143 mine rows (56,405 metal/nonmetal; 35,738 coal). | https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip (2026-11-28; computed) | R6a:E002 |
| E718 | DIGEST-EXT | The MSHA Stone canvass has 2,882 Active and 1,452 Intermittent mine IDs (4,334). Of these, 162 are Facility type and 108 Underground. | same file (computed) | R6a:E003 |
| E719 | DIGEST-EXT | The MSHA SandAndGravel canvass has 2,399 Active and 3,630 Intermittent IDs (6,029): 5,572 SIC 144200 and 457 SIC 144201. 443 more are Temporarily Idled. | same file (computed) | R6a:E004 |
| E720 | DIGEST-EXT | Active/intermittent Stone IDs by primary SIC: 142200 limestone 1,906; 142900 NEC 904; 142300 granite 316; 142902 sandstone 150; 142904 traprock 94; dimension 1411xx 736; cement 97; lime 70. | same file (computed) | R6a:E005 |
| E721 | DIGEST-EXT | `PORTABLE_OPERATION=Y` applies to 2,963 of 6,029 active/intermittent S&G IDs and 1,059 of 4,334 Stone IDs. | same file (computed) | R6a:E006 |
| E722 | DIGEST-EXT | Latitude has 5–6 significant decimals for 3,852 of 4,334 Stone and 5,277 of 6,029 S&G IDs. 99 and 141 have ≤2 decimals; 13 and 45 have none. | same file (computed) | R6a:E007 |
| E723 | DIGEST-EXT | The 10,363 active/intermittent aggregates IDs have 4,828 distinct current controllers. The top 10 controllers hold 15.7% of IDs. Martin Marietta controls 240 Stone IDs, CRH 199, Vulcan 194. | same file (computed) | R6a:E008 |
| E724 | DIGEST-EXT | 30 CFR 50.30 requires Form 7000-2 within 15 days after each quarter, and says each coal-mine operator "shall report coal production". | https://www.law.cornell.edu/cfr/text/30/50.30 (2026-11-28) | R6a:E010 |
| E725 | DIGEST-EXT | The yearly employment definition names the field `ANNUAL_COAL_PRODUCTION`. The data file header uses `CURR_MINE_NM, STATE_ABBR, CALENDAR_YR, ANNUAL_HRS, ANNUAL_COAL_PROD, AVG_ANNUAL_EMPL, C_M_IND`. | https://arlweb.msha.gov/OpenGovernmentData/DataSets/MineSProdYearly_Definition_File.txt ; …/MinesProdYearly.zip (2026-11-28) | R6a:E011 |
| E726 | DIGEST-EXT | Only 113 of 589,105 metal/nonmetal rows in `MinesProdYearly` have a non-null, non-zero coal-production value. | https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdYearly.zip (computed) | R6a:E012 |
| E727 | DIGEST-EXT | 2025 MSHA hours: 10,566 aggregates IDs reported. Stone canvass 146.6 M h; S&G 66.8 M h. Crushed SICs 1422/1423/1429: 99.4 M h across 3,410 IDs. Cement 27.7 M h, lime 7.7 M h, dimension 11.8 M h. | same file (computed) | R6a:E013 |
| E728 | DIGEST-EXT | In 2025 the top 10% of Stone mine IDs held 53.4% of Stone hours and the top 10% of S&G IDs held 51.8%. Median per-ID hours were 13,929 (Stone) and 4,081 (S&G). | same file (computed) | R6a:E014 |
| E729 | UNTESTED | Prior national throughput is about 11–12 t/h for crushed stone (construction-use share of 1.5 Bt ÷ 99.4 M h) and about 13 t/h for S&G (870 Mt ÷ 66.8 M h). Test: state-level fit against USGS MIS totals. | derived from E013, E019, E020 | R6a:E015 |
| E730 | UNTESTED | The median 2026/2025 ratio of annual hours per mine-subunit is 0.75 (n = 19,833), which implies 2026 data run through Q3. Test: max `CAL_QTR` in `MinesProdQuarterly`. | MinesProdYearly.zip (computed) | R6a:E016 |
| E731 | DIGEST-EXT | In 2025 only 3 aggregates mine IDs reported subunit 17, "Independent shops or yards". 9,665 reported pit (03), 1,443 mill (30) and 616 dredge (06). | MinesProdYearly.zip (computed) | R6a:E017 |
| E732 | DIGEST-EXT | The USGS MCS 2026 construction sand and gravel file is `mcs2026-sand-gravel.pdf`; `…-sand-gravel-construction.pdf` returns 404. | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf (2026-11-28) | R6a:E018 |
| E733 | DIGEST-EXT | MCS 2026 crushed stone (2025e): 1.5 Bt, $27 B, about 1,400 companies, 3,500 quarries, more than 180 yards. Uses: 72% aggregate, 17% cement, 6% lime. Unit value $18.50/t. | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf (2026-11-28) | R6a:E019 |
| E734 | DIGEST-EXT | MCS 2026 construction S&G (2025e): 870 Mt, $12.6 B, 3,400 companies, 6,500 pits, more than 200 yards, $14.50/t. 2023 = 967 Mt, 2024e = 880 Mt. Employment "Source: Mine Safety and Health Administration". | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf (2026-11-28) | R6a:E020 |
| E735 | DIGEST-EXT | The USGS Aggregates Time Series (`USGS_Aggregates_Data-1971-2023.xlsx`, posted 2025-04-03) states that NMIC "estimates production data for nonrespondents based on the Mine Safety and Health Administration worker hours". | https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use (2026-11-28) | R6a:E021 |
| E736 | DIGEST-EXT | The same page reports for 2023: 1,322 companies, 3,531 quarries and 389 yards (crushed stone); 3,100 companies, 6,324 pits and 319 yards (construction S&G). | same URL | R6a:E022 |
| E737 | DIGEST-EXT | Time-series coverage: Table 2 state totals 1971–2023; Table 3 type × state 2010–2023; Table 4 end use × state 2010–2022. 1,912 cells are W. | same workbook (computed) | R6a:E023 |
| E738 | DIGEST-EXT | 2022 national end-use shares in Table 4. Crushed stone: unspecified-reported 33%, unspecified-estimated 25%. S&G: 22% and 53%. | same workbook (computed; W cells excluded) | R6a:E024 |
| E739 | DIGEST-EXT | The USGS crushed-stone page links the quarterly MIS files `mis-2026q1-conagg` and `mis-2026q2-conagg` (PDF and XLSX), and Minerals Yearbook 2020–2023 tables-only releases. | https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information (2026-11-28) | R6a:E025 |
| E740 | DIGEST-EXT | MIS Q2 2026 (dated September 2026): crushed stone 413 Mt (+6.8% YoY); S&G 261 Mt (+4.0%); total 674 Mt (+5.7%). The survey relies on "a limited number of producing companies" reporting voluntarily. | https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf (2026-11-28) | R6a:E026 |
| E741 | DIGEST-EXT | Full Minerals Yearbook crushed-stone chapters (PDF) run through 2019. 2020–2023 are "tables-only" xlsx releases. | crushed-stone statistics page (as E025) | R6a:E027 |
| E742 | DIGEST-EXT | The USGS mine-plant file (operations "considered active in 2003") has 6,785 points, including 2,829 Sand and Gravel and 2,190 Crushed Stone. The zip was last modified 2011. | https://mrdata.usgs.gov/mineplant/ (2026-11-28; computed) | R6a:E028 |
| E743 | DIGEST-EXT | The 2026 USGS release "Mines, smelters, refineries, and recycling facilities in the United States" (DOI 10.5066/P1BUPUAM; 2026-08-19) covers over 800 facilities and over 60 commodities. | https://www.usgs.gov/data/mines-smelters-refineries-and-recycling-facilities-united-states (2026-11-28) | R6a:E029 |
| E744 | DIGEST-EXT | MSHA Controller/Operator History has 170,606 rows with controller and operator start and end dates by mine; 85,294 rows are for aggregates mines. | https://arlweb.msha.gov/OpenGovernmentData/DataSets/ControllerOperatorHistory.zip (2026-11-28; computed) | R6a:E030 |
| E745 | DIGEST-EXT | Of the active/intermittent mines whose operator or controller names Arcosa, 31 show current controller CRH PLC and 1 shows Arcosa, Inc. | Mines.zip (computed) | R6a:E031 |
| E746 | DIGEST-EXT | Controller-interval starts on aggregates mines: 1,505 in 2025 and 823 in 2026 to date. | ControllerOperatorHistory.zip (computed) | R6a:E032 |
| E747 | DIGEST-EXT | Mine 3304195 (Petersburg) has concurrent open controller intervals: CRH PLC from 2000-03-01 and from 2003-06-16; Holcim Ltd from 2015-07-10; others. | ControllerOperatorHistory.zip (computed) | R6a:E033 |
| E748 | DIGEST-EXT | USGS shows "completion of the first-ever national baseline of consistent high-resolution elevation data… as of September 30, 2026". | https://www.usgs.gov/3d-elevation-program (2026-11-28) | R6a:E034 |
| E749 | DIGEST-EXT | MRDS: "As of 2011, USGS has ceased systematic updates to MRDS." `mrds-csv.zip` is 23 MB, last modified 2022-08-23. | https://mrdata.usgs.gov/mrds/ (2026-11-28) | R6a:E034a |
| E750 | DIGEST-EXT | SGMC is Horton et al. 2017, ver. 1.1, DOI 10.5066/F7WH2N65, with per-state zips and WMS/WFS. | https://mrdata.usgs.gov/geology/state/ (2026-11-28) | R6a:E035 |
| E751 | DIGEST-EXT | The latest NRCS SDA `sacatalog.saverest` is 2026-10-26 22:17. | https://sdmdataaccess.sc.egov.usda.gov/Tabular/post.rest (2026-11-28; query) | R6a:E036 |
| E752 | DIGEST-EXT | SSURGO national interpretations include "ENG - Construction Materials; Sand Source", "…; Gravel Source", "…; Roadfill" and "…; Topsoil", plus state variants and "ENG - Source of Caliche (TX)". | SDA query on `sainterp`/`cointerp` (2026-11-28) | R6a:E037 |
| E753 | DIGEST-EXT | In MN003 (Anoka Co.), "Gravel Source" component ratings at ruledepth 0 are Fair 6, Poor 146, Not rated 150. "Roadfill" ratings are Good 60, Fair 35, Poor 58, Not rated 149. | SDA query (2026-11-28) | R6a:E038 |
| E754 | DIGEST-EXT | USGS EROS: "Annual NLCD Collection 1.2 is available now", annual since 1985, at 30 m. | https://www.usgs.gov/centers/eros/science/annual-national-land-cover-database (2026-11-28) | R6a:E039 |
| E755 | DIGEST-EXT | The FRS national combined zip is 1,374,821,998 bytes, last modified 2026-11-04. The RI file is 6.2 MB. | https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip (HEAD, 2026-11-28) | R6a:E040 |
| E756 | DIGEST-EXT | ECHO downloads list the weekly ECHO Exporter (392 MB), FRS, ICIS-NPDES and ICIS-Air. The industrial stormwater AIM dataset is fixed at its 2026-04-23 update, with no updates "until the MSGP is reissued". The page was updated 2026-11-20. | https://echo.epa.gov/tools/data-downloads (2026-11-28) | R6a:E041 |
| E757 | DIGEST-EXT | FRS state files include FACILITY, PROGRAM, PROGRAM_GIS, SIC, NAICS, ENVIRONMENTAL_INTEREST and ORGANIZATION files, keyed on `REGISTRY_ID` and `PGM_SYS_ACRNM` + `PGM_SYS_ID`. | https://ordsext.epa.gov/FLA/www3/state_files/state_combined_ri.zip (2026-11-28) | R6a:E042 |
| E758 | DIGEST-EXT | The RI and VT FRS program files contain no MSHA program. Distinct registry IDs with SIC 142x/144x: RI 16, VT 15. MSHA active/intermittent aggregates IDs: RI 37, VT 166. About 17,000 of 28,787 RI program-GIS rows are address-matched geocodes. | state_combined_ri.zip, state_combined_vt.zip; Mines.zip (computed) | R6a:E043 |
| E759 | DIGEST-EXT | The 2021 MSGP expired 2026-02-28 and is administratively continued under APA 558(c) / 40 CFR 122.6. A "Proposed 2026 MSGP" is listed. | https://www.epa.gov/npdes/stormwater-discharges-industrial-activities (2026-11-28) | R6a:E044 |
| E760 | DIGEST-EXT | OSM taginfo (data to 2026-11-28): 255,481 `landuse=quarry` objects worldwide. `resource=aggregate` 17,368; `sand` 4,527; `gravel` 3,038; `limestone` 2,209. | https://taginfo.openstreetmap.org/api/4/tag/stats?key=landuse&value=quarry (2026-11-28) | R6a:E046 |
| E761 | DIGEST-EXT | Overpass U.S.: 19,032 quarry ways and relations. With `resource` 2,927; with `operator` 1,104; with `name` 3,410. `industrial~concrete\\|asphalt` 774; `man_made=works`+`product~concrete\\|asphalt` 98. | https://overpass-api.de/api/interpreter (query 2026-11-28; OSM base 2026-11-28T19:00Z) | R6a:E047 |
| E762 | DIGEST-EXT | 24,361 of 27,648 U.S. `landuse=quarry` nodes carry `gnis:feature_id`. | same (2026-11-28) | R6a:E048 |
| E763 | DIGEST-EXT | Overpass responses state that OSM data are "available under ODbL". | same (2026-11-28) | R6a:E049 |
| E764 | DIGEST-EXT | The latest Overture release is 2026-11-18.0, schema v2.0.0. The next scheduled release is 2026-12-16.0. | https://docs.overturemaps.org/release-calendar/ ; https://stac.overturemaps.org/catalog.json (2026-11-28) | R6a:E049a |
| E765 | DIGEST-EXT | Overture's Base theme is ODbL (© OSM contributors). Places data from Meta and Microsoft are CDLA Permissive 2.0. | https://docs.overturemaps.org/attribution/ (2026-11-28) | R6a:E049b |
| E766 | DIGEST-EXT | EPA's NEI page offers "2023 NEI" under Get Data. The page was last updated 2026-03-26. | https://www.epa.gov/air-emissions-inventories/national-emissions-inventory-nei (2026-11-28) | R6a:E050 |
| E767 | DIGEST-EXT | https://www.epa.gov/ejscreen returns 404. The PEDP mirror pedp-ejscreen.azurewebsites.net returns 200. | (2026-11-28) | R6a:E051 |
| E768 | DIGEST-EXT | The DHS HIFLD page (last updated 2025-09-04) describes HIFLD Secure. Access requires a GII account and an approved Data Use Agreement via Login.gov. | https://www.dhs.gov/gmo/hifld (2026-11-28) | R6a:E052 |
| E769 | DIGEST-EXT | hifld-geoplatform.opendata.arcgis.com serves an ArcGIS Hub shell with `"site":null,"status":404`. | https://hifld-geoplatform.opendata.arcgis.com/ (2026-11-28) | R6a:E053 |
| E770 | DIGEST-EXT | BLM Public Land Statistics 2025, Table 3-20 (FY2025) mineral-materials production reports: 2,436 contracts/permits, 15,754,983 cy, $27,813,250. Quantities are "converted… to cubic yards". | https://www.blm.gov/sites/default/files/docs/2026-08/BLM-Public-Land-Statistics-2025.pdf (2026-11-28) | R6a:E055 |
| E771 | DIGEST-EXT | NCEI Storm Events now resolves to /access/storm-events-database/. Bulk `StormEvents_details-ftp_v1.0_d2026_c20261119.csv.gz` exists. | https://www.ncei.noaa.gov/pub/data/swdi/stormevents/csvfiles/ (2026-11-28) | R6a:E056 |
| E772 | DIGEST-EXT | Vulcan FY25 10-K: no Exhibit 96; "no individual mining property is individually material"; 425 active aggregates facilities; 107 sales yards; 71 asphalt and 76 concrete facilities; reserves by 7 divisions. | https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/0001628280-26-009546-index.htm (2026-11-28) | R6a:E060 |
| E773 | DIGEST-EXT | Martin Marietta FY25 10-K: no Exhibit 96; 400 quarries, mines and yards in 28 states; 89 distribution yards; about 85 years of reserves; reserves by 4 divisions. | https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/0001193125-26-059193-index.htm (2026-11-28) | R6a:E061 |
| E774 | DIGEST-EXT | Quikrete closed its acquisition of Summit on 2025-02-10. In the 2026-11-27 MSHA build, 57 active/intermittent aggregates IDs still show controller "Summit Materials LLC". | https://www.sec.gov/Archives/edgar/data/1621563/000095010325001807/dp224739_8k.htm ; Mines.zip (computed) | R6a:E062 |
| E775 | DIGEST-EXT | Arcosa merged into a CRH Americas subsidiary on 2026-10-23 at $150.00 per share. | https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm (2026-11-28) | R6a:E063 |
| E776 | DIGEST-EXT | EDGAR APIs (submissions, companyconcept, companyfacts, frames) need no key. Bulk `companyfacts.zip` and `submissions.zip` are rebuilt nightly. | https://www.sec.gov/search-filings/edgar-application-programming-interfaces (2026-11-28) | R6a:E064 |
| E777 | DIGEST-EXT | EDGAR's maximum request rate is 10/second with a declared User-Agent. Full-text search covers filings since 2001, including exhibits. | https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data ; https://www.sec.gov/edgar/search/efts-faq.html (2026-11-28) | R6a:E065 |
| E778 | DIGEST-EXT | S-K 1300 was adopted in Release 33-10570 (2018-10-31), with compliance from fiscal years beginning on or after 2021-01-01. The final rules do not require XBRL for property disclosure. | https://www.govinfo.gov/content/pkg/FR-2018-12-26/html/2018-26337.htm (2026-11-28) | R6a:E066 |
| E779 | DIGEST-EXT | Martin Marietta's FY25 Exhibit 95 lists 214 distinct 7-digit MSHA IDs. All 214 match MSHA Mines, and 213 show controller Martin Marietta. | https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-ex95.htm ; Mines.zip (computed) | R6a:E067 |
| E780 | DIGEST-EXT | Exhibit 95 IDs matched to MSHA: CRH 1,016 (625 now Abandoned); Arcosa 56 (48 now CRH); Knife River 47 (`SS-NNNNN` format); Eagle 17. Vulcan and Amrize Exhibit 95 tables carry no IDs. | FY25 10-K Exhibit 95 files on EDGAR (as E060–E061, E118–E120) ; Mines.zip (computed) | R6a:E068 |
| E781 | DIGEST-EXT | Vulcan Q3 2026 freight-adjusted aggregates price was $22.84/ton (prior year $22.01). | https://www.sec.gov/Archives/edgar/data/1396009/000114036126041095/ef20084525_ex99-1.htm (2026-11-28) | R6a:E069 |
| E782 | DIGEST-EXT | Martin Marietta Q3 2026 aggregates ASP was $22.41/ton (prior year $23.24); organic ASP +1.0%; 67.1 Mt shipped. | https://www.sec.gov/Archives/edgar/data/916076/000119312526446178/mlm-ex99_1.htm (2026-11-28) | R6a:E070 |
| E783 | DIGEST-EXT | DOJ individual case pages (`/atr/case/<slug>`) load. The DOJ case-filing index pages returned 403 to automated fetch. The FTC case search is live. | https://www.ftc.gov/legal-library/browse/cases-proceedings (2026-11-28) | R6a:E071 |
| E784 | DIGEST-EXT | US v. Florida Rock / Harper Bros. (M.D. Fla. 99-516-CIV-J-20A): "aggregate used to manufacture asphalt concrete and ready mix concrete" in SW Florida. Markets "generally no larger than an urban area or a small region of a state". | https://www.justice.gov/d9/atr/case-documents/attachments/1999/05/26/2492.pdf (2026-11-28) | R6a:E072 |
| E785 | DIGEST-EXT | MM/TXI complaint: Dallas rail yards "typically are supplied by quarries that are 100 to 200 miles away" and "can handle 75- to 100-car unit trains". | https://www.justice.gov/atr/case-document/file/502356/dl (2026-11-28) | R6a:E073 |
| E786 | DIGEST-EXT | MM/TXI complaint: a new rail-served quarry plus a Dallas yard "could exceed $50 million". Locating a quarry "may take as long as four years". The market is TxDOT-qualified aggregate. | same | R6a:E074 |
| E787 | DIGEST-EXT | Vulcan/Aggregates USA: "for construction projects located more than a few miles from a quarry, transportation costs can become a significant portion of the total cost"; 14 quarries etc. went to Blue Water Industries. | https://www.govinfo.gov/content/pkg/FR-2018-01-16/html/2018-00578.htm (2026-11-28) | R6a:E075 |
| E788 | DIGEST-EXT | CRH/Pounding Mill: the merged firm supplied "well over 80 percent" of WVDOT aggregate. Entry "is likely to take two years or more". Rocky Gap went to Salem Stone. | https://www.govinfo.gov/content/pkg/FR-2018-07-02/html/2018-14192.htm (2026-11-28) | R6a:E076 |
| E789 | DIGEST-EXT | FTC CRH/Ash Grove analysis: a Kansas City limestone quarry "typically costs $3 to 4 million and takes approximately five years". "Johnson County has not approved a new quarry site in more than twenty-five years." | https://www.ftc.gov/system/files/documents/cases/1710230_crh_plc_analysis.pdf (2026-11-28) | R6a:E077 |
| E790 | DIGEST-EXT | Taiheiyo/CalPortland CIS (2026): viable ready-mix bidders are "often those with plants located within 30 minutes, and to a lesser extent 60 minutes". Vulcan must offer aggregate supply. | https://www.justice.gov/atr/media/1453206/dl (2026-11-28) | R6a:E078 |
| E791 | DIGEST-EXT | NJ AG v. CRH & Arcosa (D.N.J. 2:26-cv-13625; filed 2026-10-20): NJDOT-approved HMA in Mercer, Hunterdon, Somerset, Middlesex and Monmouth; combined share about 75%. | https://www.naag.org/wp-content/uploads/2026/11/NJ-Asphalt-Complaint.pdf (2026-11-28) | R6a:E079 |
| E792 | DIGEST-EXT | US v. Vulcan & Florida Rock (D.D.C. 1:07-cv-02044): coarse aggregate markets in Atlanta sectors, Columbus GA, Chattanooga and South Hampton Roads. FJ signed 2008-04-28. | https://www.justice.gov/atr/case/us-v-vulcan-materials-co-and-florida-rock-industries-inc (2026-11-28) | R6a:E080 |
| E793 | DIGEST-EXT | Cemex/Rinker CIS: "In metropolitan Tucson, the ready mix concrete plants are typically co-located with the aggregate pits to minimize transportation costs." | https://www.justice.gov/atr/case/us-v-cemex-and-rinker-group-ltd (2026-11-28) | R6a:E081 |
| E794 | DIGEST-EXT | MM/Bluegrass (D.D.C. 1:18-cv-00973): GDOT- and MDOT-qualified aggregate markets. Forsyth quarry lease → Midsouth Paving; Beaver Creek → Laurel Sand & Gravel. | https://www.justice.gov/atr/case/us-and-state-maryland-v-martin-marietta-materials-inc-et-al (2026-11-28) | R6a:E082 |
| E795 | DIGEST-EXT | The FAF5.7.1 tool offers years 2017–2024 and 2030–2050 with tons, value, current value and ton-miles. The FAF5 regions layer has 132 features. | https://faf.ornl.gov/faf5/dtt_total.aspx (2026-11-28) | R6a:E083 |
| E796 | DIGEST-EXT | FAF6 (published 2026-07-31; 2022 CFS benchmark) has 134 domestic and 8 foreign zones; `tmiles` is "planned for later FAF6 release". SCTG 12 = gravel and crushed stone, excluding dolomite and slate. | https://rosap.ntl.bts.gov/view/dot/92758 ; https://faf.ornl.gov/faf6/data/FAF6%20User%20Guide.pdf (2026-11-28) | R6a:E084 |
| E797 | DIGEST-EXT | 2022 CFS final estimates were released 2025-06-26 and subarea estimates (329 subareas) 2025-09-26. Construction establishments are out of scope. | https://www.census.gov/programs-surveys/cfs/updates/upcoming-releases2025.html (2026-11-28) | R6a:E085 |
| E798 | DIGEST-EXT | The 2022 CFS PUMS (released 2026-01-28) has 37,576,546 records with 2-digit SCTG, great-circle distance and no `QUARTER`. | https://www2.census.gov/programs-surveys/cfs/datasets/2022/cfs_2022_pums_users_guide.pdf (2026-11-28) | R6a:E086 |
| E799 | DIGEST-EXT | The STB Public Use Waybill Sample's latest year is 2024; the 2025 file URL returns 404. | https://www.stb.gov/reports-data/waybill/ (2026-11-28) | R6a:E087 |
| E800 | DIGEST-EXT | 2024 waybill reference: 247-byte records; sampling 1/5 to 1/2 by carload size; contract-revenue masking on about two-thirds of records. STCC 14: 1.529 M carloads, 162.6 M tons, $3.38 B. | https://www.stb.gov/wp-content/uploads/2024-STB-Waybill-Reference-Guide.pdf (2026-11-28) | R6a:E088 |
| E801 | DIGEST-EXT | The PUWS "three-FSAC rule" leaves about 45–50% of records with full geography. | https://www.stb.gov/wp-content/uploads/files/docs/waybill/Creation%20of%20the%20Public%20Use%20Waybill%20Sample.pdf (2026-11-28) | R6a:E089 |
| E802 | DIGEST-EXT | URCS 2024 files and the Phase III program `STBRailroadCostProgram_2006-2024.xlsm` are posted; R-1 annual reports are posted for 2025. | https://www.stb.gov/reports-data/uniform-rail-costing-system/ (2026-11-28) | R6a:E089a |
| E803 | DIGEST-EXT | WCSC commodity codes: group 43 (sand, gravel, stone, rock, limestone, soil, dredged material); 4310 Building Stone; 4322 Limestone; 4331 Sand & Gravel; 4335 Waterway Improvement Material. | https://ndc.ops.usace.army.mil/wcsc/webpub/data/year/2024/region/1/location/398/report/fiveYearCargoReport.json (2026-11-28) | R6a:E090 |
| E804 | DIGEST-EXT | Full CY2024 waterborne files were still missing in September 2026, CY2025 publications are targeted for December 2026, and the monthly indicator method changed in January 2026. Secondary source. | https://www.waterwaysjournal.net/2026/09/18/horizons-port-rankings-and-missing-data-keep-industry-guessing/ (2026-11-28) | R6a:E091 |
| E805 | DIGEST-EXT | NTAD North American Rail Network Lines has 302,774 features, last edited 2026-10-20, with fields FRAARCID, RROWNER1–3, TRKRGHTS1–9. | https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0 (2026-11-28) | R6a:E093 |
| E806 | DIGEST-EXT | NTAD National Network (STAA) has 478,999 segments (edited 2025-04-07). NHFN was edited 2026-05-13. | NTAD feature services (2026-11-28) | R6a:E094 |
| E807 | DIGEST-EXT | The USACE Docks layer (about 12k navigation facilities) has `COMMODITIES`, `RAILWAY_NOTE` and depth fields, last edited 2026-11-19. No NTAD bulk/aggregate transload layer exists. | https://services7.arcgis.com/n1YM8pTrFmm7L4hs/ArcGIS/rest/services/Docks/FeatureServer/0 (2026-11-28) | R6a:E095 |
| E808 | DIGEST-EXT | SNBI posting and load fields are B.PS.01, B.EP.01–04 and B.LR.01–08. First SNBI submittals were due 2026-03-15. | https://www.fhwa.dot.gov/bridge/snbi/snbi_march_2022_publication.pdf (2026-11-28) | R6a:E096 |
| E809 | DIGEST-EXT | NHCCI 2026 Q1 = 3.1348 (2003 Q1 = 1); the dataset was modified 2026-09-09. | https://data.transportation.gov/api/views/r94d-n4f9/rows.csv?accessType=DOWNLOAD (2026-11-28) | R6a:E096b |
| E810 | DIGEST-EXT | VIUS 2021 PUF codes: BTYPE 12 = Dump; PRIMPROD 32 = gravel/crushed stone, 35 = natural sands. | https://api.census.gov/data/2021/viuspuf/variables.json (2026-11-28) | R6a:E097 |
| E811 | DIGEST-EXT | 23 CFR 658.17: 80,000 lb gross, 20,000 lb single axle, 34,000 lb tandem; bridge formula W = 500(LN/(N−1)+12N+36). | https://www.law.cornell.edu/cfr/text/23/658.17 (2026-11-28) | R6a:E098 |
| E812 | DIGEST-EXT | HTS 2517.10.00.20 "Limestone, except pebbles and gravel" is measured in metric tons; 2505.90.00.00 is other natural sands; all are duty-free. | https://hts.usitc.gov/reststop/search?keyword=2517 (2026-11-28) | R6a:E099 |
| E813 | DIGEST-EXT | The CBP program page shows "Latest Data: 2023". The API catalog lists `cbp` only through 2023. | https://www.census.gov/programs-surveys/cbp.html ; https://api.census.gov/data.json (2026-11-28) | R6a:E100 |
| E814 | DIGEST-EXT | The Census CBP API page says all data queries now require an API key; keyless queries redirect to missing_key.html. | https://www.census.gov/data/developers/data-sets/cbp-zbp/cbp-api.html (2026-11-28) | R6a:E101 |
| E815 | DIGEST-EXT | Commerce DAO 216-26, "Disclosure Avoidance for Statistical Products", was released in June 2026. The Census director's blog (2026-08-17) explains that it moves away from noise infusion. | https://www.census.gov/newsroom/blogs/director/2026/08/understanding-the-new-disclosure-avoidance-policy.html (2026-11-28) | R6a:E102 |
| E816 | DIGEST-EXT | 2022 Economic Census U.S. product shipments: crushed limestone 775.96 M short tons for $10.044 B (about $12.94/st); construction S&G 685.99 M st for $7.633 B (about $11.13/st); ready-mix 382.54 M cy (about $110/cy). | https://www2.census.gov/programs-surveys/economic-census/data/2022/sector00/EC2200NAPCSINDPRD.zip (2026-11-28; computed) | R6a:E103 |
| E817 | DIGEST-EXT | CBP 2023 county file: NAICS 212312 appears in 142 counties covering 572 establishments, against 1,376 nationally. 212321: 1,216 of 2,282. 327320: 4,415 of 6,356. | https://www2.census.gov/programs-surveys/cbp/datasets/2023/ (2026-11-28; computed) | R6a:E104 |
| E818 | DIGEST-EXT | 2022 NAICS left 212312, 212313, 212319, 212321, 327320 and 324121 unchanged. It merged 212324+212325 into 212323 and 212391–212399 into 212390. | https://www.govinfo.gov/content/pkg/FR-2021-07-02/html/2021-14249.htm (2026-11-28) | R6a:E105 |
| E819 | DIGEST-EXT | AIES 2024 (released 2026-09-03): NAICS 327320 U.S. shipments $51.31 B, 91,143 employees. State tables stop at 4-digit (3273). | https://www2.census.gov/programs-surveys/aies/data/2024/ (2026-11-28) | R6a:E107a |
| E820 | DIGEST-EXT | September 2026 construction spending: $2,186.1 B SAAR total; public highway $149.2 B SAAR (released 2026-11-02). | https://www.census.gov/construction/c30/pdf/release.pdf (2026-11-28) | R6a:E108 |
| E821 | DIGEST-EXT | The Building Permits county monthly file `co2610c.txt` (October 2026) was posted 2026-11-25; annual `co2025a.txt` exists. | https://www2.census.gov/econ/bps/County/ (2026-11-28) | R6a:E109 |
| E822 | DIGEST-EXT | PPI WPU1321 (construction sand, gravel, crushed stone) was 562.372 in October 2026 (preliminary) against 530.068 a year earlier (+6.1%). Diesel WPU057303 was 643.175 against 298.930 (+115%). | https://api.bls.gov/publicAPI/v1/timeseries/data/ (WPU1321, WPU057303; 2026-11-28) | R6a:E110 |
| E823 | DIGEST-EXT | BLS discontinued industry PPIs 21231, 212311, 212313 and 212319 (last data October 2025) and commodity 132101213 (granite). | https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm (2026-11-28) | R6a:E111 |
| E824 | DIGEST-EXT | QCEW 2026 Q1, NAICS 212312: 684 of 697 county rows are not disclosed, but establishment counts are still published. | https://data.bls.gov/cew/data/api/2026/1/industry/212312.csv (2026-11-28) | R6a:E112 |
| E825 | DIGEST-EXT | OEWS May 2025, NAICS 212300: heavy truck drivers (53-3032) 9,690 employed, mean annual wage $56,070. | https://api.bls.gov/publicAPI/v1/timeseries/data/ (OEUN000000021230053303201/04; 2026-11-28) | R6a:E113 |
| E826 | DIGEST-EXT | EIA U.S. on-highway diesel for the week of 2026-11-23 was $5.695/gal, +$1.864 YoY. Gulf Coast $5.294; California $7.436. | https://www.eia.gov/petroleum/gasdiesel/ (2026-11-28) | R6a:E115 |
| E827 | DIGEST-EXT | EIA Electric Power Monthly Table 5.6.A: U.S. industrial price 9.52 ¢/kWh in September 2026 (released 2026-11-24). EIA-861 2025 final data were released 2026-10-07. | https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_5_6_a ; https://www.eia.gov/electricity/data/eia861/ (2026-11-28) | R6a:E116 |
| E828 | DIGEST-EXT | FPDS ezSearch was decommissioned 2026-02-24. The USAspending API works without a key. | https://content.govdelivery.com/accounts/USGSA/bulletins/408f942 ; https://api.usaspending.gov/api/v2/search/spending_by_award/ (2026-11-28) | R6a:E117 |
| E829 | DIGEST-EXT | Knife River FY25 10-K: "we do not have any individual sites that are material"; 208 active aggregates sites; 135 ready-mix and 55 asphalt plants. | https://www.sec.gov/Archives/edgar/data/1955520/000195552026000003/0001955520-26-000003-index.htm (2026-11-28) | R6a:E118 |
| E830 | DIGEST-EXT | CRH FY25 10-K: "None of CRH's mineral-bearing properties are individually material"; 736 U.S. aggregates quarries/pits; 88 years to depletion. | https://www.sec.gov/Archives/edgar/data/849395/000162828026009043/0001628280-26-009043-index.htm (2026-11-28) | R6a:E119 |
| E831 | DIGEST-EXT | Amrize FY25 10-K: none of its sites "deemed individually material"; 147 U.S. aggregates reserve sites; 58 years. Eagle FY26 reports reserves by named location (205.7 Mt). | https://www.sec.gov/Archives/edgar/data/2035989/000203598926000017/0002035989-26-000017-index.htm ; https://www.sec.gov/Archives/edgar/data/918646/000119312526230979/0001193125-26-230979-index.htm (2026-11-28) | R6a:E120 |
| E832 | DIGEST-EXT | Only USLM (Exhibits 96.1–96.4, lime) and Titan America (F-1 Exhibits 96.1 Pennsuco and 96.2 Roanoke, with coordinates) filed Exhibit 96 among the companies checked. EDGAR full-text search for "technical report summary" returns 0 hits for VMC, MLM, KNF, CRH, EXP, ACA, SUM and Amrize (2019–2026). | https://www.sec.gov/Archives/edgar/data/2035304/000119312525005308/d833037dex961.htm ; https://efts.sec.gov/LATEST/search-index?q=%22technical%20report%20summary%22 (2026-11-28) | R6a:E121 |

## Part H — U.S. state and Canadian public data

Source report: `planning/research/R6b_state_and_canada_public_data.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E833 | DIGEST-EXT | NPRI: pits and quarries with annual production ≥500,000 t must report regardless of employee hours; emission factors "highly variable"; page date 2017-05-12 | https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/pits-quarries-guide.html (2026-11-28) | R6b:E01 |
| E834 | DIGEST-EXT | NPRI notice 2025–2027, Schedule 3: "production of 500 000 tonnes or more at pits or quarries"; <500 kt exempt; "production" undefined; no production-quantity item found in facility info (partial read) | https://gazette.gc.ca/rp-pr/p1/2025/2025-03-08/html/sup1-eng.html (2026-11-28) | R6b:E02 |
| E835 | DIGEST-EXT | NPRI: the 500,000 t pits/quarries criterion dates to the 2007 reporting year | https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/substances-list/history-reporting-requirements.html (2026-11-28) | R6b:E03 |
| E836 | DIGEST-EXT | NPRI bulk data: releases/disposals/transfers/geolocations/comments CSVs, 1993–2025; modified 2026-11-26; OGL-Canada; no production file | https://open.canada.ca/data/en/dataset/40e01423-7728-429c-ac9d-2954385ccdfb (2026-11-28) | R6b:E04 |
| E837 | DIGEST-EXT | NPRI geolocation CSV header: NPRI ID, company, facility, province, lat/long, NAICS, CD/CSD/CMA, ER, FSA, ecozone, drainage, PEMA; releases CSV has quantity, units, estimation method; no production column | https://data-donnees.az.ec.gc.ca/api/file?path=%2Fsubstances%2Fplansreports%2Freporting-facilities-pollutant-release-and-transfer-data%2Fbulk-data-files-for-all-years-releases-disposals-transfers-and-facility-locations%2FNPRI-INRP_GeolocationsGeolocalisation_1993-present.csv (2026-11-28) | R6b:E05 |
| E838 | DIGEST-EXT | NPRI: 124 aggregates-NAICS facilities (212314/5/6/7, 212323) last reported 2024–2025: ON 67, QC 19, AB 16, BC 13, MB 3, NB 2, NS 2, NL 1, SK 1; about 360 ever (my count) | same file as E05 (2026-11-28) | R6b:E06 |
| E839 | DIGEST-EXT | StatCan Annual Mineral Production Survey 2024 + 2025 preliminary released 2026-02-25; tables 16-10-0022-01/02; QC collected by ISQ; NL stone/sand/gravel by provincial department | https://www150.statcan.gc.ca/n1/daily-quotidien/260225/dq260225f-eng.htm (2026-11-28) | R6b:E07 |
| E840 | DIGEST-EXT | NRCan 2025p: Canada S&G produced 238,786,221 t (value $2,575,485k), stone 147,031,995 t; ON S&G 100,389,915 t, stone 69,960,641 t; "x" suppression; preliminary subject to revision | https://sead.nrcan-rncan.gc.ca/prod-prod/ann-ann-eng.aspx (2026-11-28) | R6b:E08 |
| E841 | EXTERNAL-UNVERIFIED | Canadian Minerals Yearbook: last known edition covers 2011 | https://onlinebooks.library.upenn.edu/webbin/serial?id=cmyear (search snippet, 2026-11-28) | R6b:E09 |
| E842 | DIGEST-EXT | StatCan table viewer for 16-10-0022-01 returned HTTP 403 to automated fetch | https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610002201 (2026-11-28) | R6b:E10 |
| E843 | DIGEST-EXT | Ontario Aggregate Site Authorized Active: polygon fields ALPS_ID, CLIENT_NAME, OPERATION_TYPE, AUTH_TYPE_DESCR, MAX_TONNAGE, UNLIMITED_TONNAGE_IND, LICENCED_AREA, WATER_STATUS, LOCATION_ACCURACY; OGL-Ontario | https://ws.lioservices.lrc.gov.on.ca/arcgis2/rest/services/LIO_OPEN_DATA/LIO_Open05/MapServer/17 (2026-11-28) | R6b:E11 |
| E844 | DIGEST-EXT | Ontario active authorized sites = 5,582; Class A pits 1,827 / quarries 430 / both 303; Class B 1,266; Crown aggregate permits 1,756; some licences "unlimited" (my query) | same service, /query (2026-11-28) | R6b:E12 |
| E845 | EXTERNAL-UNVERIFIED | Ontario dataset excludes MTO-regulated aggregate sites; active/inactive/partial-surrender split | https://open.canada.ca/data/dataset/69b95513-a28a-4d0c-b70c-483ea17882f3 (search snippet, 2026-11-28) | R6b:E13 |
| E846 | DIGEST-EXT | TOARC production statistics published for 1998–2025 (2025 preliminary; 2024 final) | https://toarc.com/production-statistics/ (2026-11-28) | R6b:E14 |
| E847 | DIGEST-EXT | TOARC 2024: Ontario 161.3 Mt (licences 150.3 Mt; Crown permits 6.52 Mt); 3,555 licences, 2,415 permits; series 2012–2024 | https://toarc.com/wp-content/uploads/2026/02/Stats_-2024_-Final.pdf (2026-11-28) | R6b:E15 |
| E848 | DIGEST-EXT | TOARC lower-tier grouping rule: ≥3 clients with ≥2 reporting tonnage; else grouped by proximity | same PDF as E15 (2026-11-28) | R6b:E16 |
| E849 | DIGEST-EXT | TOARC 2024 statistics report is marked "For internal use only" | same PDF as E15 (2026-11-28) | R6b:E17 |
| E850 | EXTERNAL-UNVERIFIED | Ontario aggregate supply–demand study executive summary (2024-10-17); fetch returned 403 | https://www.ontario.ca/files/2024-10/mnr-pd-executive-summary-aggregate-supply-demand-study-fr-2024-10-17-v2.pdf (2026-11-28) | R6b:E18 |
| E851 | DIGEST-EXT | Quebec SIGÉOM "Granulats" (CC BY 4.0) with sand/gravel site CSV, SHP/FGDB/GPKG, WMS; resources offline until 2026-11-30 08:30; "Activités minières" likewise | https://www.donneesquebec.ca/recherche/api/3/action/package_show?id=sable-et-gravier (2026-11-28) | R6b:E19 |
| E852 | DIGEST-EXT | Quebec 2026 quarry/sand-pit municipal duty: $0.71/t, $1.35/m³, $1.92/m³ dimension stone; Gazette 2025-06-07; news 2026-02-17 | https://www.quebec.ca/nouvelles/actualites/details/montants-applicables-au-calcul-des-droits-municipaux-relatifs-a-lexploitation-dune-carriere-ou-dune-sabliere-pour-lannee-2026-68583 (2026-11-28) | R6b:E20 |
| E853 | EXTERNAL-UNVERIFIED | Quebec 2027 duty $0.73/t (Gazette 2026-06-13) | https://www.quebec.ca/nouvelles/actualites/details/montants-applicables-au-calcul-des-droits-municipaux-relatifs-a-lexploitation-dune-carriere-ou-dune-sabliere-pour-lannee-2027-72130 (search snippet, 2026-11-28) | R6b:E21 |
| E854 | DIGEST-EXT | GESTIM unavailable until 2026-11-30 08:30 (maintenance notice) | https://gestim.mines.gouv.qc.ca/ (2026-11-28) | R6b:E22 |
| E855 | DIGEST-EXT | BC Annual Construction Aggregate Production 1930–2019 (S&G, crushed stone; quantity and value), CSV/XLS, OGL-BC, modified 2023-08-29 | https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=bc-annual-construction-aggregate-production-from-1930-onwards (2026-11-28) | R6b:E23 |
| E856 | DIGEST-EXT | BC NoW Permitted Mine Areas (Regional Mine, public): sand & gravel and quarry permits; incomplete; OGL-BC; modified 2026-11-28 | https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=notice-of-work-now-permitted-mine-areas-regional-mine-public (2026-11-28) | R6b:E24 |
| E857 | DIGEST-EXT | BC PMA WFS: 2,262 polygons; fields PERMIT_NO, MINE_NUMBER, MINE_COMMODITY_DESC, PROPOSED/ADJUSTED_ANNUAL_MAX_TONNAGE, SAG_QUARRY_OPERATION_HA, lat/long (my query) | https://openmaps.gov.bc.ca/geo/pub/wfs?service=WFS&version=2.0.0&request=DescribeFeatureType&typeName=WHSE_MINERAL_TENURE.HSP_NOTICE_OF_WORK_PA_POLY_SV (2026-11-28) | R6b:E25 |
| E858 | DIGEST-EXT | BC Aggregate Resource Potential Maps: Historic/Primary/Secondary/Tertiary ranks; licence "Access Only" | https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=aggregate-resource-potential-maps (2026-11-28) | R6b:E26 |
| E859 | DIGEST-EXT | Alberta Sand and Gravel Task Force (formed May 2025) final report, December 2025, OGL-Alberta | https://open.alberta.ca/api/3/action/package_show?id=sand-and-gravel-task-force-final-report (2026-11-28) | R6b:E27 |
| E860 | DIGEST-EXT | Alberta Community Aggregate Payment Levy Regulation (AR 263/2005) listed on open.alberta.ca (modified 2026-10-07) | https://open.alberta.ca/api/3/action/package_search?q=sand%20gravel%20aggregate (2026-11-28) | R6b:E28 |
| E861 | DIGEST-EXT | ICSID ARB/19/1 Legacy Vulcan v. Mexico: award rendered 2026-07-27 (dissent by Tawil); Legacy Vulcan's partial-annulment application registered 2026-11-23 | https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB/19/1 (2026-11-28) | R6b:E29 |
| E862 | EXTERNAL-UNVERIFIED | Orca Quarry (Port McNeill, BC) on Vulcan facility map; Polaris shipped about 22 Mt over 10 years mainly to California via Richmond terminal | https://vulcanmaterials.com/construction-materials/facilities/orca-quarry (search snippet, 2026-11-28) | R6b:E30 |
| E863 | DIGEST-EXT | LCA: October 2026 U.S. Great Lakes limestone shipments 2.95 Mt (−7.8% y/y; −17.3% vs 5-yr avg); YTD 18.8 Mt (−17.7%) | https://lcaships.com/cargo-reports-october-2026-limestone-from-ports-text-tabular-copy-2/ (2026-11-28) | R6b:E31 |
| E864 | DIGEST-EXT | Caltrans APP list includes non-SMARA sources in Canada and Mexico | https://mets.dot.ca.gov/aml/AggregatePrequalificationProgram.php?print=yes (2026-11-28, West sub-agent) | R6b:E32 |
| E865 | DIGEST-EXT | INDOT CAPP out-of-state certified producers: KY 7, OH 6, IL 4, MI 3 (my count) | https://www.in.gov/indot/doing-business-with-indot/files/apl03.pdf (2026-11-28) | R6b:E33 |
| E866 | DIGEST-EXT | SCDOT QPL 2 source rows located in NC 37, GA 7, VA 2, SC 42 (rows where state shown; my count) | https://info2.scdot.org/Materials/QualProd/2%20QPL.pdf (2026-11-28) | R6b:E34 |
| E867 | DIGEST-EXT | Oklahoma DOT APL aggregate sources include AR, CO, KS, MO, TX producers | https://www.odot.org/materials/htm-smap/11068-ALL.html (2026-11-28) | R6b:E35 |
| E868 | EXTERNAL-UNVERIFIED | Martin Marietta acquired Vancouver, BC aggregates operations in the QUIKRETE asset exchange (closed 2026-02-23) | DR1:23 (owner research; not re-fetched 2026-11-28) | R6b:E36 |
| E869 | DIGEST-EXT | TxDOT BRSQC dated 2026-06-30; columns Source/Facility/Producer Code/Material Code/HMA SAC/ST SAC/RSLA/RSSHM/RSSST/RSMD/RSAI | https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf (2026-11-28) | R6b:E37 |
| E870 | DIGEST-EXT | TxDOT CRSQC dated 2026-06-30; RSLA/RSSM/RSMD/CA-RSAI/CoTE/FA-RSAI; producer code DDCCCSS; out-of-state codes 401 Mexico, 501 AR, 503 NM, 504 OK | https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf (2026-11-28) | R6b:E38 |
| E871 | DIGEST-EXT | TxDOT Material Producer List page last updated 2026-10-01 | https://www.txdot.gov/business/resources/materials/material-producer-list.html (2026-11-28) | R6b:E39 |
| E872 | DIGEST-EXT | TxDOT bid-item average dashboard (24 months, daily 06:00) replaced 3/12-month average documents; upcoming-letting item quantities 42–22 days unofficial, ≤21 days official, hourly | https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html (2026-11-28) | R6b:E40 |
| E873 | DIGEST-EXT | TxDOT bid tabulations dashboard covers 24 months; pre-January-2025 archive at dot.state.tx.us/business/bt.htm | https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-tabulations-dashboard.html (2026-11-28) | R6b:E41 |
| E874 | DIGEST-EXT | TCEQ APO open dataset: 1,077 ACTIVE rows; RN, CN, lat/long, material_type, area_disturbed; rows updated 2026-11-27; LIMESTONE 272, GRAVEL;SAND 196, SAND 165 | https://data.texas.gov/api/views/9ixa-7k3m.json (2026-11-28) | R6b:E42 |
| E875 | DIGEST-EXT | APO: register ≥10 business days before extraction; annual renewal; fee tiers $474–$1,500 by disturbed acres; public-works-only and captive-use exemptions | https://www.tceq.texas.gov/goto/apo (2026-11-28) | R6b:E43 |
| E876 | DIGEST-EXT | TCEQ rock-crusher standard permit: ≤200 tph, ≤2,640 h/12 months, 440-yd residence setback | https://www.tceq.texas.gov/permitting/air/newsourcereview/mechanical/permcrush.html (2026-11-28) | R6b:E44 |
| E877 | EXTERNAL-UNVERIFIED | TCEQ approved Vulcan Comal WPAP (July 2024); no 2025–26 status found | https://sierraclub.org/sites/default/files/2024-07/PressRelease-WPAP_Approval-July_2024.pdf (search, 2026-11-28) | R6b:E45 |
| E878 | DIGEST-EXT | TxGIO StratMap Land Parcels: free, not all counties, annual refresh attempt, no explicit licence | https://www.geographic.texas.gov/stratmap/land-parcels.html (2026-11-28) | R6b:E46 |
| E879 | DIGEST-EXT | Caltrans APP: 40 sources; SMARA #; authorization expiry ≤1 year; updated 11/23/2026 | https://mets.dot.ca.gov/aml/AggregatePrequalificationProgram.php?print=yes (2026-11-28) | R6b:E47 |
| E880 | DIGEST-EXT | Caltrans Contract Cost Data: 3,476,161 records 1993–2026; latest bid open 11-03-2026; escalation by general CCCI; no export | https://sv08data.dot.ca.gov/contractcost/ (2026-11-28) | R6b:E48 |
| E881 | DIGEST-EXT | DMR All Mines: 1,976 records; Sand and Gravel 1,079; fields Mine_ID, lat/long, Permit_Num, PermitAcre, FaceAmount; CC BY; modified 2026-11-16 | https://gis.conservation.ca.gov/server/rest/services/MOL/MOLMinesNoAB/MapServer/0 and https://catalog.data.gov/dataset/dmr-all-mines (2026-11-28) | R6b:E49 |
| E882 | DIGEST-EXT | AB 3098 list obtainable only by e-mail request "until updated to ADA standards" | https://filerequest.conservation.ca.gov/RequestFile/79092 (2026-11-28) | R6b:E50 |
| E883 | DIGEST-EXT | PRC 2207(g): production, reserves and depletion confidential; statistical releases must aggregate ≥3 operations | https://california.public.law/codes/public_resources_code_section_2207 (2026-11-28) | R6b:E51 |
| E884 | DIGEST-EXT | CGS MS 52 (2026): 50-yr demand about 8.0 Bt vs permitted reserves about 7.2 Bt; as of 2024-01-01; 24 study areas (2 ≤10 yrs); about 145 Mt/yr 1991–2023 | https://www.conservation.ca.gov/cgs/Documents/Publications/Map-Sheets/MS_052-Aggregate-Sustainability-2026-Supplement-a11y.pdf (2026-11-28) | R6b:E52 |
| E885 | DIGEST-EXT | MS 52 copyright: all rights reserved; no reproduction without written consent | same PDF as E52 (2026-11-28) | R6b:E53 |
| E886 | DIGEST-EXT | CGS MLC service includes Production-Consumption Regions and MLC Reports layers | https://gis.conservation.ca.gov/server/rest/services/CGS/IW_MineralResourcesProgram/MapServer (2026-11-28) | R6b:E54 |
| E887 | DIGEST-EXT | CGS latest non-fuel mineral production bulletin is B-233 (2023) | https://www.conservation.ca.gov/cgs/minerals/mineral-production (2026-11-28) | R6b:E55 |
| E888 | DIGEST-EXT | CEQAnet project 2025041056: quarry expansion 48.2→161.7 ac, APNs, MND/NOD dates; per-project CSV | https://ceqanet.lci.ca.gov/Project/2025041056 (2026-11-28) | R6b:E56 |
| E889 | DIGEST-EXT | WSDOT ASA report: lat/long, LA, degradation factor, ASR 14-day and 1-year, per-use test and expiry dates (riprap expired 2026-08-20) | https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344 (2026-11-28) | R6b:E57 |
| E890 | DIGEST-EXT | WSDOT ASA layer: 8,307 points, 368 active (217 pits, 151 quarries); CSV/SHP/FGDB/GeoJSON | https://data.wsdot.wa.gov/arcgis/rest/services/Shared/GeotechData/FeatureServer/2 (2026-11-28) | R6b:E58 |
| E891 | DIGEST-EXT | WSDOT Unit Bid Analysis: low, second and third bidders; Excel export; updated at award | https://wsdot.wa.gov/engineering-standards/design-topics/engineering-applications/unit-bid-analysis (2026-11-28) | R6b:E59 |
| E892 | DIGEST-EXT | WGS Aggregate Resources DDS-31 v3.0 (July 2026): Surface Mining Sites, Test Sites, Resource Areas | https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Aggregate_Resources/MapServer (2026-11-28) | R6b:E60 |
| E893 | DIGEST-EXT | WA DNR Active_Surface_Mine_Permit_Sites service returns 404 | https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Active_Surface_Mine_Permit_Sites/MapServer/0 (2026-11-28) | R6b:E61 |
| E894 | DIGEST-EXT | WA statewide Parcels_2026 (WaTech + counties), edited about April 2026, DOR land-use code | https://services.arcgis.com/jsIt88o09Q0r1j8h/ArcGIS/rest/services/Current_Parcels/FeatureServer/0 (2026-11-28) | R6b:E62 |
| E895 | DIGEST-EXT | ODOT (Oregon) yearly bid data ZIPs 2021–2026; 2026 updated 2026-09-16 | https://www.oregon.gov/odot/business/pages/average_bid_item_prices.aspx (2026-11-28) | R6b:E63 |
| E896 | DIGEST-EXT | DOGAMI "Surface Mining Permits and Production Information": production reported for Division 30 permits; page updated 2025-03-25; about 13-month lag | https://www.oregon.gov/dogami/mlrr/Pages/surfacemining-report.aspx (2026-11-28) | R6b:E64 |
| E897 | DIGEST-EXT | CDOT Cost Data Book full-year PDFs 2022–2026 | https://www.codot.gov/business/eema/costdatabook (2026-11-28) | R6b:E65 |
| E898 | EXTERNAL-UNVERIFIED | Colorado DRMS data page 403 to automated fetch; DRMS refers construction-materials production to counties | https://drms.colorado.gov/data (search snippet, 2026-11-28) | R6b:E66 |
| E899 | EXTERNAL-UNVERIFIED | ADOT Cleared Material Sources List (dated 2024-03-19) is an environmental clearance list; PDF 403 | https://azdot.gov/sites/default/files/2024-07/ClearedMSList.pdf (search, 2026-11-28) | R6b:E67 |
| E900 | EXTERNAL-UNVERIFIED | ASMI Approved Aggregate Reclamation Plans list dated Q1 2017 | https://asmi.az.gov/sites/default/files/documents/files/Approved%20Reclamation%20Plans%202017%20ASMI%20Website.pdf (search, 2026-11-28) | R6b:E68 |
| E901 | EXTERNAL-UNVERIFIED | Major Mines of Nevada 2024 excludes aggregate operations | https://minerals.nv.gov/uploadedFiles/mineralsnvgov/content/Programs/Mining/p036_text.pdf (search, 2026-11-28) | R6b:E69 |
| E902 | EXTERNAL-UNVERIFIED | NDEP: aggregate and sand pits excluded from state reclamation permits (NAC 519A.045) | https://ndep.nv.gov/land/mining/reclamation (search, 2026-11-28) | R6b:E70 |
| E903 | DIGEST-EXT | Utah DOGM Mineral Mine Map with permit number/operator; permit format M/035/0046 | https://ogm.utah.gov/minerals-program (2026-11-28) | R6b:E71 |
| E904 | EXTERNAL-UNVERIFIED | Colorado Public Parcels includes only opt-in counties | https://gis.colorado.gov/Public/rest/services/Address_and_Parcel/Colorado_Public_Parcels/MapServer/0 (search, 2026-11-28) | R6b:E72 |
| E905 | DIGEST-EXT | PA DEP 2025 Industrial Minerals: production 103,945,203 t (2024: 106,554,087); 87,665.2 permitted acres; 5,418 employees; 898 mines reporting (603 in 2024) owing to small-noncoal inclusion | https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsStatewideProductionSummary.pdf (2026-11-28) | R6b:E73 |
| E906 | DIGEST-EXT | PA DEP Industrial Minerals annual-report folders 2012–2025; 2025 folder has mines-by-county XLSX/PDF, operator addresses, county summary, statewide summary (dated 2026-08-21) | https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/ (2026-11-28) | R6b:E74 |
| E907 | DIGEST-EXT | PA 2025 mines-by-county XLSX columns: Company, Permit, Site Name, Permit Acres, Total Tons Production, Mineral, Explosives Used, Employees, Hours Worked, Accidents; production repeated across permits of same site (e.g. 193,414 t twice) | https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx (2026-11-28) | R6b:E75 |
| E908 | DIGEST-EXT | PA DEP DistrictMiningOperations services include IM surface historic and IM underground active; no active surface IM permit service listed | https://gis.dep.pa.gov/depgisprd/rest/services/DistrictMiningOperations?f=json (2026-11-28) | R6b:E76 |
| E909 | DIGEST-EXT | "Industrial Mineral Mining Operations" points: 4,972 features with eFACTS CLIENT_ID/SITE_ID (re-hosted by a PA DOH account) | https://services1.arcgis.com/Nifc7wlHaBPig3Q3/arcgis/rest/services/Industrial_Mineral_Mining_Operations/FeatureServer/0 (2026-11-28) | R6b:E77 |
| E910 | EXTERNAL-UNVERIFIED | PennDOT Bulletin 14 (Pub 34) "Aggregate Producers": listing does not assure conformance; supporting-information PDF exists | https://www.pa.gov/agencies/penndot/programs-and-doing-business/construction/construction-bulletins-and-publication-information.html (search snippet; page body not rendered, 2026-11-28) | R6b:E78 |
| E911 | DIGEST-EXT | Virginia Energy DMM data files: ActivePermits.xls, Production.xls, ActiveContractors.xls; GIS map | https://energy.virginia.gov/mineral-mining/mineralmining.shtml (2026-11-28) | R6b:E79 |
| E912 | DIGEST-EXT | VA Production.xls = "DMM REPORT TNPR.06 Comparison of Annually Reported Tonnage Data", 40 yearly sheets 1986–2025; columns company, permit, mine, county, type, employees, hours, accidents, tonnage; saved 2026-04-08 | https://energy.virginia.gov/mineral-mining/documents/DATA/Production.xls (2026-11-28) | R6b:E80 |
| E913 | DIGEST-EXT | VA DMM 2025: 422 permit rows totalling 68,927,119 t, 18 permits ≥1 Mt; 2024: 424 rows, 71,438,883 t (my parse) | same file as E80 (2026-11-28) | R6b:E81 |
| E914 | DIGEST-EXT | VA ActivePermits.xls ("PEPR.33", yearly to 2025): county, company, mine, permit, commodity, permitted/disturbed/reclaimed acres, original permit date | https://energy.virginia.gov/mineral-mining/documents/DATA/ActivePermits.xls (2026-11-28) | R6b:E82 |
| E915 | DIGEST-EXT | Virginia Mineral Mining Commodities layers (2023-12-08): Hardrock construction aggregate 68; Sand/Gravel/Clay 226; Limestone 74; fields PePermit, LoX/LoY | https://services1.arcgis.com/svR4Fvpv5xPThQN4/arcgis/rest/services/Virginia_Mineral_Mining_Commodities_WFL1/FeatureServer (2026-11-28) | R6b:E83 |
| E916 | DIGEST-EXT | NC Mining Permits FS: 2,424 records (Active 743, Released 1,523, Denied 8); Sand and Gravel 1,778, Crushed Stone 229; fields incl. HEARING_DATE, acres, bond, lat/long; last update about 2026-01-28 | https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/NC_Mining_Permits/FeatureServer/0 (2026-11-28) | R6b:E84 |
| E917 | DIGEST-EXT | NCDOT "NC Materials Supplier Facilities" GIS: approved facilities incl. coarse/fine aggregate; next-day updates from HiCAMS; Plant ID; one record per inspection | https://xfer.services.ncdot.gov/gisdot/Metadata/MaterialsTest/NC%20Materials%20Supplier%20Facilities.pdf (2026-11-28) | R6b:E85 |
| E918 | DIGEST-EXT | NCDOT Producer/Supplier lookup with Coarse/Fine Aggregate facility types and Plant IDs | https://apps.ncdot.gov/vendor/ApprovedProducts/Producer.aspx (2026-11-28) | R6b:E86 |
| E919 | DIGEST-EXT | SCDOT QPL 2 (2026-09-30): LA abrasion, absorption, specific gravities, soundness, sand equivalent; 126 SCDOT numbers (my count); borrowed NCDOT/GDOT/ALDOT results flagged; transfer yards listed | https://info2.scdot.org/Materials/QualProd/2%20QPL.pdf (2026-11-28) | R6b:E87 |
| E920 | DIGEST-EXT | Oklahoma DOM 2025 (as of 2026-07-01): limestone 47,873,858 t; S&G 23,080,849; granite 9,580,337; total 89,110,302 | https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf (2026-11-28) | R6b:E88 |
| E921 | DIGEST-EXT | Oklahoma DOM 2020 tonnage by county → product → company/site (e.g. Dolese LE-1170 Coleman 1,977,720 t) | https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2020_oklahoma_minerals_production_by_county_product_and_company.pdf (2026-11-28) | R6b:E89 |
| E922 | DIGEST-EXT | Oklahoma DOT APL "All Aggregate and Stone": about 118 sources; producer code, PLSS location, qualification levels 15–20 | https://www.odot.org/materials/htm-smap/11068-ALL.html (2026-11-28) | R6b:E90 |
| E923 | DIGEST-EXT | INDOT Certified Aggregate Producers list dated 2026-04-13; 176 producers (149 IN); source code + Q-number (my count) | https://www.in.gov/indot/doing-business-with-indot/files/apl03.pdf (2026-11-28) | R6b:E91 |
| E924 | DIGEST-EXT | Iowa DOT IM T203 dated 2026-11-04, 56 pp.; 697 A-numbers (my count); durability classes 2/3/3i, friction types; only sources tested within 10 years; transload report | https://maple.iowadot.gov/files/t203.pdf (2026-11-28) | R6b:E92 |
| E925 | DIGEST-EXT | KYTC Aggregate Source Book dated 2026-09-14: by district and type incl. redistribution yards; AGP source numbers; not the List of Approved Materials | https://Transportation.ky.gov/Materials/Documents/AggregateSourceBook.pdf (2026-11-28) | R6b:E93 |
| E926 | DIGEST-EXT | MO LRIS Effective Mine Sites 737 points / Boundaries 1,473 polygons; Limestone 339, S&G 249; In-Stream 211; modified 2026-11-02 | https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_LRIS_Effective_Mine_Sites/FeatureServer/0 (2026-11-28) | R6b:E94 |
| E927 | DIGEST-EXT | NYSDEC Permitted and Reclaimed Mines: 5,050 points; Active 1,632, Reclaimed 3,388; S&G 4,107; fields MINEID, ACRESAFFECTED, COMMODITY | https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Permitted_and_Reclaimed_Mines/FeatureServer/0 (2026-11-28) | R6b:E95 |
| E928 | DIGEST-EXT | Report on Ohio Mineral Industries 2020: county × use tables; 2020 limestone & dolomite 67,199,822 t produced; S&G 33,248,864 t; industrial-mineral production figures are estimates; directories at ohiodnr.gov/industrialminerals (404 today) | https://dam.assets.ohio.gov/image/upload/ohiodnr.gov/documents/geology/IM1_2020_Wright_2021.pdf (2026-11-28) | R6b:E96 |
| E929 | EXTERNAL-UNVERIFIED | 2024 Report on Ohio Mineral Industries released in November (news) | https://athensindependent.com/mining-activity-report-ohio/ (search snippet, 2026-11-28) | R6b:E97 |
| E930 | DIGEST-EXT | Ohio DOT Certified Suppliers page links CMS Portal "Certified Aggregate" report (Supplement 1069) | https://www.dot.state.oh.us/Divisions/ConstructionMgt/Materials/Pages/CertifiedSuppliers.aspx (2026-11-28) | R6b:E98 |
| E931 | DIGEST-EXT | FDOT aggregate acceptance page links "Aggregate Sources" listing at mac.fdot.gov/smoreports; that host returned 403 | https://www.fdot.gov/materials/quality/programs/materialsacceptance/documentation/aggregates.shtm (2026-11-28) | R6b:E99 |
| E932 | DIGEST-EXT | Lake Belt mitigation fee 5¢/ton from 2018-01-01 (25¢ 2016; 15¢ 2017); 6¢ water-treatment fee expired 2018-07-01; remitted to DOR monthly | http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0300-0399/0373/Sections/0373.41492.html (2026-11-28) | R6b:E100 |
| E933 | DIGEST-EXT | FDEP Mining & Mitigation: "all Florida mines" web map; ERP jurisdiction split with water-management districts | https://floridadep.gov/water/mining-mitigation (2026-11-28) | R6b:E101 |
| E934 | DIGEST-EXT | MN DNR ARMP: completed/underway/requested counties; Yellow Medicine 2025-07-22; free GIS + PDF; funding-limited | https://www.dnr.state.mn.us/lands_minerals/aggregate_maps/index.html (2026-11-28) | R6b:E102 |
| E935 | DIGEST-EXT | Wisconsin Statewide Parcel Map V12: about 3.56M records; V13 tentatively 2027-06-30; free; FGDB/SHP/REST | https://www.sco.wisc.edu/parcels/data/ (2026-11-28) | R6b:E103 |
| E936 | EXTERNAL-UNVERIFIED | GDOT QPL hub and aggregate-supplier document; older SOP: QPL 1 fine, QPL 2 coarse aggregate sources | https://dot.ga.gov/GDOT/pages/QPL.aspx (search snippet, 2026-11-28) | R6b:E104 |
| E937 | DIGEST-EXT | FHWA state aggregate producer-list links page returned "SERVER ERROR" | https://www.fhwa.dot.gov/pavement/aggregates/producers.cfm (2026-11-28) | R6b:E105 |
| E938 | EXTERNAL-UNVERIFIED | WisDOT approved aggregate report 225-aggrpt.pdf exceeded the 10 MB fetch limit (content not read) | https://wisconsindot.gov/Documents/doing-bus/eng-consultants/cnslt-rsrces/tools/appr-prod/ap-current/225-aggrpt.pdf (2026-11-28) | R6b:E106 |
| E939 | DIGEST-EXT | BLM National MLRS Mineral Materials feature service (modified 2026-10-19) | https://nlsdbpubgis.blm.gov/arcgishub/rest/services/HUB/BLM_Natl_MLRS_Mineral_Materials/FeatureServer (2026-11-28) | R6b:E107 |
| E940 | EXTERNAL-UNVERIFIED | California has no free official statewide parcel layer (county-by-county or commercial) | West sub-agent search (2026-11-28); no single URL | R6b:E108 |
| E941 | EXTERNAL-UNVERIFIED | Utah parcels via UGRC LIR (voluntary county sharing); licence not found | https://services1.arcgis.com/99lidPhWCzftIe9K/ArcGIS/rest/services/Parcels_Utah_LIR/FeatureServer (search, 2026-11-28) | R6b:E109 |
| E942 | DIGEST-EXT | MnDOT aggregate page and NYSDOT approved-materials page URLs tried today returned 404 | https://www.dot.state.mn.us/materials/aggregate.html; https://www.dot.ny.gov/divisions/engineering/technical-services/materials-bureau/approved-materials (2026-11-28) | R6b:E110 |
| E943 | DIGEST-EXT | Iowa Aggregate Source Map feature services (ISU account, 2026-09-08) exist; schema not readable | https://services.arcgis.com/XORNS2fPFySPlBgy/arcgis/rest/services/Iowa_Aggregate_Source_Map_V6_WFL1/FeatureServer (2026-11-28) | R6b:E111 |
| E944 | DIGEST-EXT | Oklahoma DOM page links annual reports, mining production, permit mapping portal map.mines.ok.gov, non-coal permits for review | https://oklahoma.gov/mines.html (2026-11-28) | R6b:E112 |

## Part I — U.S. industry structure, geography and calibration anchors

Source report: `planning/research/R8_us_industry_structure_geography_and_anchors.md` (evidence-rows table). Original row IDs kept in the last column.

| ID | Kind | Statement | Anchor | Report row |
|---|---|---|---|---|
| E945 | DIGEST-EXT | USGS MIS: 2025 U.S. crushed stone = 1,480 Mmt, $26.9B | S18 Table 1 | R8:R8-001 |
| E946 | DIGEST-EXT | USGS MIS: 2025 construction S&G = 923 Mmt, $13.1B | S18 Table 3 | R8:R8-002 |
| E947 | DIGEST-EXT | USGS MIS: 2025 construction aggregates = 2,400 Mmt, $40.0B | S18 Table 5 | R8:R8-003 |
| E948 | DIGEST-EXT | MCS 2026: 2025 crushed stone ≈1.5 Bmt, ≈$27B | S14 | R8:R8-004 |
| E949 | DIGEST-ART | MCS 2026: 2025 construction S&G ≈870 Mmt, ≈$12.6B | S15; DR1:9 | R8:R8-005 |
| E950 | DIGEST-EXT | 2025 crushed stone use: ~72% construction aggregate, 17% cement, 6% lime | S14 | R8:R8-006 |
| E951 | DIGEST-EXT | ~1,400 crushed-stone companies; 3,500 quarries; >180 yards (2025) | S14 | R8:R8-007 |
| E952 | DIGEST-EXT | ~3,400 S&G companies; 6,500 pits; >200 yards (2025) | S15 | R8:R8-008 |
| E953 | DIGEST-EXT | Crushed-stone unit value $13.26/mt (2021) → $18.50e/mt (2025) | S14 | R8:R8-009 |
| E954 | DIGEST-EXT | S&G unit value $10.52/mt (2021) → $14.50e/mt (2025) | S15 | R8:R8-010 |
| E955 | DIGEST-EXT | 2025 crushed-stone imports ≈10 Mmt; 2021–24 Canada 42%, Mexico 23%, Bahamas 15%, Honduras 15% | S14 | R8:R8-011 |
| E956 | DIGEST-EXT | 2025 S&G imports ≈4 Mmt; ~90% from Canada | S15 | R8:R8-012 |
| E957 | DIGEST-EXT | Q2-2026 crushed stone 413 Mmt, +6.8% YoY | S18 Table 1 | R8:R8-013 |
| E958 | DIGEST-EXT | Q2-2026 S&G 261 Mmt, +4.0% YoY | S18 Table 3 | R8:R8-014 |
| E959 | DIGEST-EXT | MIS dollar values are based on 2024 MYB data (projected) | S18 footnote | R8:R8-015 |
| E960 | DIGEST-EXT | MYB 2023: 915 Mmt (59%) of crushed stone had no end-use breakdown | S16 | R8:R8-016 |
| E961 | DIGEST-EXT | MYB 2023: 716 Mmt (74%) of S&G end use unspecified | S17 | R8:R8-017 |
| E962 | DIGEST-EXT | MYB 2023: 397 crushed-stone operations ≥1 Mmt produced ~50.5% of tonnage | S16 | R8:R8-018 |
| E963 | DIGEST-EXT | MYB 2023: 15 crushed-stone operations ≥5 Mmt produced 7.3% | S16 | R8:R8-019 |
| E964 | DIGEST-EXT | MYB 2023: 180 S&G operations ≥1 Mmt produced 26.2% | S17 | R8:R8-020 |
| E965 | DIGEST-EXT | MYB 2023: Louisiana had 0 crushed-stone quarries and 9 yards | S16 | R8:R8-021 |
| E966 | DERIVATION | 2025 NC crushed stone 62.7 Mmt, $1.81B (= $28.87/mt) | S18 Table 2 (derived) | R8:R8-022 |
| E967 | DERIVATION | 2025 GA crushed stone 59.5 Mmt, $1.69B (= $28.40/mt) | S18 Table 2 (derived) | R8:R8-023 |
| E968 | DERIVATION | 2025 MO crushed stone 91.7 Mmt, $846M (= $9.23/mt) | S18 Table 2 (derived) | R8:R8-024 |
| E969 | DIGEST-EXT | 2025 TX construction aggregates 292 Mmt, $5.23B | S18 Table 6 | R8:R8-025 |
| E970 | DERIVATION | 2025 CA construction aggregates 129 Mmt = 3.28 mt/person | S18 Table 6; S27 (derived) | R8:R8-026 |
| E971 | DERIVATION | 2025 MN S&G 49.1 Mmt at $7.94/mt; Q1 = 1.81 Mmt (3.7%) | S18 Table 4 (derived) | R8:R8-027 |
| E972 | DERIVATION | 2025 HI construction aggregates $29.02/mt (6.41 Mmt, $186M) | S18 Table 6 (derived) | R8:R8-028 |
| E973 | DERIVATION | 2025 MS crushed stone 2.18 Mmt at $49.54/mt | S18 Tables 2, 6 (derived) | R8:R8-029 |
| E974 | DIGEST-EXT | MIS: AL, AK, HI, IL, MA, MT, ND, RI, WI not in the quarterly survey; DE, LA, NE withheld | S18 Table 6 notes | R8:R8-030 |
| E975 | DIGEST-EXT | U.S. resident population July 1, 2025 = 341,784,857 | S27 | R8:R8-031 |
| E976 | DERIVATION | 2025 aggregates output per person = 7.02 mt (7.74 st) | S18 ÷ S27 (derived) | R8:R8-032 |
| E977 | DERIVATION | Construction-grade output per person ≈5.8 mt (6.4 st) | S14 share × S18 ÷ S27 | R8:R8-033 |
| E978 | DERIVATION | 2025 output per person: Pacific division 3.83 mt; West North Central 12.55 mt | S18 Table 5; S27 (derived) | R8:R8-034 |
| E979 | DERIVATION | 2025 output per person: NJ 2.95 mt, MA 2.94 mt, WY 36.35 mt | S18; S27 (derived) | R8:R8-035 |
| E980 | DIGEST-EXT | MSHA live Stone mines 4,334 (2,882 active, 1,452 intermittent); 1,059 portable | S19 | R8:R8-036 |
| E981 | DIGEST-EXT | MSHA live S&G mines 6,029 (2,399 active, 3,630 intermittent); 2,963 portable | S19 | R8:R8-037 |
| E982 | DIGEST-EXT | MSHA active underground Stone mines = 108 | S19 | R8:R8-038 |
| E983 | DIGEST-EXT | 2025 Stone operator hours 146.6 M across 4,324 mines; top 10% hold 53.4% | S20 | R8:R8-039 |
| E984 | DIGEST-EXT | 2025 S&G operator hours 66.8 M across 6,242 mines; top 10% hold 51.7% | S20 | R8:R8-040 |
| E985 | DIGEST-EXT | 2025 median operator hours per mine: Stone 13,929; S&G 4,081 | S20 | R8:R8-041 |
| E986 | DIGEST-EXT | 134 Stone mines with >200k hours hold 29.6% of 2025 Stone hours | S20 | R8:R8-042 |
| E987 | DIGEST-EXT | Q3-2026 Stone hours 38.78 M vs 37.99 M in Q3-2025 (+2.1%) | S20 | R8:R8-043 |
| E988 | DIGEST-EXT | Q2-2026 Stone hours 38.37 M vs 38.13 M (+0.6%) | S20 | R8:R8-044 |
| E989 | DIGEST-EXT | 2025 Stone-hours shares: Vulcan 8.0%, MLM 7.4%, CRH 6.9%, Heidelberg 5.0% | S19 + S20 | R8:R8-045 |
| E990 | DIGEST-EXT | Atlas Energy Solutions + Iron Oak hold 3.8% of 2025 S&G hours (frac sand) | S19 + S20 | R8:R8-046 |
| E991 | DIGEST-EXT | MSHA lists "Summit Materials LLC" as controller of 15 live Stone + 42 live S&G mines | S19 | R8:R8-047 |
| E992 | DIGEST-EXT | MLM is controller of 240 live Stone mines; CRH 199; Vulcan 194 | S19 | R8:R8-048 |
| E993 | DIGEST-EXT | Vulcan had 425 active aggregates facilities, 71 asphalt and 76 concrete at YE2025 | S1 Item 1 | R8:R8-049 |
| E994 | DIGEST-EXT | Vulcan 2025 aggregates production 227.7 Mst (2024: 224.2; 2023: 236.0) | S1 Item 2 | R8:R8-050 |
| E995 | DIGEST-EXT | Vulcan P&P reserves 16,555.7 Mst; 63% owned / 37% leased | S1 Item 2 | R8:R8-051 |
| E996 | DIGEST-ART | Vulcan shipments: ~80% truck direct, ~15% via rail/water yard, <5% direct rail/water | S1 Item 1; DR1:19 | R8:R8-052 |
| E997 | DIGEST-EXT | Vulcan: railcar ≈4–5 truckloads; barge ≈65; vessel ≈2,500 | S1 Item 1 | R8:R8-053 |
| E998 | DIGEST-EXT | Vulcan top-10 states = 90% of revenue (CA, TX, GA, TN, VA, NC, FL, AL, SC, AZ) | S1 Item 1 | R8:R8-054 |
| E999 | DIGEST-EXT | Vulcan owns 88% of Orca (BC); a CSL Americas contract ships BC rock to CA and HI | S1 Item 1 | R8:R8-055 |
| E1000 | DIGEST-EXT | Vulcan freight-adjusted ASP: 2025 $21.98/st; 2024 $21.08; 2023 $19.02 | S1 MD&A | R8:R8-056 |
| E1001 | DIGEST-EXT | Vulcan 2025 cash gross profit $11.33/st | S1 MD&A | R8:R8-057 |
| E1002 | DERIVATION | Vulcan 2025 freight and delivery revenue $1,215.2M (= $5.36/st on 226.8 Mst) | S1 (derived) | R8:R8-058 |
| E1003 | DIGEST-EXT | Vulcan Q3-2026 shipments 62.7 Mst, −3% YoY | S2 | R8:R8-059 |
| E1004 | DIGEST-EXT | Vulcan Q3-2026 freight-adjusted ASP $22.84/st, +4% YoY | S2 | R8:R8-060 |
| E1005 | DIGEST-EXT | Vulcan Q3-2026 cash gross profit $11.95/st | S2 | R8:R8-061 |
| E1006 | DIGEST-EXT | Vulcan Q3-2026 freight-adjusted cash cost $10.89/st, +7% (+3% ex-diesel) | S2 | R8:R8-062 |
| E1007 | DIGEST-EXT | Vulcan sold CA ready-mix + USVI aggregates/ready-mix in Q2-2026 for $722.1M | S3 | R8:R8-063 |
| E1008 | DIGEST-EXT | Vulcan 2026 acquisitions totaled $290.6M (CO and TX aggregates, CA asphalt, KY, TN) | S3 | R8:R8-064 |
| E1009 | DIGEST-EXT | Vulcan 2026-06-08: acquired Brannan's rail-connected Lamar, CO quarry and a DFW yard | S13 | R8:R8-065 |
| E1010 | DIGEST-EXT | Calica: NAFTA tribunal (Jul-2026) found a violation with negligible damages; ICSID claim filed Oct-2026 | S3 | R8:R8-066 |
| E1011 | DIGEST-EXT | MLM 2025 aggregates shipments 198.5 Mst (+3.8%); pricing +6.9% | S4 MD&A | R8:R8-067 |
| E1012 | DIGEST-EXT | MLM had 89 aggregates yards; rail network serves TX, the Southeast and the Gulf | S4 MD&A p.44 | R8:R8-068 |
| E1013 | DIGEST-EXT | MLM Bahamas contract of affreightment expires 2026; Nova Scotia 2027 (take-or-pay) | S4 MD&A p.44 | R8:R8-069 |
| E1014 | DIGEST-EXT | MLM 2024 ex-freight ASP: SW S&G $18.74/st vs SW stone $15.70; West S&G $20.70 vs stone $17.22 | S4 Item 2 | R8:R8-070 |
| E1015 | DIGEST-EXT | MLM–QUIKRETE exchange closed 2026-02-23: ~20 Mst/yr (VA, MO, KS, Vancouver) + $450M | S5 | R8:R8-071 |
| E1016 | DIGEST-EXT | MLM–Lhoist NA closed 2026-08-21: $7.0B cash + 10,953,543 shares (~$12.9B) | S5 | R8:R8-072 |
| E1017 | DIGEST-EXT | MLM acquired New Frontier Materials (St. Louis, >8 Mst/yr) 2026-05-15 | S5 | R8:R8-073 |
| E1018 | DIGEST-EXT | MLM Q3-2026 reported ASP $22.41/st (−3.6%); organic $23.48/st (+1.0%) | S5 | R8:R8-074 |
| E1019 | DIGEST-EXT | MLM Q3-2026 shipments 67.1 Mst (+15.9%); organic 57.3 Mst (−1.1%) | S5 | R8:R8-075 |
| E1020 | DIGEST-EXT | CRH completed the Arcosa acquisition 2026-10-23 at $150/share, EV ~$8.5B | S7 | R8:R8-076 |
| E1021 | DIGEST-ART | CRH 2025 Americas annualized aggregates volume 231.1 Mst, including internal use | S6; DR1:21 | R8:R8-077 |
| E1022 | DIGEST-EXT | CRH U.S.: 736 quarries/pits; extraction 204.5 Mst in 2025 | S6 Item 2 | R8:R8-078 |
| E1023 | DIGEST-EXT | CRH U.S. reserves 18,344 million short tons (81% hard rock) | S6 Item 2 | R8:R8-079 |
| E1024 | DIGEST-EXT | Arcosa 2025 production 33.3 Mst; ~42 Mst shipped incl. specialty and asphalt (>80% aggregates) | S9 Item 2 | R8:R8-080 |
| E1025 | DIGEST-EXT | Knife River: 208 active aggregates sites; 32.5 Mst sold in 2025; ~35% internal use | S8 | R8:R8-081 |
| E1026 | DIGEST-EXT | Knife River 2025 ASP incl. freight: crushed stone $21.55/st, S&G $14.39/st | S8 | R8:R8-082 |
| E1027 | DIGEST-EXT | Amrize: 467 aggregates operations; reserves from 376 pits and quarries | S10 Item 2 | R8:R8-083 |
| E1028 | DIGEST-EXT | Granite 2025 aggregates production 22.8 Mst; reserve price assumption $5–$40/st | S11 Item 2 | R8:R8-084 |
| E1029 | DIGEST-EXT | Eagle: Central Texas aggregates capacity 2,500 kst/yr; Kansas City plant not operating | S12 Item 1 | R8:R8-085 |
| E1030 | DIGEST-EXT | DOJ MLM/TXI: divest North Troy quarry (Mill Creek, OK) plus Dallas and Frisco rail yards | S21 FR 2014-15959 | R8:R8-086 |
| E1031 | DIGEST-EXT | TXI CIS: quarry-to-yard rail hauls of 100–200 miles; yards take 75–100-car unit trains | S21 FR 2014-15959 | R8:R8-087 |
| E1032 | DIGEST-EXT | DOJ Vulcan/Florida Rock: markets in Atlanta (submarkets), Chattanooga, South Hampton Roads | S21 FR 07-5902 | R8:R8-088 |
| E1033 | DIGEST-EXT | DOJ MLM/Bluegrass: Forsyth/N Fulton GA and Washington Co. MD; Beaver Creek quarry divested | S21 FR 2018-09458 | R8:R8-089 |
| E1034 | DIGEST-EXT | DOJ CRH/Pounding Mill: 4 WV counties; >80% share; Pounding Mill quarry → Salem Stone | S21 FR 2018-14192 | R8:R8-090 |
| E1035 | DIGEST-EXT | DOJ Vulcan/Aggregates USA: Knoxville, Tri-Cities, Abingdon → Blue Water Industries | S21 FR 2018-00578 | R8:R8-091 |
| E1036 | DIGEST-EXT | DOJ 2026 CRH (APAC-TN)/Standard: Shelby County TDOT HMA; Tuggle Rd and Millington → Dunn | S21 FR 2026-16850 | R8:R8-092 |
| E1037 | DIGEST-EXT | DOJ 2026 Taiheiyo/CalPortland: San Diego ready-mix; 3 plants → Holliday Rock | S21 FR 2026-11658 | R8:R8-093 |
| E1038 | DIGEST-EXT | Taiheiyo CIS: ready-mix delivery window ~90 minutes, often ~30 minutes of driving | S21 FR 2026-11658 | R8:R8-094 |
| E1039 | DIGEST-EXT | NJ AG v. CRH & Arcosa, D.N.J. 2:26-cv-13625 (filed 2026-10-20): 5 HMA plants divested | S22 | R8:R8-095 |
| E1040 | DIGEST-EXT | FTC CRH/Ash Grove: Omaha S&G → MLM; Johnson Co. KS quarries → Summit | S21 FR 2018-13190 | R8:R8-096 |
| E1041 | DIGEST-EXT | PPI WPU1321 Oct-2026 = 562.372 (P), +6.1% YoY | S23 | R8:R8-097 |
| E1042 | DIGEST-EXT | PPI PCU212321212321 (construction S&G) Oct-2026 +7.5% YoY | S23 | R8:R8-098 |
| E1043 | DIGEST-EXT | PPI PCU327320327320 (ready-mix) Oct-2026 +2.4% YoY | S23 | R8:R8-099 |
| E1044 | DIGEST-EXT | PPI PCU324121324121 (asphalt paving mixture) Oct-2026 +7.8% YoY | S23 | R8:R8-100 |
| E1045 | DIGEST-EXT | U.S. on-highway diesel: 2025 average $3.660/gal; Sep-2026 average $6.291/gal | S24 | R8:R8-101 |
| E1046 | DIGEST-EXT | Diesel 2026-11-23: U.S. $5.695; Gulf Coast $5.294; California $7.436 per gal | S24 | R8:R8-102 |
| E1047 | DIGEST-EXT | Industrial electricity Sep-2026: U.S. 9.52¢/kWh; TN 6.81¢; CA 24.17¢ | S25 | R8:R8-103 |
| E1048 | DIGEST-EXT | QCEW 2025 NAICS 2123: 103,242 jobs; average annual pay $88,990 | S26 | R8:R8-104 |
| E1049 | DIGEST-EXT | QCEW 2025 NAICS 212321: 32,072 jobs; $87,720 | S26 | R8:R8-105 |
| E1050 | DIGEST-EXT | ATRI (2025 data): $2.336/mile all-in; $1.854/mile ex-fuel | S28 | R8:R8-106 |
| E1051 | DERIVATION | Truck ≈$0.19 per ton-mile one-way at 25 st payload with empty return | S28 (derived) | R8:R8-107 |
| E1052 | EXTERNAL-UNVERIFIED | Aggregate haul cost $0.15–$0.25 per ton-mile one-way | DR2:144 | R8:R8-108 |
| E1053 | DIGEST-EXT | LCA: Oct-2026 Lakes limestone 2.95 M tons (−7.8%); YTD 18.8 M tons (−17.7%) | S29 | R8:R8-109 |
| E1054 | EXTERNAL-UNVERIFIED | QUIKRETE–Summit closed 2025-02-10 at ~$11.5B EV | DR2:81 | R8:R8-110 |
| E1055 | EXTERNAL-UNVERIFIED | Arcosa at announcement: 109 quarries and yards, 19 terminals, ~35 Mst 2025 shipments | DR1:23 | R8:R8-111 |
| E1056 | UNTESTED | USGS Q2-2026 +6.8% stone growth overstates activity (MSHA hours +0.6%); test with the next MIS revision | S18, S20 | R8:R8-112 |
| E1057 | UNTESTED | Vulcan-implied diesel intensity ≈0.2 gal/st; test against EIA 2025 monthly and 10-K gallons | S2, S24 | R8:R8-113 |
| E1058 | UNTESTED | TX S&G hours share (18.3%) exceeds tonnage share (10.8%) because of frac sand; test by excluding SIC 1446 and frac controllers | S18, S20 | R8:R8-114 |
| E1059 | OPEN | Amrize 10-K "tons": metric vs short basis unresolved | S10 | R8:R8-116 |

