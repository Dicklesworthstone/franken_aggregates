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

## Pivotal Unknowns (neutral list)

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


