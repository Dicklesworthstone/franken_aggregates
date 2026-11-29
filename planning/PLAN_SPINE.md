# PLAN SPINE — FrankenAggregates (binding conventions for every plan writer)

Status: DRAFT v0.2 (2026-11-28; ADJ X1–X4, X6, X8 applied). Owner: lead operator. Every writer of
`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` follows this file. A deviation goes back to the lead, not into prose.
Cross-exam adjudication (`planning/brenner/analyses/ADJ_lead_X1-X8.md`) may amend §S7–§S10; amendments are recorded
here with the ruling id.

## S1. Names (ADR-NAME-01)

- Product **FrankenAggregates**. Repo `~/projects/franken_aggregates`.
- Crate prefix **`fquarry-`**. Binaries: `fquarry` (CLI), `fquarryd` (optional service), `fquarry-sealer` (sealed
  truth, own package and binary under its own OS user from M0; §S9), `fquarry-verify` (offline auditor, std-only), `fquarry-mirror`
  (non-agent public-data mirror, own account; ingest closure), `fquarry-mcp` (MCP projection, own closure),
  `fquarry-tui` (read views, M2+). Refusal codes **`FQUARRY-REF-nnn`**. Env vars `FQUARRY_*`. File magic `FQRY`.
- Why (E024, E592–E594, B1 §8): `fa`/`fad` are franken_accounting's binaries and the integration runs `fa --json`
  as a subprocess, so an `fa*` prefix is ambiguous in logs, process tables and docs. `fagg` reads as a slur.
  `fquarry`, `fquarry-core` and `franken-aggregates` returned 404 on crates.io on 2026-11-28 (B1). A quarry is the
  canonical aggregates asset; sand-and-gravel pits are covered by the same word in agent vocabulary.
- Default if the owner does not ratify by M0: keep `fquarry-` (OPEN-NAME-1, fail-closed default = `fquarry-`).

## S2. Labels and tags (inherited from franken_mining and franken_forestry, unchanged)

- **FACT** verified, with `path:line@commit`, a command, a URL with access date, or a MOR_CASE `E###`.
  **DESIGN** proposed. **HYPOTHESIS** testable, untested. **TARGET** measurable goal. **OPEN** unresolved, always with
  an owner, a deadline milestone and a **fail-closed default**. **[U]** literature or source not verified locally.
- Anchors: MOR_CASE `E###` (Verification Ledger outcomes CORRECTED/PARTIAL override the row text); Brenner
  hypotheses `H-B<n>-<x>` and beads `bb-***`; cross-exams `X<n>`; adjudication rulings `ADJ-X<n>-<k>`; MOR audited
  claims `C###`; idea-wizard ideas `IW-nn`.
- No naked numbers: every number carries units, support (site/lot/day/county/metro/state/nation), basis
  (short ton vs metric tonne, dry vs as-received, FOB vs delivered, reported vs organic ASP, cash vs standard gross
  profit), as-of date, and whether it is FACT, DERIVATION (inputs shown) or ASSUMED.

## S3. ID families

