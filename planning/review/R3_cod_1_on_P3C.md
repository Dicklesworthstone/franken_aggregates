# Round 3 review · cod_1 · P3C

## Summary

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-cod_1-01 | P3C:§§23.3–27.3 | implementability | minor | Give each of the 15 ADRs a one-sentence Why, preserving the integrated decisions. |
| R3-cod_1-02 | P3C:§§25.6, 26.6, 27.6 | seam | major | Resolve sent actions by original identity and make a missing-basis remedy explain the blocker. |
| R3-cod_1-03 | P3C:§§23.8–27.8 | seam | structural | Enforce the current mixed fallback rules and carry qualified scope forward. |
| R3-cod_1-04 | P3C:§§25.4, 25.8 | correctness | major | Separate exact ARO calculations from cent-quantized book roll-forwards. |
| R3-cod_1-05 | P3C:§25.8 | correctness | major | Verify jointly rounded issuer inputs in KAT-AGG-14. |
| R3-cod_1-06 | P3C:§§25.4, 25.8 | correctness | major | Use the statutory extraction footprint and applicable county imposition in KAT-AGG-15. |
| R3-cod_1-07 | P3C:§26.4 | correctness | major | Test the reserve-summary threshold on registrant-attributable amounts. |
| R3-cod_1-08 | P3C:§§25.4–25.5, 25.8 | seam | major | Carry the §33 transition identity into accounting and §39’s linked correction path. |

## Changes


### R3-cod_1-01 — Make the reason for each ADR explicit

All 15 registered ADRs have a decision paragraph. R2 made eight rationales more concrete, and several others already state their reason in the same paragraph. Pull those reasons into one-sentence Why statements and add the missing motivation where the paragraph only defines a mechanism. This keeps the R2 decisions, anchors and branch boundaries.

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -53,10 +53,13 @@
 can hold a pending action while the old decision remains reproducible (ADJ-X8-4, ADJ-X6-1).
 
+**Why.** Identical work on the same footprint can have different coverage after an operator or instrument change.
+
 **ADR-OBL-02 — Carry obligations with the disposition.** Revalidate the action's permit revision, read set,
 authority and hold epochs at the §33 commit boundary. Disturbance, available assurance, linked stock or
 plant effects, and finance intent enter the same Sim company-cell disposition. A sale, portable move or
 lease exit triggers an applicability review and preserves outstanding cases pending a documented disposition.
-Admission checks permit, assurance and holds against one shared state before comparing value. Separate
-checks could let concurrent actions exceed the same hard limit (INV-P6, ADJ-P-5, ADJ-X8-4).
+Admission checks permit, assurance and holds against one shared state before comparing value.
+
+**Why.** Separate checks could let concurrent actions exceed the same hard limit (INV-P6, ADJ-P-5, ADJ-X8-4).
 
 **DESIGN.** Each pack maps evidence to the operation and names the fallback for held scope.
@@ -277,11 +280,15 @@
 Separate issued ticket, correction, custody handoff, customer acceptance, billing and settlement.
 A source's observed sequence and the expected roster matter as much as agreement of totals.
-This ordering exposes missing loads and measurement drift that a copied ERP row cannot (ADJ-X8-5, IW-04).
+
+**Why.** Independent metrology and a closed roster expose missing loads and measurement drift in ERP totals
+(ADJ-X8-5, IW-04).
 
 **ADR-FIELD-02 — Isolate collection and keep the twin read-only.** Put a bounded collector, quarantine and
 private CAS behind a tenant-specific identity and source-purpose grant. The serving agent has only the
 minimum approved projection. Escalation is an internal draft with authorized recipients. Prove the complete
-route from connector through render, storage and recipient, since a draft accepted by an automatic action
-system can have a real effect. Keep native OT and writable services outside every serving process (§33).
+route from connector through render, storage and recipient. Keep native OT and writable services outside every
+serving process (§33).
+
+**Why.** An automatic action system can turn a draft into a real effect.
 
 **ADR-FIELD-03 — Resolve what the operator knew by the cut.** The twin of record is the versioned view of
@@ -290,5 +297,8 @@
 gaps. ERP and FA retain their own authoritative scopes. Public twin entities and scenario twins may link
 through approved identity evidence. Keep simulated counterfactuals and public roll-ups out of the observed
-series. A corrected ticket can change today’s view and preserves yesterday's receipt (ADJ-X6-1, ADJ-X8-5).
+series.
+
+**Why.** A corrected ticket can change today's view while yesterday's receipt preserves what the operator knew
+(ADJ-X6-1, ADJ-X8-5).
 
 **DESIGN.** Start with uploads. Each later connector must close a specific evidence gap.
@@ -465,7 +475,8 @@
 Keep the §21 `FreightRole`, `CarrierRelationship`, `ControlTransferPoint` and `TransferTitleCutoff`
 and separate product, customer freight, carrier AP, fuel/detention, taxes and internal legs (ADJ-X4-6).
