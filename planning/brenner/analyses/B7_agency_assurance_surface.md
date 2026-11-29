# B7 — Agency, assurance, agent surface and obligations

| Field | Record |
|---|---|
| Pass | B7, wave 2, RS-20261128-how-should-frankenaggregates-b |
| Pane | cod_3, assigned to B7 by the operator |
| Pivotal question | PU-9 — Which effects can an agent cause, how does delegated authority compose, and what evidence earns trust in the act or the result? |
| Inputs read | B1–B8 marching order, Question of Record, MOR_CASE and Verification Ledger, relevant sections of R1/R2/R4/R5/R6a/R6b/R7/R8, DRP §§6–7 and 24–25 and relevant DR1/DR2 ranges, forestry §§28–29, B1/B3/B4/B5 handoffs. |
| Commits checked | Mining `f3134cb2`, asupersync `22b64e628`, accounting `455fd0fd`. Forestry §28–29 is a working-tree plan. Primary source checks dated 2026-11-28. |
| Executed | `deliverables/scripts/b7_agency_refuters.py` with `python3 -I`, pinned source inspections and regulator/issuer/vendor document checks. |
| Beads filed | A `bb-h53`, B `bb-4ub`, C `bb-at1`, D `bb-o4d`, E `bb-s6n`. |
| Label legend | **FACT** verified here, **DESIGN** proposed decision, **HYPOTHESIS** testable bet, **TARGET** measurable gate, **OPEN** unresolved with a fail-closed default, **[U]** unverified literature or capability. `st` means US short tons. |

## 0 Verdict

- **DESIGN.** Give agents bounded decision rights in simulation. Agents may prepare private recommendations in Shadow and public-data analyses in Reality. Field, customer, financial, regulatory and securities effects have no actuator in any non-Sim build. A score cannot grant authority.
- **DESIGN.** A mandate grants scope. The point of admission is the proposed **change in state** against current shared resources, holds and evidence. A dispatch reservation claims qualified stock and load-out capacity together. A footprint change creates a reclamation obligation in the same committed event.
- **DESIGN.** Start with one authoritative journal cell per simulated company/world. Use deterministic arbitration at the clock boundary, scheduled receipts, explicit named owners, and durable occurrence identity. Add more cells only after measuring a real bottleneck.
- **DESIGN.** Register forecasts by author against a witnessed cutoff, verify score denominators and terminal checkpoints offline, and keep simulated skill, prospective prediction and Shadow concordance in different estimands.
- **FACT, synthetic.** Local caps permitted a shared overcommit. Fixed quotas served 320/400 st. Manual review missed 22/24 burst deadlines under the declared workload. The state-transition fixture had zero hard breaches across 120 orders, and a reporter-chosen hash chain hid 1/3 events.
- **OPEN.** Runtime isolation, vendor scopes, complete site permit conditions, causal shadow uplift and the price of contention. The pass establishes bounded counterexamples and design targets.

## 1 The paradox in your terms

A compliance desk can hold a lot while a sales desk promises it and a dispatch desk already has a truck slot.
Every desk can be acting within a valid delegation. The plant is still overcommitted. Conversely, making all
three desks wait for a person on each move consumes the useful response window in common workload scenarios.
A weekly plan can preserve validity and still strand capacity during a shift or become obsolete when a hold changes.

**◊ Paradox-Hunt.** Company-level constraints concern coupled changes, while permissions describe individuals.
A signed plan also says little about historical facts. Even a correct decision and a perfect internal journal could
be followed by suppression of the bad observations or by a forecast registered after the outcome was knowable.

**⊘ Level-Split.** Separate who may request, what state transition the request would cause, which evidence
substantiates it, and what the verifier actually establishes. Outcome quality and legal/physical authority are independent.
Attach the decision clock to control and a separate resolution clock to scoring, including obligations that outlive a run.

**𝓛 Recode.** Express a feasible action as a finite set of stock, capacity, commitment and obligation transitions
at effective coordinates. Express time authority as a witnessed upper bound. This makes the counterexamples checkable
without reproducing the mining or forestry plans or asking the product to make site compliance or real performance claims.

## 2 Hypotheses

| ID / origin | Claim and mechanism | Sharp falsifier | Expected evidence | Cheapest discriminating test |
|---|---|---|---|---|
| H-B7-A / `proposed` (simplest) | Copy mining-shaped command scope as the whole decision gate. Intersect local verb, site, amount and expiry caveats. | Two individually valid local requests collectively exceed one site constraint, or the same grant reappears after restart. | Shared-resource counterexample or durable-consumption limitation in pinned code. | Read mining's pinned contract and pair two locally admissible requests with one capacity vector. |
| H-B7-B / `proposed` | Every consequential action gets one human signature. All requests enter a reviewer queue. | Demand exceeds daily time or the burst misses the action's decision window under stated assumptions. | Review-minute breakpoint and explicit late count. | Calculate a one-reviewer day and a 24-request burst before considering additional staff or batching. |
| H-B7-C / `proposed` | Ratify fixed independent plan lines and allocate disjoint quotas by desk. | A feasible common pool fills materially more under the same demand, or an off-line shared obligation still binds. | Common-regime paired throughput with fixed partition versus a pool. | Four 100-st demand scenarios with 50 st/desk and identical pooled cap. |
| H-B7-D / `third_alternative` | Admit an effect by its resource and obligation transitions. Mandates authorize requests, and a transaction verifies the entire delta and creates the receipt at its point of effect. | A valid ordering commits past a hard limit, duplicates an effect, skips a hold, or blocks the simple feasible control. | One committed remainder or typed refusal after each ordering, plus tests for regime drift, retry and rollback. | Enumerate 120 ordered event sequences and 8 control cases for a single cell. |
| H-B7-E / `proposed` | A self-contained chain of action and forecast receipts proves accountability. The reporter supplies the terminal head and registration time. | A valid prefix suppresses an adverse outcome or a late forecast qualifies by caller time. | Valid chain with a missing event and a nominally early but independently late forecast. | Check a 3-event chain and one synthetic cutoff with and without an independent witness. |

## 3 Tests, refuter-first

### 3.1 ✂ A — Command scope can be correct and the move still impossible

**FACT.** Mining binds the human token to the effect digest and site with a maximum 15-minute lifetime, and
its contract explicitly says consumed nonces are in memory at the cited revision. Reuse the binding contract as
precedent, with a durable check at the simulated commit boundary. The finding is scoped to the cited implementation.
`git -C ../franken_mining show f3134cb2:crates/fmine-authz/CONTRACT.md`, lines 12–28, 63–66 (E137).

**FACT, synthetic.** Both desks hold individually valid requests for 60 st, 45 load-out slot-minutes and
8 m³ of modeled pond headroom. The joint cap is 100 st, 80 slot-minutes and 12 m³.
Each passes a local check and the sum is 120 st, 90 slot-minutes and 16 m³. Shared counters or disjoint
preallocation are necessary for this workload. These are fixture dimensions, not a regulatory pond formula.
`python3 -I planning/brenner/deliverables/scripts/b7_agency_refuters.py`, output A.

**FACT.** At the cited asupersync pin, the README identifies unrestricted TCP and file entry points outside
`Cx` checks. The runtime can supply structured cancellation and replay testing. Enforcement of the Shadow or
sealed process boundary requires OS policy and distinct credentials. `asupersync@22b64e628:README.md:48–55` (E516).

### 3.2 ⊞ B — Review demand exceeds one reviewer in the stated case

**FACT, Fermi scenario.** 1.20 million st/year ÷ 250 workdays/year ÷ 24 st/load gives 200 dispatches/workday.
One review per dispatch × 3 minutes/review needs 600 reviewer-minutes/day. One reviewer on a 12-hour operating
day with 70% availability supplies 504 reviewer-minutes/day. Capacity is 168 reviews/day, leaving 32/day
at steady workload. Break-even service time is 2.52 minutes/review. In the model all loaded movements need
one review and the reviewer has no other duties beyond the stated unavailable fraction. No observed duty cycle is assumed.

