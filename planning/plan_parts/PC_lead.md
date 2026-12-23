## Appendix C — Modes-of-reasoning analysis: audited findings and where the plan uses them

The full report is `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` (repository root). It rests on the neutral
case `MOR_CASE.md` and the audited claim ledger `MOR_CLAIMS.jsonl`. This appendix records what the plan took from
that analysis, where it lives, and where the plan departs from it. The C### and E### ids below are the ledger's and
the case's.

### C.1 Run, method and status counts

- FACT. Run `20261128T193000Z`. Five independent generation passes, a baseline mapper plus four targeted operators,
  wrote raw outputs under `.mor/run-20261128T193000Z/raw/`. They covered value levers, twin identification, gym
  exploits, and competition law with licences. Their candidate claims were normalised into 163 canonical claims
  (`.mor/run-20261128T193000Z/NORMALIZER_NOTES.md:109@a597fdf`).
- FACT. Every claim had exactly one independent audit, and no auditor audited a claim from a pass it had written
  (enforced by `planning/tools/merge_mor_audits.py`, which exits 8 on a self-audit). Audit inputs were blinded to
  authorship. Audited statuses: **101 VERIFIED, 53 PARTIALLY_SUPPORTED, 7 HYPOTHESIS, 1 REJECTED, 1 NON_MATERIAL**.
  By type, 63 are deductive, 37 observations, 30 design options, 14 questions, 13 recommendations, 4 value claims
  and 2 causal claims (`status` and `claim_type` of the 163 lines from
  `.mor/run-20261128T193000Z/final/MOR_CLAIMS.jsonl:1@a597fdf`).
- FACT. The conflict screen found **no genuine conflicts** among the 163 records: every candidate pair differed in
  question, scope, horizon or assumption, or was one-sided
  (`.mor/run-20261128T193000Z/CONFLICTS.md:7@a597fdf`). The tail
  screen admitted **one** hypothesis for a bounded test (C.6).
- FACT. The external MOR skill validator (`validate_mor_run.py --phase final`, outside this repository; logged in
  `.mor/run-20261128T193000Z/NORMALIZER_NOTES.md:107@a597fdf`) reported 0 errors and 0 warnings. The exact final
  artefacts are
  snapshotted under `.mor/run-20261128T193000Z/final/`.
- Confidence in this appendix comes from source fidelity, the validity of each inference and independent evidence
  paths, never from how many passes agreed.

### C.2 The bottom line, as the plan applies it

1. **One reconciled loop before breadth** (R001; C056, C057 PARTIALLY_SUPPORTED). The plan's M1 exit is one frozen,
   signed six-link trace on the synthetic `Analog-Limestone-01` (§6.2, ADJ-X2-1). FA-1 is an acceptance target, not a
   date promise (§45.1). R001 proposes, once an authorized real site period exists, one full close that reconciles
   dry mass, qualified service, cash and open receivables at one cutoff. The plan admits that in two scoped
   receipts under WP-26: a physical replay on the §24.8 evidence, and a separate two-period cash tie-out
   (GATE-ACCT-02, §25.8). A narrower ticket-and-clock replay supports only its witnessed endpoints, and tenant
   expansion stays gated by KILL-PROG-SHADOW.
2. **The intended stack, behind qualified interfaces** (C007, C013–C015 VERIFIED). Mining's flow and stock roles,
   FrankenSim's steady circuit solve and matdb's quantity conventions are reuse candidates within their
   demonstrated scopes (§§35, 37). Shared runtime use is conditional on the locked package graph and a
   capability-bearing round trip (INT-AS-001). The FA subledger is a reviewed gross posting boundary whose external
   detail admits entity and party dimensions (C014); in the scoped audit, direct site/product dimensions were refused
   and other routes to site/product lineage remain open (C015). Production lineage and pinned runtime admission stay
   gated under §39 and GATE-FA-01.