-Only the controller's approved policy interprets these facts, and one effect key owns one posting mode,
-because classifying once per custody/contract key prevents duplicate revenue, freight or cost entries across
-asynchronous ticket, invoice, tender, delivery, stock and payment clocks.
+The controller's approved policy interprets these facts, with one posting mode per accepted recognition effect.
+
+**Why.** One owner prevents duplicate revenue, freight or cost entries across the ticket, invoice, tender,
+delivery, stock and payment clocks.
 
 **ADR-ACCT-02 — Split simulation arithmetic from posting authority.** The deterministic pure-Rust
@@ -473,7 +484,8 @@
 Sampled worlds are oracled against the admitted FA fixture path. FA subprocess receipts are the only
 authority for posted money in audit, conformance and the M4 company tier. Shadow uses read-only authorized
-FA evidence and review drafts. Serving identities have read-only access to real books. Isolating the fold
-keeps subprocess latency out of multi-world scoring and binds audit and book claims to FA receipts
-(ADJ-X7-2/8, §39).
+FA evidence and review drafts. Serving identities have read-only access to real books.
+
+**Why.** Isolating the fold keeps subprocess latency out of multi-world scoring and binds audit and book claims
+to FA receipts (ADJ-X7-2/8, §39).
 
 **ADR-ACCT-03 — Reconcile by external cash and lot ancestry.** Match physical custody, book cost and
@@ -483,5 +495,6 @@
 be invariant to internal transfer markup, presentation and allocation changes with fixed physical and
 external tax facts. Use §32's cash-and-terminal convention once per remaining claim and obligation.
-Uneliminated transfer margin can inflate reported EBITDA without any corresponding external cash.
+
+**Why.** Uneliminated transfer margin can inflate reported EBITDA without any corresponding external cash.
 
 **ADR-TAX-01 — Determine tax at the applicable trigger and jurisdiction.** Register mineral, end use,
@@ -489,6 +502,8 @@
 Keep sales/use, severance, income, deferred and economic cash-tax schedules independently keyed.
 Unknown exemption, basis, election, utilization or taxpayer blocks an authoritative line. Allow explicit
-scenario branches for comparative cash only. Sales tax, severance and depletion treatment depend on statutory
-triggers, end use, situs and delivery-title facts beyond the ledger evidence (E454–E465, ADJ-X7-3).
+scenario branches for comparative cash only.
+
+**Why.** Sales tax, severance and depletion treatment depend on statutory triggers, end use, situs and delivery-title
+facts beyond the ledger evidence (E454–E465, ADJ-X7-3).
 
 ### 25.4 Types, policies and interfaces
@@ -824,6 +839,7 @@
 water, haul, outlet and sustaining work attached. Require the same horizon, service and closure basis
 across projects. When systems are demonstrably repeatable and the service is comparable, an approved
-replacement-cycle or equivalent annual comparison may level unequal lives. Unequal horizons, unpermitted rock
-or omitted closure costs can invert project rankings (ADJ-X7-6, IW-15).
+replacement-cycle or equivalent annual comparison may level unequal lives.
+
+**Why.** Unequal horizons, unpermitted rock or omitted closure costs can invert project rankings (ADJ-X7-6, IW-15).
 
 **ADR-CAP-02 — Buy evidence and rights as staged options.** Use parcel/phase evidence and apply only current
@@ -831,6 +847,8 @@
 evidence becomes available. Carry abandonment, denied approval, delay, challenge, lapse, and catch-up or
 external bridge supply as dated possibilities. Support any probability or duration estimate with a matched
-cohort and prior registration. Unknown approval and timing stay bounded or scenario-labelled. This avoids
-funding a volume projection that assumes the grant it is intended to investigate (IW-15, ADJ-X8-4).
+cohort and prior registration. Unknown approval and timing stay bounded or scenario-labelled.
+
+**Why.** Staging the spend prevents a volume projection from assuming the grant the work is meant to investigate
+(IW-15, ADJ-X8-4).
 
 **ADR-CAP-03 — Rebuild the retained business under each remedy.** Model product/use-qualified delivered
@@ -839,7 +857,8 @@
 Price only verified retained external synergies with cost to achieve and the relevant leakage, delay and
 capacity constraints. Link purchase accounting separately. Keep §21 lineage, bid-tab and competitor wall
-controls across diligence and derivatives, because divesting a quarry or rail yard changes feasible network
-capacity, haul cost and retained liabilities in ways subtracting headline target EBITDA misses (IW-05,
-P04 C01–C04, ADJ-P-8).
+controls across diligence and derivatives.
+
+**Why.** Divesting a quarry or rail yard changes feasible capacity, haul costs and retained liabilities beyond the
+transferred operation's EBITDA (IW-05, P04 C01–C04, ADJ-P-8).
 
 ### 26.4 Types and interfaces
@@ -1050,6 +1069,8 @@
 The card binds observable information, nonempty compatible cases, paired alternatives, explicit
 constraints and a signed evidence horizon. When a choice flips, show the smallest supported change,
