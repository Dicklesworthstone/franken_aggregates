# Marching order: write one part of COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md

Root: `/Users/jemanuel/projects/franken_aggregates`. You write ONE part file in `planning/plan_parts/`. The lead
integrates all parts into the final plan, so write final plan prose, not notes about the plan.

## What the plan is

FrankenAggregates: a complete bottom-up simulation system and "gym" for doing and studying every aspect of U.S.
aggregates management (crushed stone, sand and gravel; deposit and rights, drill and blast, crushing, screening and
washing, stockpiles and custody, quality and DOT source approvals, maintenance and energy, load-out, scale house,
dispatch and haul, markets and pricing, rail/barge terminals and yards, permitting and MSHA/environmental
obligations, reclamation, accounting and tax, reserves, valuation, capital allocation and M&A), plus a national and
metro digital twin built from free public data (MSHA, USGS, state production files, DOT approvals, SEC filings,
federal networks), so that AI agents can run entire aggregates companies end to end — with sealed-truth worlds that
score agents honestly and a read-only path to shadow real companies later. Built in Rust on asupersync and the
franken suite, leveraging and expanding FrankenSim and its materials database (matdb). franken_mining's plan is the
worked example of the pattern (`~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`;
never read it whole — grep for the section you need) and franken_forestry's
(`~/projects/franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`) is the most recent sibling in the
same house style.

## Read first (mandatory, in this order)

1. `planning/PLAN_SPINE.md` — binding names, labels, ID families, outline (§S8), crate atlas (§S9), refusal blocks
   and exit codes (§S10), program invariants (§S11). Never contradict it; if you must, write `SPINE-CONFLICT:` at the
   top of your file with the reason and continue with the spine's choice.
2. `planning/brenner/analyses/ADJ_lead_X1-X8.md` — adjudicated rulings. **Rulings override the B-pass text.**
3. Your part's sources (table below): Brenner passes `planning/brenner/analyses/B*.md` and their cross-exams `X*.md`;
   MOR raw passes `.mor/run-20261128T193000Z/raw/P0*.md` (and `MOR_CLAIMS.jsonl` if present: cite audited `C###`
   ids, never REJECTED claims); `MOR_CASE.md` (header, Verification Ledger, your Parts A–I); the idea wizard
   `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` (fold in the ideas mapped to your part); research digests
   `planning/research/R1…R8` (secondary; the Verification Ledger records corrections); the owner's documents in the
   root (`deep_research_prompt.md`, `deep-research-results-chatgpt.md`, `deep-research-results-chatgpt-jeprompt.md`:
   owner intent and domain survey, unverified secondary material).

## Content rules

- Section template per subsystem (spine §S6): **What it owns and decisions served** (base rates/FACTs) → **Verdicts
  on method** (table: candidate | verdict | role, citing H-B… and X…/ADJ anchors) → **Decisions** (ADR-<AREA>-nn,
  each with a one-paragraph why) → **Types and interfaces** (Rust sketches, DESIGN; persisted types named) →
  **Invariants** (INV-<AREA>-n) and guards → **Refusals** (codes from your spine §S10 block, with exit code and the
  next command) → **Verbs** (`fquarry <noun> <verb>` with key flags) → **Gates and kills** (arithmetic shown or cited;
  fallbacks pre-named) → **OPEN** (owner, deadline milestone, fail-closed default) → **What it does not claim**.
- Labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / [U] as in the spine. Every load-bearing FACT carries an anchor:
  `E###`, `path:line@commit`, a command, or a URL with access date. Never invent a citation, number, statute, rule,
  URL or company figure. If you cannot verify something cheaply, mark it [U] or OPEN. Cheap read-only checks are
  allowed (grep, sed, `git -C <repo> show <commit>:<path>`, `python3 -I` on existing probe scripts in
  `planning/brenner/deliverables/scripts/`). Sibling repos are read-only. No cargo builds. Never delete any file.
- Numbers carry units, support, basis and label (spine §S2). Show the arithmetic for every gate or cite the probe
  script that computes it.
- Agent ergonomics is first-class: for each subsystem say what an agent sees (verbs, envelope fields, refusals with
  fixes, `next_actions`) and what it may and may not do, in which world (Sim/Replay/Shadow/Reality).