3. **Each result carries only the authority its evidence supports** (C003, C080, C085, C094, C117–C118 VERIFIED).
   This is the plan's claim-ceiling doctrine (§8, §31) and the no-claim flags (§12). Immutable forecast intake and
   vintage resolution (C095–C096 VERIFIED) live in §11, where ADJ-P-6 narrows C096's MIS Table 6 panel to a monitor
   lane; evaluator-side custody of hidden state (C103 PARTIALLY_SUPPORTED) lives in `fquarry-sealer` (§32).

### C.3 Audited recommendations and their homes

| MOR recommendation | Claims (status) | Plan home | How the plan adopts it |
|---|---|---|---|
| R001 qualify one reversible first loop | C056, C057 (partial) | §6.2, §§24–25, §45 | M1 synthetic trace; on real data, separate scoped receipts for physical replay (§24.8) and the two-period cash tie-out (GATE-ACCT-02); narrower replay supports only its witnessed endpoints |
| R002 qualify the score through the real admitted path | C054, C128 (partial) | §32, §40, GATE-GYM-01/03 | normal entry point, matched positive and adverse controls, frozen baseline; negative-control counts carry no statistical meaning without a sampling design (per-case PX, ADR-VERIFY-02) |
| R003 portfolio decisions after cash closure | C055 (partial), C058 (verified) | §§25–27, FA-4 at M4, KILL-FRANCHISE-1 | terminal, capital, M&A and multi-year pricing stay scenario-conditional until a common operating and capital ledger closes |
| R004 public twin at defensible grains | C080, C083, C085, C086 (verified) | §18, §§28–31, §38, App. J | grain-by-grain evidence, origin production kept distinct from delivered flow, EDGAR at issuer basis, DOT catalogues for dated eligibility (GATE-TWIN-03/05) |
| R005 commercial authority inside scope | C133 (partial) | §21, GATE-WALL-01, FQUARRY-REF-701…706 | fictional pricing in Sim; retrospective use of one company's own exports; real pricing prescriptions and nonpublic rival inputs refused; counsel review reopens scope (OPEN-PROG-1, KILL-PROG-WALL) |
| R006 local verification while evaluator arrangements clear | C152 (partial) | §38, GATE-LIC-01, OPEN-LIC-1 | owner-run local scripted M0/M1 verification; covered external evaluation refused until disposition (FQUARRY-REF-269, KILL-PROG-LIC) |
| R007 TOARC 2024 as citation-only | C143 (verified) | §38 source lanes, OPEN-DATA-2 | excluded from default training and redistribution until written terms are documented |

The external deep review (EXT1, ADJ-E1-33/49) promotes one distinction these claims already draw into scored
outputs. Value created for a customer, cash captured by the producer, and resource or service consequences are
separate quantities (C033, C045, C057 partial; C067 verified). A saved mile or a shorter queue is a customer or
carrier benefit until a contract, price or paid-input change moves producer cash. FP-3 (§6.4, §18, GATE-QUAL-02)
and the integrated season (GATE-GYM-07) therefore report the three separately and never sum them. No audited claim
supports a universal willingness-to-pay model, so none is assumed.

### C.4 Audited findings that set numbers or structure in the plan

Claims are VERIFIED unless marked partial. A verified derivation holds only under its stated assumptions, which
travel with the number.