-its units, and the evidence needed to observe it. This keeps an uncertain decision reviewable even
-when an expected value is unavailable (ADJ-P-4, ADJ-X3-2, ADJ-X7-6).
+its units, and the evidence needed to observe it.
+
+**Why.** Evidence that could reverse the choice keeps the decision reviewable even when expected value is unavailable
+(ADJ-P-4, ADJ-X3-2, ADJ-X7-6).
 
 **ADR-DEC-02 — Accept a plan revision through the authority chain.** The `PlanOfRecord` is the signed,
@@ -1057,5 +1078,7 @@
 limits, exceptions and fallback. It links the evidence and accountable reviewer, and its version
 is bound into the §33 mandate and action basis. Only the company cell can admit modeled effects
-and committed exposures. This preserves operational continuity across plan edits and revocation.
+and committed exposures.
+
+**Why.** One effective plan revision carries outstanding commitments through a plan edit or mandate revocation.
 
 **ADR-DEC-03 — Qualify each desk and then the integrated company.** FA-4 couples plant, commercial,
@@ -1063,7 +1086,8 @@
 Concurrent outcomes share the same opening state, resources and effective cutoff. The consolidated
 cash proof and terminal-mark gate are independent of the delegation proof. A reproducible workbench case
-can teach a company decision while Franchise scoring remains held, because independent desk budgets
-double-spend shared capacity and unproved terminal marks can dominate multi-year company scores (§§25,
-32–33, ADJ-X3-5).
+can teach a company decision while Franchise scoring remains held.
+
+**Why.** Independently funded desks can double-spend shared capacity, and an unproved terminal mark can dominate the
+multi-year score (§§25, 32–33, ADJ-X3-5).
 
 ### 27.4 Shared types and comparison
````


### R3-cod_1-02 — Keep stale reads and uncertain sends on their own recovery paths

SA-09 and SA-11 already pass their required cuts. `P3C.md:653–660,1199` covers stale reads but does not say which hint to show if the caller already attempted an effect. §33.5/§33.7 distinguishes a definite pre-send staleness from an unresolved same-occurrence Sim effect, and §39.6 keeps an unresolved FA send on its original slot. A newer cut cannot establish non-effect. Separately `P3C.md:953` gives the same `capital compare` invocation for an unchanged missing horizon; use its scoped evidence reader before asking the agent to compare again. Existing homes already define each argv below.

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -653,6 +653,7 @@
 | FQUARRY-REF-302 (§33) | 6 | Cut stale | `fquarry acct close --period <period> --as-of <cut> --explain` |
 
-For 438, bind the authorized cut under examination. For 302, resolve a fresh permitted cut against the
-current state before generating the remedy. Keep the stale preparation in the history.
+For 438, bind the authorized cut under examination. For definite pre-send staleness under 302, resolve a fresh
+permitted cut before generating the close remedy. Keep the stale preparation in the history. A possibly sent FA
+intent uses the same-slot recovery below.
 
 The §39 integration block translates FA errors and carries the upstream code. Its FQUARRY-REF-508 exit 9
@@ -951,10 +952,11 @@
 | Code | Exit | Trigger | Scoped next command |
 |---|---:|---|---|
-| FQUARRY-REF-440 | 4 | Common horizon/scope missing | `fquarry capital compare --set <ref> --as-of <cut> --explain` |
+| FQUARRY-REF-440 | 4 | Common horizon/scope missing | `fquarry capital explain --case <ref>` when visible |
 | FQUARRY-REF-111 (§14) | 3 | Reserve-summary guard failed | `fquarry deposit check-sk1300 --snapshot <ref>` |
 | FQUARRY-REF-305 (§33) | 7 | Permit, transfer or remedy unresolved | `fquarry obligation explain --case <ref>` |
 | FQUARRY-REF-701 (§21) | 7 | Non-public competitor material | `fquarry robot-docs refusal FQUARRY-REF-701` |
 
-When the comparison reference or evidence cut is withheld, offer `fquarry robot-docs verb capital compare`.
+Bind the case to the visible missing premise. When the case is withheld or no case resolves, offer
+`fquarry robot-docs verb capital compare`. Offer a fresh comparison only after its scoped inputs change.
 
 ### 26.7 Verbs and agent view
@@ -1200,4 +1202,8 @@
 | FQUARRY-REF-303 (§33) | 7 | Mandate or signatory unavailable | `fquarry desk brief --as-of <cut>` |
 | FQUARRY-REF-304 (§33) | 6 | Competing resource/exposure limit | `fquarry plan check --ref <ref>` |
+
+For 302, the plan-check remedy applies to a stale read or definite pre-effect preparation. If an action may have
+been committed, offer `fquarry action status --occurrence <id>` for the original authorized occurrence first and
+preserve exit 9 while its status is unknown (§33.5/§33.7).
 
 For a twin case, bind the original authorized comparison selectors (§31.7) and return the matching readout.
````


### R3-cod_1-03 — Preserve the scope of a narrowed exit in downstream stages

