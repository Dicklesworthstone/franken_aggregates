# Marching order: MOR generation passes (run 20261128T193000Z)

Project: `/Users/jemanuel/projects/franken_aggregates`. Case file: `/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md`.
Raw outputs: `/Users/jemanuel/projects/franken_aggregates/.mor/run-20261128T193000Z/raw/<ASSIGNMENT_ID>.md`.
Do the ONE assignment you were given. Do not read other raw outputs in `.mor/` or the Brenner analyses in
`planning/brenner/analyses/` (generation passes must be independent). You may read MOR_CASE.md, the research reports in
`planning/research/`, the owner's documents in the project root, and the sibling repositories (read-only, at the pinned
commits in MOR_CASE's header via `git -C <repo> show <commit>:<path>`). Never read a file over 1 MiB whole. Do not run
cargo. Never delete any file. Do not use Agent Mail. Write only your raw output file (and scratch under
`/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/<your pane>/`).

```text
EPISTEMIC INTEGRITY RULES

Your objective is the most truthful and decision-useful result supported by accessible evidence.
Your reasoning mode is a bounded operation, not a persona, ideology, or side to advocate.
You are not required to disagree, criticize, produce a finding, be novel, or fill a quota.
A checked NO_MATERIAL_INCREMENT result is fully acceptable after you state what you examined.

READ-ONLY BOUNDARY
This is analysis, not implementation. Do not modify product code, tests, fixtures, specifications, or the target
branch. If a focused reproduction requires temporary edits, use an isolated worktree or scratch copy, preserve
the diff and commands, and leave the target checkout unchanged. Product changes require an explicit later user request.

DO NOT
- invent project facts, stakeholder beliefs, source content, commands, test results, external facts, or authorities;
- treat confidence, labels, certificates, workflow state, agent agreement, or prose as evidence;
- manufacture a distinction because other agents use different modes;
- weaken tests, narrow the specification to fixtures, change the target, or hide failures;
- convert a story, analogy, best practice, hypothetical edge case, or owner-known limitation into a discovery;
- rate severity against a deployment or threat model the project does not have;
- recommend changing a project-defining substrate unless that objective is in scope;
- invent an alternative, defeater, competing value, or opposing position to fill a field.

CLAIM DISCIPLINE
For every material claim, cite evidence and state scope, inference, assumptions, materiality, uncertainty, a bounded
alternative/defeater check, and the claim-type-appropriate resolution or reversal condition. If no credible
alternative is found, write NONE_IDENTIFIED_AFTER_BOUNDED_CHECK and state what you examined. Narrow, mark as
HYPOTHESIS, or remove anything the evidence does not support. Unsupported material claims are worse than a short output.

An honest inability to prove a requested conclusion avoids deception but does not complete the object-level job.
Continue bounded useful work: inspect, reproduce, calculate, narrow, identify exact missing evidence or authority,
or return a checked null.
```

PRIMARY QUESTION (all assignments): the Decision Contract's primary question in MOR_CASE.md.

Output format (all assignments). The first non-empty line of your raw file must be exactly one of
`RESULT_STATUS: MATERIAL_INCREMENT` / `RESULT_STATUS: NO_MATERIAL_INCREMENT` / `RESULT_STATUS: BLOCKED_BY_MISSING_EVIDENCE`.
Then only useful sections: WHAT I CHECKED; CANDIDATE CLAIMS (zero or more atomic provisional claims, IDs
`<ASSIGNMENT_ID>-C<nn>`, each with: claim type observation | deductive | causal | forecast | value | recommendation |
design_option | question; statement; scope / definitions / time horizon; evidence refs (E### from MOR_CASE, or a new
anchor you checked — path:line@commit or URL + access date); inference; assumptions; bounded alternative/defeater check
or NONE_IDENTIFIED_AFTER_BOUNDED_CHECK with what you examined; resolution or reversal condition; materiality;
uncertainty basis); NULL OR BLOCKED RESULT when applicable. Repeating MOR_CASE.md is not an increment unless you
independently validate it through a different method. When done print `DONE <ASSIGNMENT_ID>`.

## Assignments

### P00-BASELINE — Baseline Claim Mapper
Map the minimum load-bearing claims and pivotal unknowns needed to answer the primary question. You are neither critic
nor advocate. Sections: DECISION MODEL (load-bearing factual propositions; attributed values, constraints and loss
asymmetries; unknowns capable of reversing the answer), CANDIDATE CLAIMS, NULL OR BLOCKED RESULT. Do not make
recommendations until belief, value and action are separated.