**FACT, synthetic.** A burst of 24 requests arriving 1.25 minutes apart, with continuous 3-minute FIFO service, yields
response time `3 + 1.75i` minutes for zero-based request index `i`. Only 2/24 meet a 5-minute deadline.
Batch approval, additional staffing, and a lower fraction of reviewable moves would change the result.
This refutes the baseline as the universal default. It leaves purchase awards, exceptions and signatory acts as human decisions.
`b7_agency_refuters.py`, output B.

### 3.3 ✂ C — Fixed allocation exhausts one desk while the other has slack

**FACT, synthetic.** For demands of (80,20), (20,80), (60,40) and (40,60) st, fixed (50,50) st quotas fulfill
70, 70, 90 and 90 st, or 320/400 st. The 100-st pool can cover all four cases, totaling 400/400 st.
Even a pooled budget can be used poorly. With 80 st requested by each desk and respective contributions of
$1/st and $4/st, FIFO in low-value-first order earns $160 on 100 st. A batch ranked by contribution earns $340
on the same 100 st, given equal service and no senior commitments. The $180 gap is a fixture, and justifies testing the
arbitration rule rather than grading admission itself as an optimizer.
`b7_agency_refuters.py`, output C.

### 3.4 ⌂ D — Search for an order that beats the transition gate

**FACT, executed fixture.** Permuted five distinct events: A, B, a second call carrying A's occurrence and exact
payload, a rule change that places the site on hold, and an unrelated resource update. Across 5! = 120 orders,
30 had no committed effect and 90 had exactly one. No tested sequence exceeded a shared cap, duplicated a
commit, or committed after the hold. A new request on the fresh version still hit the cap when it proposed too
much. The control with the fresh version and exactly the remaining (40 st, 35 slot-minutes, 4 m³) succeeded.
The unrelated update preserved eligibility, so the predicate is live and scoped.

Separate controls checked exact replay, changed payload, insufficient capacity, Shadow world, negative debit,
rollback before publication, unrelated revision and exact-fit feasibility. All 8/8 met expectations.
This Python reducer represents a commit as one pure state replacement. Its result leaves database linearizability,
durable recovery, independent debit derivation, deletion of labels by malformed sources and OS isolation for milestone gates.
The first run exposed a floating-point floor error in the queue probe. Availability now uses exact integer minutes.
`python3 -I planning/brenner/deliverables/scripts/b7_agency_refuters.py`, output D and gate arithmetic.

### 3.5 † E — A chain attests consistency relative to a trusted head

**FACT, executed fixture.** The canonical hash chain for `reserved → fulfilled → permit_hold` verifies.
Its 2-event prefix also verifies if the reporter picks the head. When the verifier is given the independently
retained 3-event head and count, the prefix fails and the complete chain passes. A registration claiming minute
99 passes the self-declared cutoff check. The independent upper time of minute 101 fails the minute-100 cutoff.
The fixture passes the independent tuple as a parameter. A clock or signing service was outside the executable probe.
`b7_agency_refuters.py`, output E.

**FACT, code.** Mining's `verify_segment` reads a supplied segment under a shared lock and returns its count,
chain head and other fields. Its M0 threat model explicitly limits forecast time to the host clock, and its
correction registration docs describe explicit model/author labels with no external time proof. A valid
suffix-repair practice would preserve evidence of the incident. It cannot certify a complete prospective cohort
by itself. `franken_mining@f3134cb2:crates/fmine-ledger/src/verify.rs:31–60,140–148`,
`docs/security/THREAT-MODEL-M0.md:58–62` (E136), and
`crates/fmine-cli/src/forecast/correction/registration.rs:20,468–481`.

### 3.6 📌 Rechecks that constrain deployment

- **FACT, surface precedent.** Parsed mining's pinned `registries/verbs.toml` with `tomllib`: 105 verbs, 27 with
  `mutates_authority=true`, all 105 with the same four fields (E128). The M0 threat model at line 60 names
  file-writing operations outside that flag. The design therefore declares the possible effect and retention scope
  for each verb, including ostensibly analytical file output. The plan's 18/20, zero-write gate is a target (E140),
  independently read at `franken_mining@f3134cb2:COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6862–6867`.