The milestone, treatment and WP/bead match for all 19 P3C-owned or explicitly paired rows in P8 §45.3. The current register is stricter than P3C on four failure boundaries. M2 GATE-AUTH-05 allows narrower fixtures/Replay only for a connector-only shortfall. The M2 DecisionCard exit allows descriptive views only for decision-evidence shortfall, including a descriptive-only M1 prerequisite, and an envelope, effect or scope failure moves the date. M4 GATE-AUTH-06 allows narrowing only on company-only coverage shortfall. Authority, integrity and reconciliation breaches move the date even when a desk has passed. M1 GATE-FA-01 withholds fold promotion without exact-cent parity. Apply these exact branches in the home, name KILL-LOGI-FIRM on the separate M2 FA-2 capability, and retain the independent M4 FA book and pricing/efficiency capability verdicts (P8 §§45.1, 45.3, P3B §22.8, P6A §39.7, ADJ-R1-2/3).

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -207,5 +207,5 @@
 **TARGET (GATE-AUTH-03, M1 exit `WP-28 / BD-049`; M3 exit `WP-25 / BD-046`; kill `KILL-AUTH-3`).**
 WP-28 / BD-049 run the minimum synthetic obligation pack through the normal §33 release reducer at M1.
-Both exits need independent `GateVerdict::Pass`. Failure invokes containment and moves the date (§45.1).
+Both exits need independent `GateVerdict::Pass`. Failure invokes KILL-AUTH-3 and is `date moves` (§45.1).
 The signed wedge (WP-17 / BD-041) uses the qualified M1 pack.
 Use the existing core authority, ledger, runtime and gym packages. Require one lawful opening and one
@@ -404,6 +404,6 @@
    closed roster. Require identical unresolved support and zero adjustment before authorized resolution.
    Replay must agree at the original, disputed and resolved cuts.
-A write or visibility breach moves the M2 exit date. Other stage failures admit only the §45.3
-`narrow:` fixtures/Replay scope, with its own independent receipt and the failed verdict on record.
+An isolation or mandatory fixture failure is `date moves` for the M2 exit. Only a connector-only shortfall can
+admit `narrow:` fixtures/Replay under §45.3, with an independent receipt and the failed verdict retained.
 
 **TARGET (GATE-AUTH-05 stage 3, M2–M3 capability `WP-26 / BD-046`; kill `KILL-FIELD-1`).** The MVC-2 physical
@@ -678,5 +678,5 @@
 **TARGET (GATE-ACCT-01, M0 exit `WP-10 / BD-021`, verifier `GateVerdict::Pass`; ADJ-R1-2/3).** Require 15/15
 arithmetic cases using R4 §3.10, B8 §3.4 and `planning/brenner/deliverables/scripts/b8_money_checks.py`,
-corrected by ADJ-X7-3/4/9. Failure moves the date (§45.3). Register:
+corrected by ADJ-X7-3/4/9. The exit's failure treatment is `date moves` (§45.3). Register:
 
 | Case | Known answer or source of computation |
@@ -738,10 +738,12 @@
 while that entry's status is unknown. A separately owed carrier AP item remains eligible.
 
-The M0 and M1 exits need independent `GateVerdict::Pass`. The `narrow:` scope under KILL-FA-BRIDGE is
-signed workpapers at M0 and the in-gym fold at M1, with `NotBookedInFA` and independently verified fallback
-receipts. Preserve the failed stage verdicts (§45.1, ADJ-R1-2/3).
-
-The M4 capability (`WP-27 / BD-047`) admits the FA book after the pin, spike, two held closes and release
-receipts, paired with the M4 `GATE-VERIFY-03` capability on the pinned build. Each requires independent
+The M0 and M1 exits need independent `GateVerdict::Pass`. Use `narrow:` signed `NotBookedInFA` workpapers at M0.
+At M1 withhold failed FA routes and retain independently proved `NotBookedInFA` scope. Hold fold promotion when
+exact-cent parity is unproved. Require an independent fallback receipt and preserve the failed stage verdicts
+under KILL-FA-BRIDGE (§45.1, §45.3, ADJ-R1-2/3).
+
+The M4 capability (`WP-27 / BD-047`) admits the FA book after separately qualifying the pin, spike, two held closes
+and release receipts, paired with the M4 `GATE-VERIFY-03` capability on the pinned build. Earlier narrowed M0 or M1
+receipts carry only their own scope (§39.7). Each requires independent
 `GateVerdict::Pass`. KILL-PROG-FA withholds FA book status and keeps signed workpapers and `NotBookedInFA`.
 
@@ -760,5 +762,6 @@
 the internal transfer, and one $200 carrier cash payment at settlement. Compare $15/st and $25/st transfer
 prices, including replay at receipt and settlement and exact retry. The Sim fold uses `NotBookedInFA`
-independently of WP-26 and M4 book admission.
+independently of WP-26 and M4 book admission. On failure apply KILL-LOGI-FIRM to the affected FA-2 capability;
+its independently verified fallback keeps only the qualified scope (§22.8, §45.3).
 
 Apply **KILL-FA-BRIDGE (§39, BET-8).** An unexplained duplicate, broken SoD, mismatched receipt or unsupported