| Family | Form | Example |
|---|---|---|
| Goals / non-goals / anti-goals | `GOAL-n`, `NONGOAL-n`, `ANTI-n` | NONGOAL-3 |
| Program bets | `BET-n`; area bets `BET-<AREA>-n` | BET-TWIN-2 |
| Architecture decisions | `ADR-<AREA>-nn` | ADR-PLANT-03 |
| Invariants | `INV-P<n>` (program), `INV-<AREA>-n` | INV-TALLY-2 |
| Guards | `G-<NAME>-n` | G-WALL-1 |
| Refusals | `FQUARRY-REF-nnn` (blocks in §S10) | FQUARRY-REF-701 |
| Gates | `GATE-<AREA>-nn` | GATE-SEAL-01 |
| Kills | `KILL-<AREA>-<n|NAME>` with a pre-named fallback | KILL-WEDGE-SPLIT |
| Open items | `OPEN-<AREA>-n` (owner, deadline milestone, fail-closed default) | OPEN-LIC-1 |
| Risks / pre-mortem | `RISK-nn`, `PM-n` | PM-3 |
| Known answers | `KA-AGG-nn` (domain), `KAT-AGG-nn` (accounting/tax via FA) | KA-AGG-07 |
| Planted exploits | `PX-AGG-nn` | PX-AGG-07 |
| Formats | `FMT-<NAME>-n` | FMT-ENV-1 |
| Upstream asks | `UA-<REPO>-n` (FSIM, FA, AS, FSQL, FNX, FSCI, FMCP, FTUI) | UA-FSIM-2 |
| Work packages | `WP-nn` | WP-06 |
| Beads (plan) | `BD-nnn`, table `| Bead | Title | Depends on | Done when |` | BD-031 |
| Milestones | `M0` month 3 · `M1` month 6 · `M2` month 12 · `M3` month 18 · `M4` month 24 (B5) | M2 |
| Flagships | `FA-1`…`FA-5` (question_of_record.md) | FA-2 |
| Flagship programs | `FP-1`…`FP-8` (cross-archetype capability programs, ADJ-E1-49) | FP-4 |

Areas (use these, not synonyms): NAME, CORE, CLAIM, LEDGER, RT (runtime), SUB (substrate), DATA, GEO, TWIN, DEP
(deposit/geology/rights), BLAST, PLANT, WASH, TALLY (inventory/custody), QUAL (quality/specs/approvals), MAINT,
DISP (load-out/scale/dispatch), HAUL, MKT (markets/pricing/commercial), WALL (competition wall), LOGI
(rail/water/terminals), OBL (obligations), FIELD (connectors), ACCT, TAX, RES (reserves), CAP (capital/M&A), DEC
(DecisionCards/PlanOfRecord), GYM, SEAL, FCST, AUTH (agency/mandates), SURF (agent surface), LIC, SCOPE, VERIFY, PROC (procurement), STUDY (operator-run studies and evaluation
designs).

## S4. Plan outline (parts)

Part 0 Document control · Part I Thesis · Part II Epistemic core · Part III The aggregates enterprise end to end ·
Part IV The national and metro twin · Part V The gym, agency and the agent surface · Part VI Substrate, suite,
FrankenSim and data · Part VII Verification, gates, kills and risks · Part VIII Milestones, work packages and beads ·
Appendices. (Section-level outline §S8.)

## S5. "Implemented" (seven parts; inherited)

A capability is Implemented only when all hold: (1) code merged; (2) its CONTRACT.md states inputs, outputs,
invariants, refusals and no-claims; (3) unit tests and at least one known-answer or oracle test; (4) its gate record
exists with arithmetic and the command that produced it; (5) it is reachable from a registered verb (or is a
library used by one); (6) its claims carry evidence class and provenance; (7) a fresh agent can use it from
`fquarry robot-docs` alone. Anything less is "exists", "scaffolded" or "planned" — say which.

## S6. Style

Decisions, not essays. Short paragraphs; tables for registers. Each subsystem section follows:
**What it owns and decisions served** (base rates as FACT) → **Verdicts on method** (candidate | verdict | role, with
H-B and X anchors) → **Decisions** (ADR with a one-paragraph why) → **Types and interfaces** (Rust sketches, DESIGN)
→ **Invariants and guards** → **Refusals** (code, exit, next action) → **Verbs** (`fquarry <noun> <verb>`) →
**Gates and kills** (arithmetic shown or cited) → **OPEN** → **What it does not claim**. Lines ≤ 118 columns.
No process history in body prose beyond anchor tags.

## S7. Program-level choices already settled (Brenner verdicts; cross-exam may amend)

1. **Postures** (B1): Consume, Lift, Data, Worker, Oracle, Pattern; four Cargo closures — `main`
   (`asupersync =0.7.0`, one package id, owned by `fquarry-runtime`, stable toolchain), `ingest` (`fsqlite =0.5.1`
   isolated), `mcp` (`fastmcp-rust =0.14.0`, M2), `oracle` (dev-only: HiGHS, NetworkX, SciPy, fsci-* 0.5.1,
   PROJ/GDAL/PDAL); a closure is created when an admitted consumer needs it (ADJ-P-3) — plus
   franken_accounting strictly out of process (`fa --json`, digest-pinned) and FrankenSim never linked in v1
   (lift stable leaf files with hashes; `xtask matdb-pack` parity on the verification runner only). Closures share one std+serde
   `fquarry-wire` crate and content-addressed `exchange/` files. Kernels never see a `Cx`.