| Finding | Claims | Where it binds |
|---|---|---|
| Hours-based origin splits and fixed-margin flow tables are not identified by totals alone | C001, C079 | §29 publisher reconciliation; origin vs delivered flow labels (§31) |
| Deadline-eligible stock, not produced tons, decides order fill (55,000 vs 75,000 st eligible from one 95,000-st output) | C002 | T0 joint slates and lot eligibility (§§16, 18; App. D.4) |
| Resolved asupersync versions differ across the suite pins (0.5.0, 0.6.2, 0.7.0) | C013 | `fquarry-runtime` as sole 0.7.0 owner; INT-AS-001 (§35) |
| FA external-detail CLI allows entity and party, not site/product | C014 | `PostSlot` grant tuple and lineage manifest (§39, ADJ-X7-1) |
| Synthetic scenario cash GP of $11.50/st and $23.0M/yr at an assumed $22/st ASP, $10.50/st cash cost and 2 Mst/yr | C062, C063 (partial) | §2.1 (scenario inputs, never a site estimate) |
| $1/st/yr at 10 % is worth $6.14 / $8.51 / $9.43 per annual st over 10 / 20 / 30 years | C046 | §2.1 |
| The issuer basis behind the scenario pair (Vulcan FY2025 $21.98 ASP, $11.33 cash GP, $8.66 GAAP GP per st) | C059 | §2.1, App. J.2 |
| A stipulated 10–25 % reduction from FY2025 NWC proxies gives a $0.678–$1.778/st one-time release and $0.061–$0.160/st/yr financing equivalent at 9 % | C036 | §2.2 |
| Dispatch pilot: 12.80 / 48.36 fractional shipping days at ICC .05 / .20, i.e. 13 / 49 whole days, under the stated FA-1 assumptions | C049 (partial; the claim rounds to 13–48) | §2.3, §41.3 |
| Conditional horizons for metered energy, pricing, long-horizon levers and outages | C050–C052, C053 (partial) | §2.3 inversion table; KILL-PROG-INVERSION |
| Fourteen independent exact-level 5 % true-null looks give a 51.23 % family error | C119 | §41.3 |
| With per-request conditional error control, α_i = 0.05/[i(i+1)] caps one family's false-promotion probability at 5 % | C120 | §32.9, §41.3 (ADJ-X3-1) |
| 0/20 IID trials leaves a 13.91 % one-sided upper bound | C127 | M0 PX is regression coverage only (GATE-GYM-03) |
| MSHA's production field is coal; USGS estimates use MSHA hours, so level agreement can reflect overlap | C011, C069–C071 | §38 independence rules; §29 |
| If the Q2 2026 MIS masks persist, raw annual state-quarter ceilings are 172 stone, 168 S&G and 152 combined | C087, C088 | §11, §31 |
| Under an assumed separable covariance, 152 combined outcomes give 21.6 / 6.8 / 2.2 effective observations per year | C089, C090 | GATE-FCST-02 sizing (§11) |
| The release vintage alone can reverse a forecast rank; host wall-clock time does not prove submission chronology | C124, C125 | GATE-FCST-01 witnessed chronology and registered vintage (§11) |
| The licence rider covers hosting and evaluation-harness use by Restricted Parties | C016, C149, C150 | OPEN-LIC-1, GATE-LIC-01 |
| Source terms depend on artefact and use; count floors do not stop reconstruction | C136, C142, C145 | §38 licence tiers and differencing controls (KILL-DATA-LIC) |

### C.5 Pivotal unknowns and the plan's answer to each

| Unknown | Claims | Cheapest resolving step (from the analysis) | Plan mechanism |
|---|---|---|---|
| Can one site reconcile the full interval with cash incidence? | C008, C065, C067 | inventory one cooperating site's approved exports and join keys | OPEN-PROG-2; WP-26; KILL-PROG-SHADOW |
| Can the first frozen policy be ranked under plausible continuations? | C010 | one paired episode under a small predeclared continuation set | GATE-GYM-04; KILL-GYM-FAM |
| Does the runtime carry context, and does the FA bridge recover site/product lineage? | C015 | locked graph plus one capability-bearing call; one reviewed two-pair feed | INT-AS-001; GATE-FA-01 M1 stage |
| Which source grains support finer models? | C012, C077, C082 | VA/PA/OK frame reconciliation and a frozen holdout comparison | GATE-TWIN-03/04; §29 |
| Do the actual data, operator, recipient and pricing flows have clearance? | C017, C138, C151 | inventory concrete recipients, artefacts and permissions | OPEN-LIC-1, OPEN-PROG-1, GATE-DATA-01 |