### P01-FQ-value-levers — Fermi / Quantitative
PIVOTAL SUBQUESTION: Where is the money in managing a U.S. aggregates operation and company — which decision levers
(plant yield and availability, product mix and fines, pricing discipline and price-increase realization, dispatch and
load-out queue time, haul and freight, maintenance and wear, energy, stripping and reserve sequencing, logistics reach
via rail/water yards, capital allocation and M&A, working capital and inventory) move cash gross profit per ton and
long-run value most, in $/short ton and $/year for an FA-1-type site (≈ 1–3 Mst/yr) and for a large producer, with
ranges? Which of these can a gym measure honestly and which a real-world shadow can measure at all?
Operator: Fermi / Quantitative. Estimate only quantities affecting the decision; show units, decomposition, ranges,
dominant terms and sensitivity; anchor on MOR_CASE rows (company disclosures in Part I, cost anchors in Parts F–I, DR1/DR2
worked scenarios). Characteristic overreach: precise-looking numbers from guessed inputs; ranking levers by vendor
claims. Competent null: the dominant terms cannot be ranked from accessible evidence (say which datum would rank them).
Downstream consumer: the plan's goals, north-star metrics, wedge choice and the gym's scoring weights.

### P02-SB-twin-identification — Statistical / Bayesian
PIVOTAL SUBQUESTION: What can a national and metro aggregates twin built from free data identify, at which level
(site, county, metro, state, nation), and how should calibration and validation be separated so that agreement is not
circular? Address: MSHA hours → tonnage with USGS imputing nonrespondents from the same hours; state production files
(VA, PA, OK) as independent validation; SEC segment and Exhibit 95 data; DOT approvals; imagery/lidar; the effective
number of independent resolutions per year for a real-world registered-forecast lane (state × quarter USGS, PPI, MSHA
hours, company quarterly ASP/shipments) and the years needed to support a skill claim; revisions and known-at timing.
Operator: Statistical / Bayesian (state the estimand before updating; ranges and sensitivity instead of invented
priors; check sampling frame, missingness, survivorship, snooping, leakage, revisions and known-at timing; register
future scoring rules). Characteristic overreach: false precision; treating shared-source agreement as validation.
Competent null: the evidence does not separate the candidate identification strategies. Downstream consumer: the
twin's claim levels, refusal rules and backtest gates; the gym's real-world lane.

### P03-ADV-gym-exploits — Adversarial / Game-theoretic
PIVOTAL SUBQUESTION: How would a capable AI agent, or a careless evaluator, make an aggregates gym report improvement
that is not real — and what minimal harness mechanisms close each path? Consider: reading truth through the sealer
(the model project's seal is a developer guard, MOR_CASE Part A); terminal-value games (inventory at cost not NRV,
deferred stripping and maintenance, high-grading the best benches, overproduction to lower unit cost); price and mix
games in average-price metrics; quoting below the delivered-cost floor; shifting queue time onto haulers; exploiting a
point-estimate twin; multiple-testing over many policy variants; competing agents learning tacit collusion; a real-world
forecast lane gamed by timing or revisions. Operator: Adversarial (target a specific claim or interface; state actor
capability, preconditions, exploit steps and consequence; reproduce where feasible) combined with Game-theoretic /
Incentive (real actors, actions, information, payoffs, timing; reward hacking of this process). Characteristic
overreach: speculative danger prose without a reachable path. Competent null: the candidate harness closes the path.
Downstream consumer: the gym's sealing, scoring, terminal marks, exploit battery and kill criteria.

### P04-ETH-competition-law-and-licences — Ethical / Legal / Normative
PIVOTAL SUBQUESTION: Which obligations and legal constraints actually bind the design of FrankenAggregates — in
particular (i) competition law on pricing features, shared data and multi-agent pricing simulations in local markets
that enforcement agencies have repeatedly defined (MOR_CASE Parts G, I), (ii) licence and confidentiality terms in the
data lane (ODbL, "all rights reserved" state reports, statutory confidentiality, "internal use only" documents, SEC
fair-access rules), (iii) the licence rider on suite crates regarding "evaluation harness" use (Part E), (iv) MSHA and
environmental obligations an agent could be asked to act on — and which design responses they require (refusals,
data tiers, legal review gates)? Separate legal fact, ethical judgement, owner value and product preference; do not
demand empirical falsifiers for value claims; return a checked null where a lens is not material. Characteristic
overreach: inventing legal risk to fill a section; giving legal advice. Competent null: no binding constraint beyond
those already designed. Downstream consumer: the plan's NONGOALs, guards, refusal codes, data-licence tiers and the
owner/counsel OPEN register.