2. **Admission** (B1): a Consume row is admitted only when `xtask check-stack-use` proves one runtime package id per
   closure per target, a non-test `asupersync::Cx` call site in `fquarry-runtime`, and a passing `LabRuntime`
   determinism protocol, strengthened by ADJ-X1-3 (a normal command reaches `Cx`; exactly one durable event through
   retry; native timeout/reap; lost-ack-after-commit exact retry). (Mining's `=0.6.2` pin had zero `asupersync::`
   call sites in `fmine-*`.)
3. **Material state** (B2): the durable unit is a support-typed **material parcel** with append-only movements,
   conserved dry solids and water, and method-bound claims. A plant setting produces a **joint slate** of products,
   rejects and resource use conditional on feed, moisture, configuration and wear. Fidelity tiers T0 (regime-
   conditioned slate + campaign LP) → T1 (calibrated steady crushing/screening/classification, own Whiten solver
   with the explicit bypass term) → T2 (bins, outages, ponds, release) promote only on a supported constraint or
   value flip. Qualification (LA, soundness, Micro-Deval, ASR, approvals) is a separate evidence gate on physical lots;
   additive conservation never grants permission to ship.
4. **Markets** (B4): three interfaces — qualified reachability (who could serve a use), constrained fulfillment
   (how a metro balances under scenarios), evidence-gated own-site decisions (one operator, its own data). Nearest
   qualified delivered cost at fixed prices is the baseline. Integer min-cost flow for pure networks, small LP for
   coupled plant/terminal constraints, sparse PDLP only with independent primal verification and a certified bound.
5. **Twin** (B6): one public evidence spine, two views — a national observation/roll-up view at each source's own
   support and a qualified network view for one pilot metro (DFW). Identities are separate: MSHA mine ID, physical
   extraction site, plant, permit, owner/legal entity, project-use qualification, truck gate. Real-world action
   comparisons need a certified bound with a positive margin on all admitted worlds, or an explicit indeterminate with
   the flipping evidence. State-level fit never promotes a site claim.
6. **Gym** (B3): the scored unit is a committed **ConfirmationRequest** over a hashed **PolicyArtifact** against a
   pre-qualified baseline slate, paired on seed × season or shared-shock blocks, α_i = 0.05/[i(i+1)], receipts only.
   One event kernel serves discovery and sealed confirmation. Six clocks (Event, Hour, Day, Week, Quarter, Year),
   five season kinds (Dispatch, Campaign, Commercial, Reserve, Franchise). Hard obligations are evaluated before
   cash and continuation value. Sealed truth lives in `fquarry-sealer` under a separate OS user.
7. **Wedge** (B5 `ADR-WEDGE-01`): dual track. Track 1 `Analog-Limestone-01` — a 4-SKU limestone micro-quarry
   (premium DOT coarse, intermediate stone, manufactured sand, base/screenings) running Tally reconciliation →
   slate LP → delivered-cost catchment (3–5 analog rivals + 1 rail yard) inside the sealed gym, parameterised from
   public metrology and gated by `KA-AGG-01..15`. Track 2 `MVC-0` — week-1 content-addressed mirror of at-risk
   public datasets behind licence tiers T1–T4, a non-circular VA/PA/OK structural bench, and a day-1 externally
   witnessed forecast tape. Full FA-1 + FA-2 + tabular FA-5 at M2; FA-3 and spatial FA-5 at M3; FA-4 + FA bridge
   at M4.