@@ -973,5 +976,5 @@
 
 **TARGET (GATE-CAP-01, M0 exit `WP-10 / BD-021`, verifier `GateVerdict::Pass`).** Freeze the E020 quarry known
-answer and the capex mutation. Failure moves the date (§45.3).
+answer and the capex mutation. The exit's failure treatment is `date moves` (§45.3).
 The synthetic fixture uses 2 Mst/yr for years 1–10, initial cash price $22/st, operating $12/st, annual growth of 2%
 and 2.5% respectively, $2M/yr sustaining spend and no explicit taxes or working-capital flow.
@@ -984,5 +987,5 @@
 (X7 §2.4, ADJ-X7-6).
 
-**TARGET (GATE-CAP-02, M4 exit `WP-27 / BD-047`, verifier `GateVerdict::Pass`).** Failure moves the date (§45.3).
+**TARGET (GATE-CAP-02, M4 exit `WP-27 / BD-047`, verifier `GateVerdict::Pass`; `date moves` on failure, §45.3).**
 Freeze seven mutation classes for day zero, year slip, lost right, denied permit, reserve exclusion, remedy
 and closure. Require 7/7 expected cash/scope dispositions and zero
@@ -1243,9 +1246,10 @@
 through the ordinary authorized `fquarry-decide` service. Require 10/10 permitted views to match the held
 classifications, evidence costs, cuts, flip witnesses and fallbacks, with zero scope escapes across worlds or
-grants and independent `GateVerdict::Pass`. Bind the M1 `GATE-DEC-01` verdict and its applicable scope receipt.
-WP-22 owns the separate MCP route exit. A scope escape moves the date. For other service failures require
-an independent `narrow:` descriptive projection receipt and preserve the stage verdict (§45.1).
-
-**TARGET (GATE-AUTH-06, M4 exit `WP-27 / BD-047`, verifier `GateVerdict::Pass`; `narrow:` proved desk tier).**
+grants and independent `GateVerdict::Pass`. Full card service requires the full M1 `GATE-DEC-01` qualification.
+A narrowed M1 receipt supports only the descriptive scope at M2. WP-22 owns the separate MCP route exit.
+An envelope, effect or scope failure is `date moves`. Only a decision-evidence shortfall permits an independent
+`narrow:` descriptive projection receipt, with the original verdicts retained (§45.1).
+
+**TARGET (GATE-AUTH-06, M4 exit `WP-27 / BD-047`, verifier `GateVerdict::Pass`).**
 Freeze a sealed company with CEO, region, plant, sales, dispatch, controller and compliance decisions on
 §32 clocks. Test a joint stock/slot conflict and a missing