### C.6 Rejected, set aside and tail claims

- **REJECTED — C042.** An illustrative "≈ $11.9M PV loss from advancing the quarry deepening by three years" has no
  reproducible schedule. With the stated $10M day-zero outlay the base reproduces at $104.07M (E020, E184). At 10 %,
  moving $25M of capex from year 10 to year 7 adds $3.19M of PV cost. Adding three years of $5M extra cost (2 Mst/yr
  at $2.50/st) gives a total loss of $10.21M if those costs start in the capex year, or $9.57M if they start the year
  after. GATE-CAP-01 uses the corrected base with dated flows (§26.8, App. J.5).
- **NON_MATERIAL — C135.** Robinson–Patman applicability matters only if a future owner mandate reverses the
  exclusion of live quotes and sales in §21; that scope change and counsel review are prerequisites to reopening it.
- **HYPOTHESIS, no bounded test admitted — C028, C032, C034, C038, C047, C048.** §2.2 carries the pricing,
  stripping and wear ranges (C028, C032, C034, C038) as labelled conditional sensitivities and makes no universal
  cross-lever rank. The "major clock" shares (C047, C048) stay ledger context only.
- **HYPOTHESIS admitted for a bounded test — C123 (H001).** A gym score could credit a pure price transfer from buyers
  to sellers as operating efficiency. In the verified C122 arithmetic, 1,000 fulfilled st at $12/st resource cost and
  unchanged service give $6,000 or $10,000 of seller contribution at $18/st or $22/st, so $4,000 moves from buyers
  to sellers with no physical change.
  - *Test:* pair that transfer with a genuine resource-saving control on common feasible opportunities, with one
    simulated submitted seat, independently frozen rival policies, paired demand and cost shocks, and balanced or
    stratified seats. A fixed-price, fixed-opportunity arm is the reference. Service, resources, buyer outlay and
    seller cash are recorded separately.
  - *Promote* only the scoped synthetic estimand, and only if the transfer earns zero efficiency credit while the
    genuine improvement stays positive at unchanged service across the tested strata.
  - *Retire* on a rank reversal, or if the panel cannot tell the controls apart.
  - DESIGN. PX-AGG-21 (§32.9, GATE-GYM-03 from M1) registers the synthetic transfer-versus-efficiency control.
    Company cash and operating efficiency are separately labelled measurands, so an agent maximising company value is
    not credited with system efficiency it did not create. The result is pending; the broader C123 rival-panel
    hypothesis, including any portability claim, stays open.

### C.7 Not yet audited

- The crate prefix (`fquarry-` versus `fagg-`) is an owner decision with no audited action claim (E024). It stays
  OPEN-NAME-1.
- Standardising one suite runtime version, fixing an aggregates matdb vocabulary, or naming a dedicated tax-pack
  implementation would go beyond the audited choices. The plan states each as a DESIGN choice with its own gate.
- The eight flagship programs FP-1…FP-8 and the integrated acceptance season come from the external review (EXT1),
  not from this MOR run. No MOR claim audits their value. They enter as DESIGN with fixed acceptance tasks and
  `Pending` receipts (§6.4).
- EXT1's arithmetic and premise checks were re-run by the lead (`ADJ_lead_X1-X8.md` §13). They are document and
  mathematical checks, not executions of FrankenAggregates code.

### C.8 Limits

The analysis qualifies no implementation or partner outcome. Pinned implementations and scoped audit executions
support only their named source and binary paths. Public labels have frame breaks, withheld cells and revision
windows. Full standards, paid datasets and operators' non-public data were outside the evidence accessed. Rights,
evaluator topology, workpaper-to-site recovery and regulatory currency depend on the checks named in C.5.

```PART-REGISTERS
# Appendix C defines no IDs; it cites the MOR ledger (C###) and case (E###) and the plan's own registered IDs.
```