8. **Agency** (B7): one envelope over four worlds `Sim`, `Replay`, `Shadow`, `Reality`. Only Sim executes modelled
   business effects. Shadow holds tenant evidence and private drafts; Reality holds public analysis and scoped
   forecast registration. No production actuation, no automated filing, cash, quote or securities act in any build.
   A mandate grants scope; admission is a predicate on the proposed change in shared state (stock, load-out
   capacity, holds, obligations) at one durable Sim company cell. A score never grants authority.
9. **Money** (B8): physical, contractual and jurisdictional events live in aggregates subledgers; FA subprocess
   receipts are the authority for posted money. Capital actions are ranked on dated incremental external cash and
   expose the evidence that would flip the choice. Product revenue, freight billing and carrier cost stay separate.
   Reserves follow a seven-transition bridge from rights through market-absorbable saleable stock.
10. **Competition wall** (B4, B5, B3): no non-public competitor data enters any store; pricing is scoped per firm;
    no multi-firm joint optimisation, shared adaptive market or live rival information channel; in FA-5 rivals
    are frozen synthetic policies. Legal constraints are constraints, never priced.
11. **Scope control** by milestone-locked crate and verb allowlists (`xtask check-allowlist`, GATE-SCOPE-01), not LOC
    budgets. Main workspace ≤ 12 crates through M1 (§S9).

## S8. Section-level outline (DRAFT; numbering fixed at integration)

- **Part 0 Document control** — §0.1 how to read (labels, anchors, tags) · §0.2 how this plan was produced
  (MOR_CASE + Verification Ledger, Brenner B1–B8 + X1–X8, idea wizard, MOR passes and audit; the Claude-capacity
  incident and the Codex/Gemini roster disclosed) · §0.3 decision register (ADR index) · §0.4 "Implemented" ·
  §0.5 change control and plan-size discipline.
- **Part I Thesis** — §1 what "solving aggregates management" means; the paradox (site quantities are private,
  public data constrains aggregates) and its resolution · §2 where the money is (value levers, P01) · §3 program
  bets with falsifiers · §4 readers and users, worked journeys (agent + human) · §5 goals, non-goals, anti-goals ·
  §6 flagships FA-1…FA-5 and the wedge · §7 what was learned from franken_mining and franken_forestry (rules).
- **Part II Epistemic core** — §8 Claim, evidence classes, knowledge states, measurand families (World / Contract /
  Counterfactual), absence classes, UU forms · §9 units and bases (short ton vs tonne, dry vs wet, FOB vs delivered,
  ASP bases, sieve series), money, time (`AggTime`, six clocks, as-of, bitemporal) · §10 spatial support and the
  compiled geography contract · §11 forecast registry, proper scores, monitors, the honesty loop · §12 guards,
  refusals, exit codes, no-claim flags · §13 ledger, CAS, provenance, determinism classes, replay.
- **Part III The aggregates enterprise end to end** — §14 deposit, geology, rights and reserves state (B2 source
  support, B8 bridge) · §15 drill, blast and extraction · §16 the plant: crushing, screening, washing, co-product
  slates, fidelity tiers · §17 stockpiles, custody and Tally reconciliation · §18 quality, specifications and source
  approvals (aggdb, ApprovalRevision) · §19 maintenance, wear, energy and mobile fleet · §20 load-out, scale house,
  dispatch and haul · §21 markets, demand, pricing and the commercial desk (with the competition wall) · §22
  logistics reach: rail, barge, terminals and yards (FA-2) · §23 obligations: permitting, MSHA, environment, water,
  reclamation, community · §24 field operations, connectors and the twin of record (Shadow) · §25 accounting, tax and
  the FA bridge · §26 valuation, capital allocation and M&A · §27 DecisionCards, PlanOfRecord and the company tier
  (FA-4).
- **Part IV The national and metro twin** — §28 the public evidence spine and identity (sites, plants, permits,
  owners, gates; bitemporal) · §29 national observation and roll-up view (MSHA, USGS, state files, SEC; non-circular
  validation) · §30 the metro twin FA-5 (DFW pilot: demand cells, qualified reach, multimodal lanes, balance and
  bounds) · §31 twin-to-gym world generation and twin-to-decision rules.