- Aggregates realism is first-class: name the real decision (who decides, how often, with what data, what it is
  worth in $/st or $/yr where evidence allows) before the machinery. Prefer the industry's own vocabulary
  (CSS, tph, saleable yield, minus-#200, FOB, delivered, haul cycle, load-out, scale ticket, LA abrasion, ASR,
  source approval, letting, stripping ratio, ARO, depletion).
- Decisions, not essays: short paragraphs, tables for registers, bullets for lists. Wrap lines at ≤ 118 columns.
  No process history ("pass B4 said…") in body prose beyond the anchor tags; state the decision and cite the anchor.
- Use `## <n>. <Title>` for section titles exactly as numbered in spine §S8 and `### <n>.<k> <Title>` for
  subsections. Do not write Part headings (`#`).
- End your file with a fenced block tagged `PART-REGISTERS` listing every new ID you define (ADR, INV, G-, refusal
  codes, GATE, KILL, BET, OPEN, KA/KAT/PX, FMT, UA-) one per line as `ID | one-line meaning | section`. The lead builds
  the registers and appendices from these blocks. Reuse an existing ID rather than minting a synonym; grep the other
  finished parts in `planning/plan_parts/` first.

## Parts

| Part id | Sections (spine §S8) | Target lines | Primary sources |
|---|---|---|---|
| P01 (lead) | Part 0 §0.1–§0.5, Part I §1–§7 | 600–800 | all; P00, P01, idea wizard, question_of_record, MOR_CASE header |
| P2 | Part II §8–§13 epistemic core | 800–1,000 | B1 wire/core types, B6 measurand/identity/bitemporal, B7 envelope/ledger/witness, B3 forecast lane, P02, R1, MOR_CASE Part A, mining/forestry Part II |
| P3A | §14 deposit/rights/reserves state, §15 drill/blast/extraction, §16 plant and slates, §17 stockpiles/custody/Tally, §18 quality/specs/approvals | 1,000–1,250 | B2 + X5, B1 Whiten/aggdb/TxDOT + X1, B5 Tally/KA + X2, R2, R3, R7, MOR_CASE B, C, F |
| P3B | §19 maintenance/wear/energy/fleet, §20 load-out/scale/dispatch/haul, §21 markets/demand/pricing/commercial + wall, §22 logistics reach (rail, barge, terminals, yards) | 1,000–1,250 | B4 + X4, B2 campaign, B7 admission + X8, P01, P04, R2, R7, R8, MOR_CASE F, G, I |
| P3C | §23 obligations, §24 field ops/connectors/twin of record, §25 accounting/tax/FA bridge, §26 valuation/capital/M&A, §27 DecisionCards/PlanOfRecord/company tier | 1,000–1,250 | B7 + X8, B8 + X7, B3 DecisionCard, R4, R7, R8, P04, MOR_CASE D, F, I |
| P4 | Part IV §28–§31 national and metro twin | 900–1,150 | B6 + X6, B4 reachability, B5 bench/MVC + X2, P02, R6a, R6b, R8, MOR_CASE G, H, I |
| P5 | Part V §32 gym, §33 agency and assurance, §34 agent surface | 1,050–1,250 | B3 + X3, B7 + X8, B5 gates + X2, P03, P00, idea wizard #1, #11, #13, #24, #30 |
| P6A | Part VI §35 postures/closures/pins, §36 crate atlas/scope, §37 FrankenSim and matdb expansion, §39 FA bridge and upstream asks | 800–1,000 | B1 + X1, B8 FA seam + X7, R3, R4, R5, P00, MOR_CASE A, C, D, E |
| P6B | Part VI §38 public-data lane + Appendix E public-data catalog + Appendix F licensing and confidentiality register | 750–950 | R6a, R6b, B5 + X2, B6 sources + X6, P02, P04, MOR_CASE G, H (Verification Ledger rows) |
| P7 (lead) | Part VII §40–§44 | 400–600 | part registers, B5 pre-mortem, all kills |
| P8 (lead) | Part VIII §45–§47 | 600–900 | part registers, B5 milestones, all gates |

When done, print exactly: `PART <id> DONE planning/plan_parts/<id>.md <line count>`.