@@ -1264,5 +1268,6 @@
 Roll up the independently qualified cash and service terms only after hard limits pass (§§32–33). Any admitted
 company or Franchise pricing or efficiency route additionally passes M4 capability `GATE-GYM-03` (`WP-27 /
-BD-047`, 0/59 per applicable exploit including `PX-AGG-21` with matched controls; §45.3).
+BD-047`, 0/59 per applicable exploit including `PX-AGG-21` with matched controls; §45.3). A failed capability
+withholds that route's promotion and keeps the separate company exit verdict.
 
 **DESIGN (company trace).** A regional allocation under a signed plan covers a qualified quarry lot, a
@@ -1280,7 +1285,8 @@
 in DecisionCard mode. Use the registered absolute USD threshold for unstable denominators.
 Treat a disallowed mark as `MarkIndeterminate`, preserve observed policy and separated desk evidence,
-and defer company skill promotion. A GATE-AUTH-06 failure withholds the integrated company scope. The proved
-desk tier can close only the narrowed scope with its own independent receipt and the failed verdict on
-record (§45.1). A book-admission failure retains `NotBookedInFA` and signed workpapers (KILL-PROG-FA).
+and defer company skill promotion. For GATE-AUTH-06, an authority, integrity or reconciliation breach is
+`date moves`. Only a company-only coverage shortfall permits `narrow:` independently verified desk tier, with
+the failed verdict on record (§45.1). A book-admission failure retains signed `NotBookedInFA` workpapers
+(KILL-PROG-FA).
 
 ### 27.9 OPEN
````


### R3-cod_1-04 — Prove cent-quantized ARO settlement in addition to exact layers

KAT-AGG-08 is described as exact ARO layers and settlement. The B8 fixture checks an exact liability schedule, while a fold that applies annual cent rounding to the prior posted balance lands at $5,000,000.01 against a $5,000,000 settlement. Repeating a rounded depreciation charge leaves $0.03 of the initial asset balance. I independently reproduced both X7 §2.2 results. Add a book control with an explicit synthetic cent policy. The difference of successive rounded cumulative balances emits a traceable cent schedule that settles both balances on the unmodified subcase. Do not count a plug as cash, or use the diagnostic as an accounting policy for a real book.

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -556,6 +556,7 @@
   stripping, impairment and ARO needs controller approval (E476–E481, E494, B8 §3.5).
 - **Closure.** Store the obligating event, dates, real cash schedule and ARO layers with the approved rate,
-  asset cost, accretion, revisions and receipts. Bond collateral is a separate cash/exposure view and
-  agency release requires §23 evidence. Keep outstanding closure cash in continuation exactly once.
+  asset cost, accretion, revisions and receipts. Keep exact layer schedules and reconcile posted cents under
+  the approved period rounding policy. Trace remainders to the originating layer and schedule. Bond collateral
+  is separate cash/exposure and agency release requires §23 evidence. Keep closure cash in continuation once.
 - **Consolidation.** Match entities, AR/AP and transfer pairs on gross cash, lot ancestry and cutoff. Handle
   older layers, returns and partial disposition across periods. At M2 (`WP-21`, §22), the pure-Rust Sim fold
@@ -689,5 +690,5 @@
 | KAT-AGG-06 | Prospective depletion; distinct produced and sold schedules. B8 §3.4. |
 | KAT-AGG-07 | Usage, royalty, cap, cost floor and transport. B8 §3.4; E457–E460. |
-| KAT-AGG-08 | Exact ARO layers and settlement. B8 §3.4. |
+| KAT-AGG-08 | Exact ARO layers and posted-cent settlement. B8 §3.4, X7 §2.2. |
 | KAT-AGG-09 | Minimum royalty and eligible recoupment. B8 §3.4. |
 | KAT-AGG-10 | Rebate threshold and provision reversal. B8 §3.4. |
@@ -711,4 +712,10 @@
 order of later events, replay the same lot and require zero additional liability. Hold an unknown
 road-use or county-election predicate.
+
+For the KAT-AGG-08 no-revision control, a $5M obligation discounted at 6% over 20 years opens at $1,559,023.63.
+Rounding accretion annually on the prior posted balance gives $5,000,000.01 at settlement. Posting the same
+rounded asset charge of $77,951.18 each year leaves $0.03. Retain both as negative controls. In the synthetic
+positive, post differences of successive rounded cumulative schedule amounts. Assert $5M liability before
+payment, zero liability after payment and zero net asset after the final charge (X7 §2.2).
 
 For KAT-AGG-04, the synthetic 49,560 st survey minus 50,500 st book close gives −940 st.
````


### R3-cod_1-05 — Use a shared tonnage witness across jointly rounded numerators

§25.1 and §25.4 say to carry intervals at each stated scope, but KAT-AGG-14's cited B8 calculation holds the dollar numerators fixed. X7's recomputation yields approximately 226.763703–226.781457 million reported tons on that diagnostic and 226.761428–226.785872 with both displayed amount and ratio rounding. A common 226.784 million tons with the displayed first two amounts and cash gross profit of $2,568.34M rounds to all printed values. With the printed cash numerator fixed it fails. 226.800 million fails even under permitted dollar rounding. Use both witnesses for the deployed arithmetic target and keep endpoint ties under the declared policy.

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -695,5 +695,5 @@
 | KAT-AGG-12 | Outlet-constrained excess stockpile with declared reserve parameter. B8 §3.4. |
 | KAT-AGG-13 | PPA with DTL and conditional ARO DTA. B8 §3.4; E486. |
-| KAT-AGG-14 | Issuer rounding interval on defined metric support. B8 §3.4; E471. |
+| KAT-AGG-14 | Joint issuer rounding on defined metric support. B8 §3.4; X7 arithmetic probe; E471. |
 | KAT-AGG-15 | Distinguish measured extraction, ordinary MN removal/sale and qualifying stockpile use. B8 §3.4. |
 
@@ -720,4 +720,10 @@
 Accept zero unexplained cents and zero unsupported unit coercions; fixtures carry their stated
 hypothetical periods and bases.
+
+For KAT-AGG-14 require one compatible tonnage across all three issuer measures. Intersect the tonnage display
+interval with each positive ratio band `[(N−ε)/(p+δ), (N+ε)/(p−δ)]`, respecting rounding endpoint rules. At
+±$0.05M and ±$0.005 per reported ton, the joint interval is approximately 226.761428–226.785872 million tons.
+Accept 226.784 with $2,568.34M cash gross profit and the other two printed numerators. Reject 226.800 even with
+numerator rounding. Keep the fixed-printed-amount calculation as a diagnostic (E471, X7 arithmetic probe).
 
 **TARGET (GATE-FA-01, M0 exit `WP-10 / BD-016`; M1 exit `WP-18 / BD-042`; M4 capability `WP-27 / BD-047`).**
````


### R3-cod_1-06 — Qualify Minnesota’s extraction boundary and actual county imposition

The ordinary removal trigger needs the statute's extraction-site scope. Under §298.75 subd. 1(d), the footprint includes contiguous operator stockpiling property. A move out of the pit and into that contiguous stockpile should not fire the ordinary removal tax before a sale or exit, even if a telemetry device labels the pit as its own site. Subd. 2(a) can also leave a low-volume county without an applicable imposition after its board's determination. Keep the qualifying stockpile branch that R1 settled, add the operator-specific footprint and actual county rule, and mutate the control without changing the 100-ton basis. [Minn. Stat. §298.75, subds. 1(d) and 2(a)](https://www.revisor.mn.gov/statutes/cite/298.75)

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -584,7 +584,9 @@
 quantity and trigger at the first of removal from the extraction site or sale. For the qualifying
 in-state stockpile branch without public-road movement, use the first of stockpile sale, removal
-or use. Bind county election, taxpayer, original measured lot lineage, quantity basis and triggering
-event. Record taxable slices once, including after later movement, split or sale. Hold unresolved
-earliest-event evidence. Importer and direct multimodal apportionment have separate legal predicates
+or use. For the ordinary trigger, the extraction-site footprint includes the pit, quarry or deposit and its
+contiguous property used by the operator for stockpiling (§298.75 subd. 1(d)). Bind actual county imposition,
+including any applicable low-volume decision, plus the taxpayer, original measured lot, quantity basis and trigger.
+Record taxable slices once through later movement, split or sale. Hold unresolved earliest-event evidence.
+Importer and direct multimodal apportionment have separate legal predicates
 and stay OPEN until independently qualified. Keep Ohio severance on its applicable class and effective
 basis (E489–E490, ADJ-X7-3). Freeze state rules and rates again before production pack admission.
@@ -708,7 +710,8 @@
 electing county at $0.15/ton. In the ordinary branch, extraction produces zero tax and the earlier
 qualifying removal or sale produces $15 once. In the stockpile branch, the qualifying private move
-into storage produces zero tax and first use from the stockpile produces $15 once. Reverse the
-order of later events, replay the same lot and require zero additional liability. Hold an unknown
-road-use or county-election predicate.
+into storage produces zero tax and first use from the stockpile produces $15 once. In an ordinary control, move
+the lot from the pit to the operator's contiguous stockpiling footprint and require zero removal tax. Then sell
+it or remove it beyond that footprint for $15 once. Reverse later events and replay for zero additional liability.
+Hold an unknown road-use or county-imposition predicate. A documented lack of imposition yields zero on this basis.
 
 For KAT-AGG-04, the synthetic 49,560 st survey minus 50,500 st book close gives −940 st.
````


### R3-cod_1-07 — Compute summary inclusion on registrant-attributable amounts

The R2 fix correctly uses separate measured-and-indicated resource and reserve denominators. §229.1303(b)(3)(ii)–(iii) also requires resources exclusive of reserves and a common registrant-attributable interest basis for both numerators and denominators. A mixed-interest property with 10 of 100 gross units can have 5 of 95 attributable units, roughly 5.26%. The gross resource comparison would give the wrong resource result at the 10% boundary. A separate 9/90 attributable reserve case still reaches the reserve threshold exactly. P3A §14.5 should reference the same ownership and exclusion predicates when its owner next edits the guard. [17 CFR §229.1303](https://www.ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.1300/section-229.1303)

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -890,6 +890,8 @@
 summary materiality check (`§229.1303(b)(3)`) to the same registrant, fiscal year-end and qualified-person
 summary. Include a property at 10% or more of either the combined measured-and-indicated resources or the
-combined reserves, using separate registrant-level denominators. A site-only snapshot without the registrant
-perimeter leaves summary materiality unknown (§14.5). Apply the material-property qualified-person technical
+combined reserves, using separate registrant-level denominators. Compute both tests on amounts attributable to
+that registrant's interest, with resources exclusive of reserves (§229.1303(b)(3)(ii)–(iii)). A site-only snapshot
+or missing interest basis leaves summary materiality unknown (§14.5).
+Apply the material-property qualified-person technical
 report requirement for initial disclosure or material change under its own exceptions. Support published,
 QP-reviewed and scenario assumptions with their own authority (E487–E488, E665–E668, E778).
@@ -991,4 +993,7 @@
 case. Require 2/2 agreement with the documented asset bundles and required dependencies. Verify
 synthetic or independently evidenced operating permissions and service in a separate control.
+In the reserve-exclusion mutation, give a property 10 of 100 gross resource tons and a 50% attributable interest;
+the other 90 tons are fully attributable, giving 5/95. In the separate reserve test, use 9 of 90 attributable
+reserve tons. Require inclusion through the reserve threshold only, with each denominator witnessed.
 In a synthetic cutover, the retained firm collects a $60 pre-transfer receivable and pays $25 for a
 surviving closure duty after transfer. An additional $100 from a transferee's post-transfer shipment
````


### R3-cod_1-08 — Carry the authoritative transition key into posting

The new §17.4 `CustodyTransferEvent` has both `DomainEffectKey` and `EffectTransitionKey` (`P3A.md:885–886,931–936`), consistent with §33.5 and the P3A integration handoff. P3C's effect-only field and generic ‘original economic event’ key leave two admissible partial deliveries liable to collide, or permit the same partial to be posted twice via two different routes. Derive a canonical book effect from the authoritative transition, entity and recognition purpose, preserving the parent business effect for exposure and obligation lineage. Keep the §39 fenced unique index and linked reversal rule. A 35/25 split of one 60-st release makes the expected two recognition effects and one retry unambiguous.

````diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -504,4 +504,5 @@
 struct EconomicEvent {
     effect_key: DomainEffectKey,
+    transition_key: EffectTransitionKey,
     occurrence: OccurrenceId,
     entity: EntityId,
@@ -608,10 +609,13 @@
 receipt, justified inapplicability or explicit blocker. Preserve unknown or unmatched cells.
 
-**DESIGN.** Use §39's FMT-FAINTENT-1 and subprocess contract. Derive the canonical `DomainEffectKey` from
-the original economic event, legal entity and recognition purpose. Receivable and carrier payable recognition
-have distinct keys backed by their source effects. Under the book-writer fence, reserve the entire slot roster
-by `(BookId, BranchId, DomainEffectKey)` in one durable transition before `Sent`. Route, period, family,
-generation and partition locate the slot. Each reserved key binds its admitted slot, allocation, amounts and
-disposition across those changes.
+**DESIGN.** Use §39's FMT-FAINTENT-1 and subprocess contract. Preserve the admitted §33 transition and its parent
+business effect. For custody, copy the `CustodyTransferEvent` transition from §17. Derive the book-effect
+`DomainEffectKey` from that authoritative transition, legal entity and recognition purpose. For noncustody
+recognition use the admitted source transition with the same rule. Bind invoice, ticket and other aliases to the
+same recognition trigger before deriving a key. Receivable and carrier payable purposes have distinct keys.
+Under the book-writer fence, reserve the entire roster by `(BookId, BranchId, DomainEffectKey)`
+in one durable transition before `Sent`. Native and summary routes derive the same key for the same recognition.
+Route, period, family, generation and partition only locate the slot. Each reserved key retains its slot,
+allocation, amounts and disposition across those changes.
 
 The `PostSlot` freezes book/branch, owner/site/family/period/generation/part, effect roster, original
@@ -624,12 +628,15 @@
 Reconcile `Unknown` against the same slot. A grant rotation uses read-side lookup and effect/entry
 verification, with unresolved outcomes staying unknown. Retry the exact plan only under the same admitted
-capability and recovery protocol. Corrections use explicit linked reversal/supersession, with a new
-generation once the predecessor's effect is known (ADJ-X7-1).
+capability and recovery protocol. A correction after verified commit names its predecessor and distinct admitted
+reversal or replacement effects. A verified non-effect can permit a reviewed linked replacement under §39.4/§39.5
+(ADJ-X7-1).
 
 ### 25.5 Invariants and guards
 
 - **INV-ACCT-1.** One posting identity has one original owner and one posted outcome per book/branch.
-  Exact recovery resolves to its own slot. A competing route or partition holds on any overlapping
-  pending, unknown or committed identity. After proved disposition, any correction joins the original
+  Exact recovery resolves to its own slot. Distinct authorized partials have distinct recognition effects and
+  retain one parent business effect. A competing route holds on any overlapping pending, unknown or committed
+  identity.
+  After proved disposition, any correction joins the original
   identity through reviewed reversal or supersession. Each posted outcome needs a matching verified
   FA receipt and source manifest item.
@@ -736,5 +743,7 @@
 source roster. Lose the acknowledgment for a native AR item, then move the cutoff and offer that item under
 a different summary part. Require zero second sends, one original entry after recovery and close blocked
-while that entry's status is unknown. A separately owed carrier AP item remains eligible.
+while that entry's status is unknown. A separately owed carrier AP item remains eligible. Also recognize two
+custody transitions of 35 and 25 dry st against one 60-st release. Require two AR recognition effects in all,
+with zero additional effects when the first transition is presented again in a summary slot.
 
 The M0 and M1 exits need independent `GateVerdict::Pass`. The `narrow:` scope under KILL-FA-BRIDGE is
````

## Checked and fine

Recomputed the obligation clock, field counts, all KAT arithmetic, FA feed bytes, transfer and cash cases, DCF,
regret, EVSI and cap race with `python3 -I -c`. The published FA byte cap and field whitelist match the pinned
source. Native conformance at that pin remains a target. Matched 19 stage tuples and checked 13 exit fallback
tags against the revised P8 register. The surface audit returned zero P3C findings on the workspace and the
patched copy. All eight proposed diffs passed dry checks individually and together.
[Numerical reproducer](/Volumes/SANDISK_SSD/tmp/franken_aggregates_review/cod_1/R3_P3C_numeric_checks.py) ·
[MSHA notification and deadline](https://www.ecfr.gov/current/title-30/section-50.10) ·
[CDTFA freight controls](https://cdtfa.ca.gov/lawguides/vol1/sutr/1628.html) ·
[EPA permit continuance](https://www.epa.gov/npdes/administrative-continuance-epas-2021-msgp) ·
[Arcosa closing filing](https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm)