- **Part V The gym, agency and the agent surface** — §32 the gym (unit of work, event kernel, clocks and seasons,
  worlds and misspecification families, baselines, terminal marks, planted exploits, power, the real-world forecast
  lane) · §33 agency and assurance (four worlds, mandates, action classes, admission, delegation chain, scorecards,
  conflicts/MNPI, quarantine) · §34 the agent surface (verb registry, CLI, envelope, robot-docs, triage, MCP
  projection, TUI, GATE-AGENT-01).
- **Part VI Substrate, suite, FrankenSim and data** — §35 postures, closures, pins, one `Cx` · §36 crate atlas,
  layers, scope control · §37 FrankenSim and matdb expansion (aggdb packs, lifts, UA-FSIM-*) · §38 public-data lane
  (sources, mirrors, licence tiers T1–T4, confidentiality, validation corpora MVC-0/1/2) · §39 franken_accounting
  bridge and upstream asks (UA-FA-*).
- **Part VII Verification, gates, kills and risks** — §40 verification doctrine · §41 gate register with arithmetic
  · §42 kill criteria and fallbacks · §43 pre-mortem and risk register · §44 OPEN register.
- **Part VIII Milestones, work packages and beads** — §45 milestones M0–M4 with exit criteria · §46 work packages ·
  §47 bead table.
- **Appendices** — A Brenner register (H, verdicts, cross-exam dispositions, rulings) · B idea-wizard outcomes ·
  C MOR audited findings · D math compendium · E public-data catalog (US federal, state, Canada) · F licensing and
  confidentiality register · G glossary · H registry schemas (verbs, action classes, refusals, lifts, sources,
  dialects, measurands) · I refusal catalog · J calibration anchors (company disclosures, cost anchors, known answers).

## S9. Crate atlas (ruled: ADJ-P-1, ADJ-P-2, ADJ-X1-7). Modules first, crates when a boundary is earned.

Rule: main workspace ≤ 12 crates through M1 (excluding `xtask`); ingest ≤ 2 through M1; every module is written with
its future crate boundary (own CONTRACT section, no back-edges) so a split at its unlock milestone is mechanical.
Main targets **stable** Rust (GATE-SUB-STABLE-01); nightly-only crates live in `oracle` unless an ADR admits them.
A package is never evidence of a seal (GATE-SEAL-01 needs a positive replay and a denied-read witness).