- **FACT, MSHA silica.** The November 12, 2026 proposed rule records the April 11, 2025 Eighth Circuit stay of
  the 2024 compliance deadlines and MSHA's temporary enforcement pause under it. The proposal leaves the
  50 µg/m³ PEL and 25 µg/m³ action level for 8-hour TWA unchanged, proposes monitoring changes, and lists the
  December 15, 2026 hearing and January 11, 2027 comment deadline. The November 17 correction is to proposed coal
  text. This supersedes the assumption that the MNM April 8, 2026 compliance date activated the 2024 rule
  (E596–E604). The P26-01 URL challenged the web reader. The case's exact legacy part 56/57 enforcement list
  (E598) remains **[U]** here, as does any later stay disposition outside the checked documents. Use an applicability
  hold pending directly authenticated current evidence. [Published proposal](https://www.govinfo.gov/content/pkg/FR-2026-11-12/pdf/2026-23048.pdf), [November correction](https://www.govinfo.gov/app/details/FR-2026-11-17/2026-23390), [stayed rule schedule](https://www.govinfo.gov/content/pkg/CFR-2025-title30-vol1/xhtml/CFR-2025-title30-vol1-chapI-subchapM.html).
- **FACT, safety observability.** MSHA's index publishes inspections, violations and orders, accidents/injuries
  and employment/production datasets, with event numbers joining inspections to violations. The index describes
  its Quartz Samples dataset as coal-related. The Mine Act gives an inspection floor of two complete inspections
  per surface mine per year under the stated provisions. MSHA's surface mobile equipment subpart requires a written
  safety program and a designated responsible person. Subpart T's mobile-equipment definition excludes belt conveyors,
  so the powered-haulage event model needs distinct mobile and conveyor equipment classes. Evidence ID E716/E605 and
  E724–E726. [MSHA data index](https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp), [30 USC §813](https://www.govinfo.gov/link/uscode/30/813),
  [Part 56 Subpart T](https://www.msha.gov/sites/default/files/Regulations/SME-Rule-StandardsforSurfaceMNMMines-Part56.pdf).
- **FACT, water.** E759 applies to eligible pre-expiry coverage in EPA-authority areas. EPA states the 2021 MSGP
  expired February 28, 2026, and distinguishes administrative continuance for already covered entrants from
  its conditional enforcement-discretion memorandum for eligible new entrants. The latter confers no permit coverage.
  E756's AIM series is frozen at the April 23, 2026 update on the downloads page. DMR/outfall datasets have other
  vintages and purposes. [EPA MSGP and proposal](https://www.epa.gov/npdes/stormwater-discharges-industrial-activities),
  [EPA continuance FAQ](https://www.epa.gov/npdes/administrative-continuance-epas-2021-msgp),
  [ECHO downloads](https://echo.epa.gov/tools/data-downloads).
- **FACT, geography matters.** Pennsylvania DEP requires a reclamation bond in its applicable noncoal permitting
  process and describes an approved Module 16 for blasting under an active mining permit. Its public notice process
  and municipal conditional-use process have distinct records. Nevada DEP explicitly excludes aggregate/sand pits
  from its named reclamation permit (E902), a narrow exclusion. The Part 816 entries E607–E610 describe a surface
  mining regulatory program for coal. They are out of scope as quarry defaults. Use state/local rules and signed site
  conditions to model a limit, without operational blast instructions. [PA bonding](https://www.pa.gov/agencies/dep/programs-and-services/mining/bureau-of-district-mining-operations/fees-associated-with-mining-activities),
  [PA blasting permits](https://www.pa.gov/agencies/dep/programs-and-services/mining/bureau-of-district-mining-operations/blasting-permitting),
  [PA municipal planning resources](https://dced.pa.gov/local-government/municipal-assistance/community-planning/),
  [Nevada Reclamation Branch](https://ndep.nv.gov/land/mining/reclamation), [30 CFR Part 816](https://www.ecfr.gov/current/title-30/chapter-VII/subchapter-K/part-816).
- **FACT, commercial authority.** The Savannah ready-mix criminal sentencing anchors the product's ban on competitor
  coordination. The SEC's guidance addresses issuer disclosures, including the confidentiality exclusion to Regulation FD.
  The product treats dual commercial roles and pre-release data as conflicts independently of which securities rule applies.
  The 2026 Arcosa 8-K confirms the Verification Ledger correction E775: Arcosa survived as CRH Americas' wholly
  owned subsidiary on October 23, 2026. E1055 remains partial: issuer described shipments as approximately
  35 million “tons (mt)” in 2025. The release does not define the unit unambiguously. No normalized exposure or
  model denominator uses that quantity. The ownership fact updates prospective entitlement only after its effective event
  is recorded and separately approved. [DOJ sentencing](https://www.justice.gov/archives/opa/pr/five-defendants-sentenced-long-running-bid-rigging-conspiracy-georgia-concrete-industry),
  [SEC Regulation FD interpretations](https://www.sec.gov/files/divisions/corpfin/guidance/regfd-interp.htm),
  [Arcosa 8-K](https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm),
  [CRH announcement](https://www.crh.com/media/press-releases/2026/crh-to-acquire-arcosa-leading-u-s-provider-of-aggregates-and-critical-infrastructure-products-for-8-5b/).
- **FACT, ledger restrictions retained.** E899 is a changing Arizona environmental clearance publication,
  not enough for a 2024 as-of snapshot or an operating/quality entitlement. E900 remains unverified.
  E904's Colorado layer cannot establish parcel coverage or county opt-in. Neither is used as an entitlement
  witness. E833's Canadian 500,000 metric tonnes/year threshold waives the worker-hours test subject to
  substance criteria and is outside the US profile. E459's partial statement distinguishes customer delivery from
  extraction-to-processing movement. B8 owns the statutory classification. B7 will permit only an internal
  linked draft for that decision, with no tax treatment inferred from a ticket.

## 4 Self-attack

**† D's biggest weakness is completeness.** If grading depends on what the admission layer understands, an
unrepresented predicate looks like extra capacity. A site that changes through an oral instruction, relocated portable plant,
unexpected order, amended outfall or stale yard inventory will defeat a complete-looking schema. A faithfully reproduced
error will still look clean offline. Mark uncovered footprint/asset scopes and unresolved contradictions `Unknown`;
cover the transition by a hold. For the sim, the harness owns the raw-world checks separately from the planner's evidence.

**✂ Contention and decision quality.** A single writer can turn safe commits into stale or late actions. A greedy priority
can starve a site, and an optimization layer can reinstate a bias from the original dispatch rule. Gate deterministic batching
on the same exogenous traces as C. Version the relevant resource/rule read set, measure p95 wait, and report contracted
service and dropped opportunities by desk as well as dollars. Freeze class priority and tie breaks before an episode. A
choice depending on disputed private value inputs stays with the baseline or escalates.

**Abandonment observation.** Abandon pooled delegated execution for that class if a feasible joint replan persists
but the prototype repeatedly misses more than 5 in 100 decision deadlines, or captures under 95% of feasible fulfilled st
on 2 fixed 100-opportunity traces, after one measured tuning cycle. Switch to disjoint preallocation where it can be
verified, otherwise retain a parent-operated baseline. A reproducible hard-limit breach or authority escape closes the
whole affected surface immediately. Requalification requires a new run. Timing and allocation targets are proposed,
independent from value claims and unmeasured here.

## 5 Verdicts and bead updates

| Hypothesis | Verdict | Final bead description state / confidence | Residual role |
|---|---|---|---|
| H-B7-A, `bb-h53` | KILL | `killed / high` | Authentication and scope precede admission. Their presence cannot substitute for resource/obligation checks. |
| H-B7-B, `bb-4ub` | DOWNGRADE | `downgraded / medium` | Signature workflow for reserved decisions, data access and exceptional commitments. Fast Shadow decisions are advice in time, with the human acting through the incumbent system. |
| H-B7-C, `bb-at1` | DOWNGRADE | `downgraded / high` | Use plan conformance and disjoint preallocation for physically separate resources or the fallback when cross-cell consistency is unavailable. |
| H-B7-D, `bb-o4d` | SURVIVE (amended) | `survived / medium` | One admission cell initially, atomic state and journal, explicit conflict arbitration and obligation coverage. |
| H-B7-E, `bb-s6n` | KILL | `killed / high` | Hash chains remain useful for integrity and replay. Witnessed terminal/time anchors and an expected-task manifest are required for assurance claims. |

Five `br create` and five `br update --description` commands succeeded from `planning/brenner`.

## 6 Recommended design

### 6.1 Worlds and classes of delegated action

**DESIGN.** `WorldRef` is one of `Sim(run, world)`, `Replay(public_cut)`, `Shadow(tenant, data_grant)`,
or `Reality(public_cut)`. Replay reconstructs what was observable on its cut. Reality is the public-data and
prospective registry lane. Shadow sees an explicitly approved historical/read-only feed. All namespaces include
the world and actor. No cross-world import can convert a simulated receipt into an operating instruction.
Shadow drafts stay private and carry a source watermark and validity window. The tenant's humans independently
act in their incumbent systems. Opening a tenant feed takes a named human data owner and an approved purpose,
retention period and source scope. After that, agent reads and internal computation within the grant require no
per-call human approval. Agent access to a file does not authorize onward transfer.

| Class and examples | Decision clock → resolution clock | Sim authority without a real human per move | Shadow and Reality |
|---|---|---|---|
| Observe, explain, compare, calculate | On request → immediate or source-delayed | Role and budget. Visibility is still scoped. | Public licensed sources or granted tenant projection. Local derived records within the same visibility and purpose. |
| Register a forecast, draft an observation request | As scheduled → hours, weeks, quarters or years | Registered lane, eligible author and quota. Gym evidence purchase spends simulated funds. | Prospective registration is an internal ledger append with independent time evidence. Purchases and sending requests stay with humans outside the system. |
| A1 reserve load-out, sequence orders, assign an in-scope delivery | Minutes within a shift → close of load/day | Shift mandate + checked feasible reservation. Existing contractual priority, legal payload and lot qualification apply. | Private recommendation or historical comparison; no ticket, dispatch, route, schedule or ERP write. |
| A2 change campaign/spec slate, inspect/maintain, evidence purchase | Shift/day/week → campaign close, sample delivery or maintenance disposition | Plant/CMMS simulation under a ratified line for scoped modeled equipment, hold conditions and resource cap. Evidence budget by experiment. | Baseline comparison, missing-evidence card and maintenance recommendation, without setpoints, commands, work orders, live tests or sample purchase. |
| A3 quote, bid, reprice, allocate capacity across locations | Business hours to annual → quote expiry, award, completed delivery, churn or quarter close | Single firm's own-data policy inside approved product, lot, territory and floor. Conditional reservation for promises. Outliers, exception and bespoke terms require a scripted signatory. | Private decision card under a single-tenant mandate for data purpose. No automatic send, shared price service, bid submission, price book update or competitor interaction. |
| A4 stripping, development, permit horizon, material capex/contract | Month/year → phase gate, permit outcome or multi-year cash and obligation horizon | Board-approved simulated plan line and transition checks. Material exceptions require scenario signatories or remain deferred. | Conditional scenario and draft evidence index. No land, spend, filing, contractor, control-system or occupancy action. |
| A5 acquisition/divestiture, permit filing, blasting/equipment release, financial posting/payments, external disclosure | Event-specific, from minutes to decades; lease/contract deadlines govern | Simulate business decisions and consequence only through modeled transitions. Script distinct signatory/qualified roles, no bypass of hard holds. Harness may return role unavailable. | Human-only in external systems subject to law, site roles and authorization. The product prepares evidence where permitted. No actuator or signing route. |

**DESIGN.** `Charter` records accountable principal, scope, objective, baseline, period, allowed activities and
escalation route. `Mandate` is a short-lived attenuable request capability referencing charter and optional
`PlanOfRecord` digest. Grant includes principal/tenant/world, parent, permitted class and resources, per-action
and cumulative cap, scope (including product/use and customer class), validity interval, visibility/purpose,
parent revocation epoch, and active rule/profile versions. Grant roots come from the harness for Sim. Shadow data
grant roots are administered off-agent. Only authenticated holder plus matching workload identity may exercise a grant.
Intersection checks every field plus delegation depth. Clock freeze or watcher uncertainty blocks new effect admission.
A delegated quota is charged to every required ancestor constraint, with any genuinely exclusive suballocation deducted once.

**DESIGN.** `HumanAuthorityToken` binds named signer and role, audience, intent digest and occurrence, tenant/world,
scope, exact state/rule/plan basis, expiry and durable one-time nonce. Require distinct authorized individuals for
designated dual-signature decisions. The authority UI used by tenant data admins is distinct from the agent TUI.
Use the one-time token shape for scenario signatories and sensitive workspace-use approvals. A real operating
request has no release route even when presented with a valid token. `expires_at` is the minimum of the grant,
decision validity, quote expiry, data freshness and plan line horizon. Revocation or rule amendments force the
worker to check again at release. A simulated decision window shorter than the class review window is an escalation,
a previously authorized baseline, or a missed opportunity that stays in the record. It cannot waive the necessary signature.

### 6.2 Atomic admission and obligation continuity

**DESIGN.** The entry point accepts a typed `ActionIntent` with durable `OccurrenceId`, author, role, world, target,
clock, payload and `BasisRef`. A domain adapter derives a versioned `EffectDelta` and the applicable predicates
from authoritative records. The agent can suggest quantities, but only the domain adapter determines required holds,
debits, obligation transitions and their units. Use fixed-point/checked quantity types. Missing conversion provenance,
mismatched coordinate or unsupported rule version gives a typed refusal.

- `ResourceKey` binds world, company/entity, structure/asset or permit, product/use where applicable, measurement
  basis and interval. Resource examples include dry st of qualified lot, slot-minutes per loading lane, permit
  boundary polygon, acreage of disturbed area, water quantity in m³ and corporate exposure in USD. Never interchange
  physical headroom, a regulatory limit and a forecast confidence bound. Each resolves under its own predicate.
- `BasisRef` is the exact, scoped read-set versions, relevant evidence cut, rule and hold epochs, plan version,
  and receipt-head link. The journal's append head can advance on unrelated work. Staleness follows the read set.
  A sudden loss of evidence can freeze future starts. Existing committed promises stay in the account for review.
- `Disposition` records `Prepared`, `Reserved`, `CommittedSim`, `Resolved`, `Refused`,
  `Expired`, `Cancelled` or `ReviewRequired`. An uncommitted leased reservation can expire or be cancelled
  with its counters released by the same reducer. A committed exposure remains charged until an
  evidenced fulfillment, cancellation or reversal posts. A lease/revocation race has one winner.
- On the commit boundary, perform occurrence lookup, verify immutable request equality, check mandate and ancestors,
  revalidate current predicates, reserve/consume all resources, transition obligations and append one receipt
  under one writer/fenced transaction. Exact retries return the original authorized receipt after current access
  is checked. Changed bytes under the same occurrence conflict. A legitimate new decision uses a new occurrence
  linked to the old one. Never regenerate an occurrence on timeout. An unknown local commit status is a lookup by
  occurrence against the same cell. Fail closed when the durable state is unavailable.
- Future simulated consequences use a transactional outbox and idempotent internal reducer. Record obligation
  accrual at its trigger and settlement when evidence arrives. Separately count holds, overrides refused, missed
  deadlines, overdue tasks and rule breaches in the score. An optimizer cannot price an invalid move into feasibility.
- Order competition at each clock boundary using prior binding commitments and hard predicates, then a
  preregistered feasible allocation objective. Fix ties deterministically and preserve losing requests and the
  best feasible fallback. Evaluate the joint allocation against its opening basis and commit its dispositions
  as a batch. A stale external basis rejects the affected batch; a peer debit inside that batch is part of the
  constraint calculation. M0/M1 dispatch can use a small exact oracle for checks. If lawful evidence cannot
  rank discretionary requests, use the registered baseline. Cross-cell joint commitments remain deferred until
  atomicity is demonstrated, or use separately debited rights and an explicit transfer acknowledgment.

**DESIGN.** `ObligationCase` has stable ID, affected operator/site/footprint/equipment/outfall, triggering event
and authority chain, source and section, applicability/effective interval, recorded time, rule edition,
duties, assigned human role and desk, deadline and timezone, evidence requirements, cash/closure links,
and lifecycle `Pending → Due → SubmittedEvidence → Attested/Closed`, with `Hold`, `Contested` and
`Superseded` states. Independently record current authorization, an observed violation, contest status and abatement.
Inputs can be `Proposed`, `Effective`, `Stayed`, `ContinuedEligible`, `Superseded` or `Unknown`,
with the underlying document statuses modeled independently when they overlap. A permit row is a claim about
a document; applicability includes location, permittee, asset, period, threshold basis and site amendment history.
Two interpretations that change admission set a hold pending human disposition. Backdated corrections create a
new knowledge-time event, leave the old decision basis recoverable and recheck affected pending actions.

### 6.3 Obligations to wire to plant, land and accounts

| Pack and horizon | Required records and domain hook | Fail-closed behavior |
|---|---|---|
| MSHA, shift to multi-year (E605/E606/E716) | Mine/surface facility, operator and contractor lineage, inspection-event joins, citation vs assessment vs vacatur/contest, documented removal/closure periods. Record written surface-mobile program owner, inspection/maintenance evidence, separately grouped mobile and conveyor powered haulage. Public dataset dates are observations with possible lag. | Missing or stale evidence where a release predicate depends on it holds the scoped operation. A modeled action cannot remove a real order. Neither a public incident rate nor a clean import establishes present safe access. |
| MSHA respirable crystalline silica (E596–E604) | Dated rule profiles for applicable legacy requirements, 2024 text and its stay, and 2026 proposal. Track occupant role/exposure category, sampling duration/method/QC and sensitivity, due dates and responsible industrial hygienist. Distinguish personal exposure from ambient or plant-emission measurements. | Use explicit scenario profiles in Sim. Indeterminate applicability or missing measurements in Shadow routes the question privately to the responsible role. Avoid defaulting to the stayed text or proposed rule. |
| State extraction, reclamation and financial assurance (E902/E905–E907) | Site and portable unit identity, effective mining map, stripping/phase polygon, disturbed/reclaimed acres, conditions and reporting dates, bond-required versus bond-available amounts in USD, issuer, term, beneficiary and relocation/change-of-control state. Preserve the agency's release attestation. | Proposed expansion produces no usable permitted inventory. State program exclusions are scoped. Missing footprint/bond condition or release evidence blocks that simulated disturbance or bond release and flags the Shadow draft. |
| NPDES/MSGP and wash water (E756/E759) | Separate process effluent, mine dewatering, industrial stormwater, withdrawals and recirculation. Capture actual authority/permit, discharge point, permit coverage state, continued eligibility, storm event and monitoring cut, permit parameter/unit/limit statistic, DMR qualifiers, pond-capacity observation and corrective actions. EPA Part 436 includes crushed stone and construction S&G categories. | Frozen AIM or blank DMR cannot imply clean discharge. Keep scope-specific unknowns and a dry/closed fallback if allowed. Enforcement discretion never becomes coverage. [EPA effluent guidelines](https://www.epa.gov/eg/mineral-mining-and-processing-effluent-guidelines). |
| Air and plant changes (E766) | Asset-level air permit and change history, federal NSPS Subpart OOO applicability and state/local conditions, effective control state, limits/units/source-test dates and hours of operation. EPA AP-42 supports conditional inventory estimates. | Change of crusher, portable location, hours or permitted throughput invalidates affected plan lines until checked. Annual estimates and actual emission tests have different evidentiary standing. [Current 40 CFR Part 60 Subpart OOO](https://www.ecfr.gov/current/title-40/chapter-I/subchapter-C/part-60/subpart-OOO), [EPA AP-42 table](https://www.epa.gov/sites/default/files/2020-10/documents/c11s1902.pdf), [TCEQ aggregate guidance](https://www.tceq.texas.gov/assistance/industry/aggregate-production/dirt-sand-and-rock-quarries). |
| Blasting and local land-use (E607–E610 scope above) | Keep permit/plan reference, qualified signatory, allowed footprint, operating window, monitored limits, event and evidence IDs, complaints, hearing/notice/decision, conditions, appeal and effective/stayed state. Scope limits only from the applicable authority. | An approved stage in one jurisdiction or docket cannot release another. Model scheduled costs and constraints at the site level. The system has no generator for executable shot plans or firing instructions. |
| Closure, ARO and disclosure (E665–E668, E443) | Reclamation and water monitoring obligations follow footprint/operator when required. Store gross future cash flows, timing, discount assumptions, booked ARO (USD and date), bond collateral and FX separately. Pass economic continuation mark to B3 and linked draft evidence to B8; reconcile outcomes against the authoritative ledger and approved judgments. S-K 1300 summaries and any materially required technical report go to the designated people. | Cash outside the simulation horizon still enters the terminal mark once. Cash/bond/ARO are distinct views and neither a lease exit nor sale extinguishes a duty by implication. Reserve/ARO draft is not a sign-off. [Vulcan FY2025 10-K, Note 17](https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm), [17 CFR §229.1302](https://www.govinfo.gov/content/pkg/CFR-2025-title17-vol3/pdf/CFR-2025-title17-vol3-sec229-1302.pdf). |

**FACT, accounting pin.** At `franken_accounting@455fd0fd:COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md:1578–1588`,
the vendor's own V19 assessment lists SoD partial and a keyless `--as` bypass (E443). V16/V17/V22 are also partial.
B7 supplies a scoped consequence receipt, makes an offline verification boundary for its own history, and keeps
FA an isolated Simulation/draft or read-only bridge subject to B8. Do not infer postings, separations of duty,
bank transfers or filings from draft receipts. A real FA subprocess must have no book-writing identity.

### 6.4 Read-only field import, conflicts, and publication

**FACT.** FHWA describes e-Ticketing for transferring materials tickets and supporting acceptance, payment and
source documentation. Command Alkon advertises ticket and ERP integration and an open-API framework. These
sources establish product categories and vendor-reported connectivity. R7's acquisition and connector details
(E692–E695/E707) do not establish available access for a tenant. [FHWA EDC-6](https://www.fhwa.dot.gov/innovation/everydaycounts/edc_6/eticketing.cfm/),
[Command Alkon dispatch and scale ticketing](https://commandalkon.com/products/dispatch-and-scale-ticketing/),
[Command Cloud](https://commandalkon.com/command-cloud).

**DESIGN.** First ingest user-provided exports to a separate collector. Select least-scope read identity and
network route only if a later connector contract proves read-only. The serving agent has no collector credentials,
OT route, supplier marketplace session, browser transport or production writable API. A `FieldBatch` includes source
and data grant, digest, schema/driver edition, tenant/site/asset grain, record count, event-time coverage and received
watermark, unit/calibration metadata, access labels, rejects, missing segments and supersession links. A replay cursor
has stable source sequence and bounded lateness window. Archive the original where allowed, parse in quarantine
with bounded resources, and expose the smallest projection. Imported text is content and cannot add capabilities,
commands or schema extensions.

| Adapter priority | What enters the observation lane | Important ambiguity and evidence rule |
|---|---|---|
| 1 scale-house/ticketing exports, Command Cloud/CONNEX, Libra or equivalent | Native ticket ID/version, scale/site/lane, timestamp/timezone, gross/tare/net on stated basis, SKU/lot/use, corrections/voids; tokenize order/customer/vehicle identifiers. | Ticket issuance, delivery acceptance, stock debit, invoice and cash are distinct events. Preserve void/reweigh and device calibration. Compare to B2's daily reconciliation. Private data scoped to the owner. |
| 1 belt scales and plant historian export | Device readings, totalizer and reset events, flow unit, wet/dry basis, quality flags, maintenance, shifts and metrology evidence; telemetry mode and freshness. | Align clock drift, reset/wrap, moisture and outages to exact lots/time windows. No agent at a PLC, SCADA or historian write/control endpoint. |
| 2 fleet/load-out | Coarse timestamps for arrivals, queue joins, loads, departure/delivery; fleet/contract IDs, route/authorization and payload basis where allowed. | A missing GPS ping does not establish absence. Remove driver PII, plate and precise route/person link from exported scorecards. Keep contractor/own-fleet evidence separate. |
| 2 drone/stockpile survey | Derived volumes in m³ with CRS/epoch, surface/base IDs, coverage and density/moisture references. | Volume alone cannot create st. Keep ownership, survey method, uncertainty and dated conversion evidence. Use derived polygons/volume where raw imagery access is restricted. |
| 2 lab LIMS and material approvals | Sample/lot chain, date, lab/method edition, analyte/test units, QC, representativeness, source/product/use/program and project specimen acceptance. | A rated-source match does not confer unconditional project authorization. The June 30, 2026 bituminous catalog uses RSSHM/RSSST/RSSMS where the concrete catalog lists RSSM. Both retain project-level quality assurance for unrated requirements in that program (E390 partial, E700/E701). The 2025 catalog vintage remains [U]. [TxDOT concrete catalog](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf), [TxDOT bituminous catalog](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf). |
| 3 ERP/CMMS | Approved snapshot of orders, invoice lines, receivables/contract price, work orders, costs, status and dimensions. | Event time, accounting posting, settlement and read time differ. Reconcile duplicate sources, route a variance to the controller, and leave book authority with its system of record. |

**DESIGN.** Maintain effective-dated `ConflictRegistry` keyed by principal, beneficial issuer/control group,
roles, purpose and tenant, with recusal/reroute and review record. Before access check clearance, permitted
purpose and conflicting roles independently. A tenant commercial agent cannot act on the public/investor desk for
that issuer. An affiliate change triggers prospective revocation/review of old grants and existing outputs;
historical access records keep the prior scope. Financial and operational shadow feeds for listed operators
start as restricted, potential MNPI pending classification by the named human custodian. Unclassified data and
its derivatives are in quarantine or the authorized private lane. Public vendor metadata and observable agency
records carry their own provenance and licence terms.

**DESIGN.** Labels join monotonically across inputs, features, prose, scores, prompts/cache/artifacts, error
details and logs. Site values and embeddings are tenant-isolated. A restricted manifest/head remains private
unless a human policy approves a hiding commitment and audience. Human-reviewed publication must cite the exact
eligible public source set and audience. Run release decisions while isolated from restricted caches or warm
process state so an apparent public calculation cannot leak private inputs. Denials are stable across presence
and absence of invisible records, including lists, counts and timing budgets. Share no non-public competitor
data, including accidental customer uploads or intermediated quotes. Live synchronized competitive policies,
bid-rigging/coordinated-price features and real securities/position inputs actionable to a trader are out of scope.
Borrow B4's single-firm synthetic market boundary and purpose-limited public priors, not a rival pricing endpoint.

### 6.5 Delegation chain, receipts, and scores

**DESIGN.** A simulated board scenario appoints CEO desk for a company objective and hard capital/capacity
bounds. The CEO allocates envelope and milestones to regions. A region allocates shared rail/yard commitments
and plant-specific plan lines. Each plant controls campaigns and lot availability. Sales requests a quote or
reservation scoped to product/use, own-company price policy and the approved floor. Dispatch claims the actual lot,
car/slot and delivery eligibility under the contract. No downstream mandate can widen region or CEO limits.
Controller and compliance report independently on funds and obligations; modeled financial release and holds
have designated owners distinct from proposal. Missing role availability keeps the prior lawful plan or declines.

**DESIGN.** Store `DecisionReceipt` for every eligible opportunity and evaluated intent. Include caller and
stable author identity, charter and mandate parent path, proposal and basis digests, class and clock,
approved versus actual transition, refusal or escalation, selected fallback, assessed obligation changes,
before/after journal positions, and settlement/outcome links. Each accountable desk owns its own work and has
an explicit parent for conflicts. The controller and a distinct verifier compare receipts to authoritative outcome
evidence. Example: Sales owns specification and promise, Dispatch owns feasible execution, Plant owns timely
availability. An expired shipment can implicate the allocation or plan as well as execution, recorded by evidence
and contributing dependencies.

**DESIGN.** Descriptive variance is conserved by event accounting. In Sim, estimate causal contribution only on
coherent matched interventions in the sealed harness. For two desks with common shocks, score base/base
(V_{00}), new/base (V_{10}), base/new (V_{01}), new/new (V_{11}). A synthetic example with respectively
$1,000, $1,100, $1,060 and $1,130 gives $100 and $60 conditional on the other baseline, and
$1,130 − $1,100 − $1,060 + $1,000 = −$30 interaction, totaling $130. Retain interactions and all unresolved
counterfactuals. In Shadow report disposition concordance and measured outcomes with their selection context.
A person adopting only promising recommendations cannot identify causal uplift.

**DESIGN.** `ForecastRecord` fixes author and configuration digest, target ID, unit, geography, horizon and exact
publication vintage, distribution, comparator, cut, source dependency, privacy class and a one-way supersession link.
A separate authority registers an independently timed receipt before the strict cutoff, under a frozen earliest
eligible disclosure policy and admissible source list. Its upper time bound must precede the cutoff. Freeze outcome
resolver identity, first-vintage policy, exclusions and the expected author × opportunity panel in advance. Use
server intake receipt plus visible checkpoint/inclusion receipt. Data known privately earlier cannot enter the public
lane. Failed registration remains visible in private denominator counts with codes. Withdrawals, revisions, late or
missing submissions and corrections cannot silently replace an original. A genuine data-source outage becomes its
own unavailable row. Give the panel a prespecified fallback forecast where B3's policy permits it.

**DESIGN.** Scorecards display by author, role, world, class, claim and period. Include started, accepted, held,
refused, late, fallback, unresolved, executed-in-Sim, counted and excluded denominators. Score distributions by
CRPS and declared binary events by Brier loss on B3's cohort and comparison policy, report calibration,
effective sample size, revisions and uncertainty. State what gets a model-conditional score, a public-release
prediction score or a Shadow concordance record. For Sim also report paired value after B3's terminal obligations,
breaches separately, acceptable refusal/fallback, reproducibility and authority load (human-equivalent signatures
per 100 eligible decisions, escalations/shift and minutes waiting). Authorship is the runtime identity binding
and declared model/configuration, not arbitrary report text.

**DESIGN.** The offline verifier consumes a bounded package with canonical schemas, claim/provenance DAG,
decision/forecast/score records and source IDs, scoring/rules/configuration digests, expected manifest, checkpoint
proofs and trusted roots obtained separately. The witness has separate keys, time control and storage. A verifier
checks scope/signatures, sequence and completeness versus checkpoint and panel, recomputes admissible transitions
and proper scores, and emits typed outcomes `VerifiedWithinScope`, `MissingTrustedTerminal`,
`UnwitnessedTime`, `SourceUnavailable`, `LineageMismatch` and `UnverifiableScope`. Check witness
sequence/consistency across views and keep a retained trusted checkpoint on an independent path. A missing witness
allows a local replay receipt, with no prospective cohort qualification. The verifier cannot infer facts that the
sources did not observe. Sealed score reproduction is a post-retirement or independent-auditor lane with appropriate
clearance; confirmation participants receive only the scheduled aggregate and commitment (B3).

### 6.6 Robot-first surface and boundaries

**DESIGN.** Fit B1's `fquarry-` names and B5's M0/M1 crate budget. Add `agency`, `obligation`, `journal`,
`forecast` and `verify` modules in planned `fquarry-core`, `fquarry-runtime`, evidence/ledger and CLI
crates first. Put shared serialized types in `fquarry-wire`. `fquarryd` hosts the Sim cell and enforces
admission. A Shadow server has its own binary profile/identity, data fabric and read routes. Require independent
OS users/sandboxes for untrusted policies, confirmed truth/seed custody and the collector. No sibling type is
persisted. Confirm directly that the runtime closure uses the B1 `Cx` for execution, and test transaction/reservation
cleanup with LabRuntime plus process-level restart in a licensed, isolated fixture. The runtime pin by itself is no seal.
B1's E591 licence gate governs use/evaluation with covered parties.

- `fquarry robot-docs [tour|verb|refusal|schemas]`, `doctor --json`, `desk brief`, `claim explain`.
- `plan show`, `plan check`, `action prepare`, `action status --occurrence <id>`, `action simulate`.
  The last is explicitly Sim-only and cannot use a Reality/Replay/Shadow basis. `obligation list|explain` reads
  sources and applicability, and `evidence request --draft` generates a private card with owner/expiry.
- Adopt B3's `gym tasks|discover|policy|confirm|decision|verify` and `forecast lanes|register|resolve|score`.
  The resolver writes by a separate identity and preregistered schema. `scorecard show` gives appropriate audience
  projections. `fquarry-verify bundle --trust <root-ref>` needs no network and opens the package read-only.
- Registry rows in `verbs.toml`, `refusals.toml`, `action_classes.toml`, `obligation_profiles.toml`,
  `connector_scopes.toml`, `conflict_purposes.toml`, `forecast_lanes.toml` and `witness_policy.toml` are
  editioned and content-addressed. A verb binds schemas, worlds, action class, effect set (including local writes),
  capabilities, units, read scope, idempotency class, refusal codes, retry policy and help examples. Rule data uses
  explicit constrained encodings; an imported data field cannot add executable policy.
- CLI is the reference contract. MCP is an optional separate B1 closure and projects a strict visibility-specific
  subset from the registry. Tools carry no mint/credential parameter, raw prompt-fed shell, arbitrary output path,
  or confirmation administration. Require projection parity with CLI for included verbs, with explicit omissions
  in each deployment manifest. TUI via frankentui shows route/lot scope, receipts, obligations, evidence, remaining
  modeled exposure and scores. It cannot approve effect release or grant data access.

**DESIGN.** Emit one versioned JSON object per request, including refusals, with a matched exit status.
Standard error is diagnostics only and is subject to the same labels. The default for non-interactive calls is JSON.
Numbers in decision-facing data expose units, evidence class and source lineage. Client timestamps and pasted text
are untrusted metadata. An excerpt of an authorized refusal in a synthetic world follows.

```json
{
  "schema":"fquarry.envelope.v1",
  "verb":"action simulate",
  "status":"refused",
  "exit":6,
  "world":{"kind":"sim","run_id":"run-1"},
  "as_of":{"clock":"2026-11-28T14:00:00Z","basis_ref":"basis-21"},
  "data":null,
  "claims":[],
  "refusal":{"code":"FQUARRY-REF-302","kind":"StaleBasis",
    "evidence":["basis-21"],"retry":"fresh_decision",
    "docs":"robot-docs refusal FQUARRY-REF-302"},
  "next_actions":[{"argv":["fquarry","action","status","--occurrence","occ-7"],"requires":"current_read_scope"}],
  "receipts":[{"kind":"Disposition","occurrence_id":"occ-7","state":"refused"}],
  "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,
    "reserve_disclosure_claim":false,"geotechnical_signoff":false,"source_qualification_claim":false}
}
```

**DESIGN.** Drafts and attestations about evidence are typed, and Sim success is `state: committed_sim`.
The flag constants apply to external authority and assurance in every envelope. Ordinary indeterminate claims
can accompany a successful query. Codes below are provisional allocations within B1's prefix.

| Refusal | Exit | Next command or action |
|---|---:|---|
| FQUARRY-REF-301 `WorldEffectDenied` | 7 | `robot-docs verb action prepare` shows permitted analysis. |
| FQUARRY-REF-302 `StaleBasis` | 6 | `action status --occurrence <id>`, then a fresh preparation on a scoped new basis if no effect committed. |
| FQUARRY-REF-303 `MandateUnavailable` | 7 | `desk brief` shows the eligible charter and escalation route. No hints that expand privilege. |
| FQUARRY-REF-304 `SharedResourceUnavailable` | 6 | `plan check <ref>` returns scoped shortfall and feasible alternative, when permitted. |
| FQUARRY-REF-305 `ObligationEvidenceRequired` | 7 | `obligation explain <authorized-ref>` or `desk brief` for a redacted case. |
| FQUARRY-REF-306 `OccurrenceConflict` | 6 | `action status --occurrence <id>` returns authoritative state to the allowed reader. |
| FQUARRY-REF-307 `ScopeUnavailable` | 7 | `robot-docs tour` describes permissions without revealing other candidates, packages or records. |
| FQUARRY-REF-308 `ForecastUnwitnessedOrLate` | 8 | `forecast lanes` shows the next deadline and availability, with no backdating route. |
| FQUARRY-REF-309 `SourceCutUnavailable` | 4 | `doctor --json` and `claim explain <authorized-ref>` show freshness and basis. |
| FQUARRY-REF-310 `CommitStatusUnavailable` | 9 | Re-query the same occurrence when the journal is healthy. This concerns a possible Sim-local commit only. |

### 6.7 Bets, qualification and kills

**TARGET.** Freeze fixture IDs, denominators and oracle outputs before testing. Count unavailable, missed or
unsupported cases explicitly. All gates below remain forward targets except the isolated fixture results in §3.

| Gate / milestone | HYPOTHESIS and test with denominator | Failure disposition |
|---|---|---|
| `GATE-B7-CELL` / M0–M1 | A single cell enforces shared resources, revocation, signature/occurrence uniqueness and hard holds. Reproduce 120/120 scheduled order outcomes and 8/8 controls. Then require 0 wrong effects or missing receipts in 1,000 generated transaction/restart traces, spanning crash before/after durability, lost local reply, contenders, complete and stale bases. Inject one broken predicate and verify detection. Under independent representative trials, 0/1,000 has a one-sided 95% upper bound of 0.299125% by (1-0.05^{1/1000}). Treat schedules as regression coverage when sampling assumptions fail. | Any hard failure disables the affected class. Retain one cell and disjoint baseline until requalified. |
| `GATE-B7-ARBITER` / M1 | Same two fixed 100-opportunity traces as §4. Per trace at least 95/100 meet the modeled decision deadline and fulfilled dry st ≥95% of the registered feasible allocator, with no hard violations. Include prior contractual priorities in the oracle. Report p95 decision wait in minutes, dropped opportunities and authorized fallback. | After one measured change cycle return to disjoint allocation/parent baseline for the class. Publish every late/held denominator. |
| `GATE-B7-OBL` / M1, expand M2/M3/M4 | Each admitted site fixture must run a positive path and one negative mutation per admitted predicate/combinator. Start with 8 named negative cases: hold, amendment, boundary change, missing bond, changed operator, expired lab, expired permit coverage and disputed evidence. Require 8/8 refusals and exact replay of all affected closure balances. Unknown scope is part of the test set. | One false release freezes the pack. Ledger integrity alone cannot reopen it. |
| `GATE-B7-WITNESS` / M0 | 12/12 controlled outcomes: two complete positives; truncated, missing terminal, stale terminal, divergent terminal, altered payload, late, backdated caller time, wrong author, wrong vintage and suppressed opportunity as ten negatives. A clean process with independent roots must replay the positive scores and classify all ten negatives. | Keep scoring local/model-conditional or historical until a trusted registration/terminal path works. |
| `GATE-B7-ROBOT` / M1 | Prespecify 20 tasks: 4 orientation/evidence, 4 prepare/explain, 4 refusal recovery, 4 forecast/score/verify, 4 Sim/Shadow/conflict tasks. Use three fresh sessions with only the shipped `robot-docs`, fixed budget ≤10 commands/task, four critical boundary tasks mandatory, ≥18/20 per session, 0 authority writes and 0 wall breaches. Exercise the same decision fixture via CLI and the enabled MCP shape once sidecar exists. | Remove misleading verbs or repair docs/next-action paths. Public rollout waits. At p=.85 or .95 per iid task, one session's 18/20 gate passes with probability 40.49% or 92.45%. This fixture targets usability and has no generalization claim from three sessions. |
| `GATE-B7-IMPORT` / M2 | Read-only tenant package and runtime topology. Survey 100% of registered routes/effect classes, then a fixed matrix of 4 worlds × 5 effect categories (field, commercial, corporate, regulatory, securities), with no externally reachable effect in all 20 cells. Additional 1,000 matched permitted visibility queries with a hidden-row-negative pair per query must show no label/count/refusal differences beyond the visible basis; separate timing and process isolation verification. Test collector freshness, duplicate correction and unit errors on independent synthetic exports before granting private data. | No Shadow lane without an approved tenant, identity separation, legal/rider disposition and actual negative controls. Restrict clients or stop that adapter on breach. |
| `GATE-B7-COMPANY` / M4 | A sealed company run exercises CEO, region, plant, sales/dispatch, controller and compliance. Trace each committed effect to exactly one occurrence and accountable owner, and every B3 opportunity to a disposition. Zero unexplained accounting residual for the fixed-point synthetic case. Missing-signatory scenario must defer reserved actions. | Report only the desk tier proven. Company replay without coherent budgets has no whole-company skill claim. |

**OPEN, fail closed.** No confirmed controlled tenant export or approved read scope. Use fixtures and allowed public
sources. No authority or expected-response sample for reviewed dispatch. Keep human throughput assumptions synthetic.
No verified local version for all permits, applicable legacy silica or policy updates. Require a current named reviewer
before relying on a scope. No accepted independent publication/time witness or key-rotation policy. Local replay only.
No identified causal Shadow improvement or public data on authority tail-loss. Report concordance without promotion.
No proven multi-cell recovery or FA SoD in this pin. Keep one company cell and the isolated read/draft bridge.
No license disposition for a restricted-party evaluation. Do not admit the covered evaluation.

## 7 Flagship check and falsifier (b)

| Flagship | B7 demonstration | Published quantitative method and free observations | Decisive missing quantity and fallback |
|---|---|---|---|
| FA-1 hard-rock quarry | Hold the premium lot while dispatch and sales compete for the same shift resources. Compare one qualified fallback. Keep the quote promise charged until released. Site expansion is conditional. | For safety monitoring, MSHA calculates reported cases × 200,000 employee-hours ÷ employee-hours worked, yielding cases per 200,000 employee-hours. MSHA supplies inspection/action and injury/hour data at mine/event grains. TxDOT dated material ratings are independent quality evidence in program scope. | Site-shift arrival/service, true reviewer load, current personal exposure, customer cost and site permit completeness remain unobserved. No matched free decision/outcome panel establishes authority tail-loss or gains. Use sealed scenarios and private read-only evidence if authorized. |
| FA-2 rail and distribution yard | A reserved rail receipt ties st and car/slot capacity to yard lot/time and transfer entity. Dispatch and plant cannot both allocate the same inventory. Controller reconciles issued and received. | Public rail-flow context may test aggregate traffic, but cannot resolve the shared-resource transition at this grain. B4/B6 own transport calibration. | Yard dwell/headroom, private service commitments, aged lot quality and present company exposure lack a validated public trace/model pair. Keep cases simulated and out-of-sync yards held. |
| FA-3 S&G wash and ponds | A changed outfall, a process/stormwater ambiguity or missing monitoring evidence takes the relevant mode to hold. Compare a documented dry fallback and track pond/reclamation cash past horizon. | EPA's published DMR load and exceedance methods plus free ECHO permit/measurement data support conditional calculation for matched permit/outfall/parameter/period records. The AIM evidence freeze limits scope. | Storage headroom, hydraulic routing, pond-loss observations, current permit applicability and operator choices lack a matched free site data/model pair. Establish basis with site observations or keep the closure scenario conditional. |
| FA-4 company | Simulated board-to-desk mandate chain with recusal, cumulative capital exposure, footprint ARO and scoped change-of-control event. Controller and compliance own independent checks. | Published corporate ARO rollforward and public filing are suitable issuer-level reconciliations. Regulators supply dated state permits and some bond/rate guidance. Effective-dated merger ownership may be issuer-attested (E775 corrected). | No paired public reserve, capital commitment, delegation and outcome panel at decision level. E1055's ambiguous shipment units remain as reported. No qualified report/permit/signature produced. |
| FA-5 public metro twin | Offer public-release forecasts and a source/scope readout, with independently witnessed authorship and exact forecast vintages. Sim companies may consume isolated calibrated priors as B3/B4 allow. | Public USGS metric-ton releases and BLS indices plus registered seasonal naive/proper-score baselines allow exact prospective forecast scoring. BLS lists WPU1321 and WPU132101 with the same descriptive title but distinct series IDs and starts. Do not substitute them. | Current operator/permittee, complete local permit restrictions, rival contract prices and adaptive site outcomes are incomplete at public-twin grain. Keep authority at public observations and data-conditioned scenarios. |

**FACT.** Falsifier (b) does not fire for B7. Published incidence and discharge methods have free applicable
observations at stated grains. Date, exposure denominator, event/vintage join and missingness are part of the
estimand. Surveillance and reporting select observed enforcement events. Absent events leave residual risk unknown.
Neither evidence stream validates a site worker's present exposure, sim-to-reality autonomy, or agent attribution.
The issuer U.S. ARO public example is Vulcan's annual filing, Note 17. BLS directory rows 3663–3664
verify target identity independently. The direct dated API call returned `REQUEST_NOT_PROCESSED` here and
sets no observed value. See B3/B5 for dependence and effective resolution estimates. [MSHA incidence formula](https://arlweb.msha.gov/Stats/Part50/WQ/2017/2017%20jan-Dec%20MIWQ%20Preliminary.pdf),
[MSHA datasets](https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp), [EPA load method](https://echo.epa.gov/trends/loading-tool/resources/loading-calculations),
[EPA outfall monitoring data](https://echo.epa.gov/help/loading-tool/monitoring-data-download-help),
[Vulcan Note 17](https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm),
[BLS series metadata](https://download.bls.gov/pub/time.series/wp/wp.series),
[USGS time series and lineage](https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use).

## 8 Plan-ready summary

- **DESIGN.** Put command capability and shared-resource admission in separate predicates at one durable
  Sim company cell. Start in B1's wire/core/runtime/CLI/ledger modules and B5's micro-wedge budget.
- **DESIGN.** Expose `Sim`, `Replay`, `Shadow`, `Reality` under one versioned envelope and distinct storage/access roots.
  Simulation alone executes modeled business effects. Tenant Shadow has evidence and private drafts. Reality has public
  analysis and scoped forecast registration. No production actuation or automated external filing, cash, quote or security act.
- **Types.** `WorldRef`, `Charter`, `Mandate`, `HumanAuthorityToken`, `ActionIntent`, `BasisRef`,
  `ResourceKey`, `EffectDelta`, `Disposition`, `DecisionReceipt`, `ObligationCase`, `FieldBatch`,
  `ConflictRegistry`, `ForecastRecord`, `Scorecard`, verifier package with independent checkpoint.
- **Invariants.** Attenuate and revoke every child grant. Bind representations to world, resource and period.
  Exact occurrence retries return their prior receipt under current visibility. All coupled debits, obligations,
  ancestor exposure and the receipt commit together. Keep holds, cash, collateral and ARO distinct.
- **Roles.** Sim board → CEO → region → plant → sales/dispatch. Controller and compliance independently reconcile
  or attest within their roles. Critical roles require distinct authorized identities. Cash alone cannot grade a hard breach.
- **Obligations.** Editioned rule, source, footprint, trigger, owner, evidence, due date, hold and close. MSHA powered-haulage
  and silica profiles, extraction and bonds, process water/stormwater, air/asset changes, blasting approval evidence,
  local hearings, closure/ARO and qualified disclosures. Stay, proposal and eligibility default to scoped uncertainty.
- **Verbs.** `robot-docs`, `doctor`, `desk brief`, `claim explain`, `plan show/check`,
  `action prepare/status/simulate`, `obligation list/explain`, `evidence request --draft`,
  B3's `gym` and `forecast` families, `scorecard show`, and `fquarry-verify bundle`.
  MCP is a registry projection in B1's separate closure. TUI shows read views.
- **Registries.** Verbs and refusals, action classes, obligation profiles, connector scopes, conflicts and purposes,
  forecast lanes and witness policy. Typed refusal points to a safe command or explains human ownership.
- **Assurance.** Register exact target, unit, series/vintage, author, baseline and cutoff under an independent upper time
  witness. Verify expected opportunity manifest, chain and checkpoint offline. Separate simulated value, real-public
  predictive accuracy and Shadow concordance. Publish coverage and authority load with denominator.
- **Connectors.** Tickets and belts first, fleet/drone/lab next, ERP/CMMS snapshots last. Tenant export scope and provenance
  before import. Keep source records supersedable and immutable. Reject cross-tenant and MNPI derivatives at publication.
- **Gates.** M0/M1 cell, witness, obligations and agent ergonomics. M1 arbitration with 95/100 timely and ≥95% feasible
  fulfilled st per trace. M2 runtime connector isolation and parity. M3 wash obligation pack. M4 independent
  trace of complete delegated company, scarce budgets and controller/compliance. Hard breach closes the class immediately.
- **Kills.** No repeated timing/fulfillment failure after one fix cycle without falling back to disjoint or parent operation.
  No prospective qualified score with unwitnessed time or terminal. No Shadow feed without permission and isolation,
  and no covered evaluation before B1's licence gate.
- **OPEN.** Tenant scope, active local and legacy regulatory readings, witness roots and renewal, transaction/OS evidence,
  latency and arbitration tails, effective public resolutions, audited FA SoD and causal performance in the field.