| Workspace | Crate | From | Modules → later crate (unlock) | Owns |
|---|---|---|---|---|
| main | `xtask` | M0 | — | allowlists, lifts, stack-use check, registry generation, matdb-pack parity, gate records |
| main | `fquarry-wire` | M0 | `envelope`, `exchange`, `noclaim`, `fa_intent` | thin std+serde types shared by all closures (FMT-ENV-1, FMT-GEO-1, FMT-CORPUS-1, FMT-FAINTENT-1); `NoClaimFlags` |
| main | `fquarry-core` | M0 | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `data_contract`, `registry`, `contract` (Claim, measurand, absence, UU, guards, authority types; → `fquarry-claim` when a second consumer warrants), `authz` (→ `fquarry-authz` M2) | ids, `Qty` + ton/moisture/freight bases, `AggTime`, `Money(i128)`, refusal types, KernelCtl, licence tiers, Claim, Charter/Mandate types, DecisionCard schema |
| main | `fquarry-ledger` | M0 | `cas`, `journal`, `witness`, `replay`, `forecast_registry` | append-only journal, CAS, domain effect keys, occurrence ids, register-before-resolve |
| main | `fquarry-runtime` | M0 | `fa_bridge` (→ `fquarry-fa-bridge` M4), `supervise` | sole asupersync `=0.7.0` owner; regions, budgets, cancellation, subprocess supervision |
| main | `fquarry-sealer` | M0 | `seeds`, `truth`, `open`, `custody` | own package and binary under its own OS user; sealed seeds, misspecification parameters, scorer secrets |
| main | `fquarry-verify` | M0 | `known_answers`, `oracles`, `scores`, `monitors`, `gates`; bin `fquarry-verify` | std-only offline verification and gate records; independent trust scope |
| main | `fquarry-cli` | M0 | `verbs` (generated from `registries/verbs.toml`), `envelope`, `robot_docs` | binary `fquarry` |
| main | `fquarry-materials` | M1 | `aggdb`, `methods`, `specs`, `qualification`, `approvals`, `blend` | single owner of source qualification, approvals, method/edition, spec checks (`Pass/Fail/Indeterminate`) |
| main | `fquarry-plant` | M1 | `deposit`, `blast`, `slate`, `campaign`, `whiten` (T1, M2), `screen` (T1, M2), `wash` (→ `fquarry-wash` M3) | source support, extraction, joint slates, campaign LP, fidelity tiers |
| main | `fquarry-tally` | M1 | `custody`, `recon`, `survey`, `conflict` | parcels, movements, tickets/belts/surveys, WLS reconciliation on dry mass + water |
| main | `fquarry-market` | M1 | `reach`, `demand`, `allocation`, `routing`, `dispatch`, `commercial`, `logistics` (→ `fquarry-logistics` M2), `public` (→ `fquarry-twin` M2) | reachability, fulfilment, quotes/contracts, haul, scale/load-out queue, wall |
| main | `fquarry-gym` | M1 | `world`, `env`, `policy`, `baselines`, `arena`, `exploits` | event kernel, PolicyArtifacts, ConfirmationRequests, receipts (confirmation worlds generated inside the sealer) |
| ingest | `fquarry-mirror` (bin) | M0 | — | non-agent mirror account, CAS snapshots, endpoint sentinel, `live/archived-substitute/unavailable` status |
| ingest | `fquarry-ingest` | M0 | `sources`, `licence`, `confidentiality`, `quarantine`, `dialects`, `projection`, `spine`, `compile` | adapters, tiers, quarantine → compiled corpora and the tabular site spine |
| M2 unlock | `fquarry-logistics`, `fquarry-twin`, `fquarry-authz`, `fquarry-field`, `fquarry-decide`, `fquarry-mcp` (own closure), `fquarry-geo` (ingest; only with a qualified use) | | | |
| M3 unlock | `fquarry-wash`, `fquarry-tui` | | | |
| M4 unlock | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | | | |
| oracle | `fquarry-oracles` (dev-only) | M0 | | HiGHS, NetworkX, SciPy, fsci-* 0.5.1, PROJ/GDAL/PDAL reference runs |

## S10. Refusal code blocks (writers allocate inside their block; Appendix I consolidates)

| Block | Meaning | Owner part |
|---|---|---|
| 100–199 | domain law and semantics: units, ton/moisture/freight bases, measurand mixing, non-additive blends, sieve series, method editions | II, III |
| 200–249 | evidence, provenance, staleness, claim support (Part II); B1's 204 (TxDOT CoTE unit) and 210 (matdb `Estimated` answer) keep numbers | II, VI |
| 250–299 | data lane: licence tiers, confidentiality, quarantine, mirrors (B5's 251–269 keep numbers; B5's circular-validation code moves from 303 to **270**, ADJ-P-11) | VI |
| 300–399 | authority, mandate, worlds, shared-resource admission, walls, SoD, release (B7's 301–310 keep numbers) | V |
| 400–489 | claim limits: counterfactual not observable, contrast-only, twin support exceeded, legal constraint priced, unbudgeted unknowns | III, IV |
| 490–499 | Part II no-claim wording guards | II |
| 500–599 | integration: substrate, FA bridge (501–529), workers, oracles, MCP transport | VI |
| 600–699 | gym: invalid/ineligible request, insufficient power, unreleased outcome, sealed-truth access | V |
| 700–799 | market wall and commercial: non-public competitor input (B5's 701 keeps its number), joint pricing, below-floor quote, rival tracking | III |
| 800–899 | deposit, plant, product and quality: out of validity box, unsupported regime, unidentified split, unqualified use | III |

Exit codes (franken_mining E026; adopted by B7): 0 OK; 2 usage; 3 domain-law refusal; 4 degraded (partial result,
reasons listed); 5 foundation I/O; 6 conflict/stale; 7 safety/authorization; 8 verification failure; 9 outcome unknown
— never retry blindly. An `Indeterminate` claim is a successful result (0 or 4), not 9. Never 1.
franken_accounting's own exit table differs and is translated at the bridge (§39).

No-claim flags (B1, B7, ADJ-P-10; hard-wired `false`, a ZST with no setter): `execution_authorized`,
`regulatory_compliance_claim`, `reserve_disclosure_claim`, `geotechnical_signoff`, `source_qualification_claim`, and
provisionally `competition_law_clearance_claim` (confirmed or removed after P04).

## S11. Program invariants every part respects

- INV-P1: sealed truth, world seeds and scorer secrets live in `fquarry-sealer` under a separate OS user, never in
  files readable by the agent account; GATE-SEAL-01 attacks it.
- INV-P2: no number without units, support, basis, as-of time and evidence class.
- INV-P3: Sim/Replay/Shadow receipts never satisfy a Reality release guard; no actuator toward real control,
  dispatch, scale, quoting, banking, filing or securities systems exists in any build.
- INV-P4: forecasts are registered before their resolution data exist, under an independent time witness.
- INV-P5: kernels are pure functions of (inputs, KernelCtl); same inputs + build + determinism class → identical
  outputs.
- INV-P6: legal constraints are constraints, never priced; compliance, qualification, reserve disclosure,
  geotechnical sign-off and execution authority are never asserted (the five flags).
- INV-P7: one asupersync package id in the main closure; FrankenSim and franken_accounting never linked.
- INV-P8: no non-public competitor data enters any store; no joint pricing across firms; no shared adaptive market
  in the operator benchmark. The fictional multi-firm research lane (GATE-GYM-09) has no route to tenant, commercial
  or training sinks.
- INV-P9: mass is conserved on a dry-solids and water basis in exact integer custody quanta (`CustodyMass`, §17.4);
  a solver's float residual lives in a signed `NumericalConservationAccount` (§16.4) and earns no stock or cash; no
  manufactured mass; no plug to close a reconciliation (ADJ-E1-10).
- INV-P10: a public-twin claim never exceeds the support of its evidence (site, county, metro, state, nation);
  calibration and validation never share an input path.

## S12. Amendments log

- v0.2 (ADJ_lead_X1-X8 §9): crate atlas ADJ-P-1; stable main ADJ-P-2; closures on demand ADJ-P-3; authority vocabulary
  ADJ-P-4; money seam ADJ-P-5; forecast lanes ADJ-P-6 (monitor lanes; DOT lane as Contract monitor; no public lane
  supports an operating-skill claim); power conventions ADJ-P-7; wall ADJ-P-8 (one agent-controlled firm per run);
  rider ADJ-P-9 (fail-closed); sixth flag ADJ-P-10 (provisional); 303→270 ADJ-P-11; wedge fidelity ADJ-P-12 (M1 = T0).
- v0.3 (ADJ §10–§11; plan integration): §S1 sealer binary is its own package from M0 (it was listed as a bin target
  of `fquarry-gym`, which enters at M1; reported as SPINE-CONFLICT by P5 and P6A). H-B2-D resurrected as the M0–M1
  co-primary plant posture; promotion gate ≤ 1/100 per archetype (ADJ-X5-2); FA bridge milestones ADJ-X7-8; area
  `PROG` added for program-level kills and OPEN items, `VERIFY` for §40–§41 verification records.
- v0.4 (ADJ §13, external deep review E1): flagship programs FP-1…FP-8 beside archetypes FA-1…FA-5 (ADJ-E1-49);
  areas PROC and STUDY. NONGOAL-3 is limited to "outside an admitted transaction clean room" (ADJ-E1-24). ADJ-P-6's
  scope sentence is narrowed to general skill claims (ADJ-E1-31). ADJ-P-8's one-firm rule governs
  operator-benchmark runs, not the fictional multi-firm research lane (ADJ-E1-45). Verification uses clean
  immutable inputs from M0 (ADJ-E1-41). The runner is `rch`/`dsr`, with no GitHub Actions (ADJ-E1-48).
