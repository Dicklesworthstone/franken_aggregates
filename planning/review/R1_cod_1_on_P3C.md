# Round 1 review of P3C by cod_1

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R1-cod_1-01 | P3C:§§23.8, 25.8, 26.8, 27.8 | seam | structural | Assign the M0/M1 fixtures and use one evidence-purchase gate. |
| R1-cod_1-02 | P3C:§23 | implementability | major | Give incident notification and workplace examinations explicit clocks and evidence. |
| R1-cod_1-03 | P3C:§24 | correctness | major | Prove coverage at both ends of the window and resolve correction chains deterministically. |
| R1-cod_1-04 | P3C:§25 | seam | structural | Reserve posting identity across routes, periods and parts before a worker can send. |
| R1-cod_1-05 | P3C:§25 | correctness | major | Execute Minnesota trigger branches and scope the California freight calculation. |
| R1-cod_1-06 | P3C:§26 | correctness | major | Distinguish a remedy's asset schedule from proof of operability and carry retained cash at cutover. |
| R1-cod_1-07 | P3C:§27 | correctness | major | Price evidence using policies feasible at the actual observation histories and dates. |
| R1-cod_1-08 | P3C:§27 | seam | structural | Install plan revisions and commit effects under the same company-cell fence. |
| R1-cod_1-09 | P3C:§§23.6, 24.6, 27.6–27.7 | ergonomics | minor | Use a single card reader and repairable, scoped refusal commands. |

## Changes

### R1-cod_1-01 — Put the obligation and evidence gates on their executable milestone paths

P5 §33.9 requires GATE-AUTH-03 at M1+, but §46 WP-25 first names obligation packs at M3. WP-17/BD-041 can otherwise pass the signed M1 trace without ever proving a lawful opening and a held alternative through the normal release reducer. The M1 coverage must use the existing core authority, ledger, runtime and gym packages. The M3 package adds the FA-3 water and full instrument packs.

P5 §32.9 and BD-040 already own a ten-card M1 pilot with three ambiguous cases resolved. P3C and GEN_registers currently assign the same criterion to GATE-DEC-01, whose implementation WP-24 first starts in M2. One ten-card panel should have one verdict. Use GATE-GYM-06 for the pilot and GATE-DEC-01 for the normal M2 service projection against that frozen receipt. That also lets the verifier distinguish a passing kernel fixture from a broken or overbroad API.

For integration, attach GATE-AUTH-03 to WP-17 and BD-041, and require it in the evidence underlying BD-044. Keep WP-25 responsible for new packs. Cite GATE-ACCT-01 and GATE-CAP-01 in WP-10 and put the finance battery and DCF receipt on the BD-025 dependency path. BD-005/016 currently evidence the dual survey calculation and the FA interface respectively, leaving the rest of the finance battery and the DCF without an explicit bead owner. Attach the M2 GATE-DEC-01 to WP-24 and regenerate GEN_registers. These are assignments within the existing milestones and crate atlas.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -175,14 +175,17 @@
 
 ### 23.8 Gates and kills
 
-**TARGET (GATE-AUTH-03, M1 and on each added pack).** Require one lawful opening and one negative per
-admitted predicate/combinator. The frozen minimum is 8/8 held cases from §33. Add six adversarial cases
+**TARGET (GATE-AUTH-03, M1 and on each added pack).** WP-17 / BD-041 run the base synthetic obligation
+pack through the §33 reducer in the signed wedge. Use the existing core authority, ledger, runtime and
+gym packages. Require one lawful opening and one negative per admitted predicate/combinator.
+The frozen minimum is 8/8 held cases from §33. Add six adversarial cases
 for distinct limit types at one outfall, operator change under MSGP, process versus stormwater,
 portable relocation, late known-at correction and liability after sale. The operator-change stress
 uses a different instrument/coverage branch from the base changed-operator case. Require six of six
 expected outcomes and six of six paired unaffected controls. Assert exact independent replay of held
 scope, m³, acres and USD on the fixture's own bases. Exercise urgency, missing examination and required
 notification with the operator-owned clock and a profitable infeasible alternative.
+WP-25 repeats the qualifying controls for the added FA-3 water and instrument packs at M3.
 
 **KILL-AUTH-3 (§33).** A single false release freezes the affected pack. Fall back to held scope,
 instrument review and manual operator procedures. Reopen after a qualified current source cut and full
@@ -582,7 +585,7 @@
 
 ### 25.8 Gates and kills
 
-**TARGET (GATE-ACCT-01, M0).** Require 15/15 arithmetic cases using R4 §3.10, B8 §3.4 and
+**TARGET (GATE-ACCT-01, WP-10, M0).** Require 15/15 arithmetic cases using R4 §3.10, B8 §3.4 and
 `planning/brenner/deliverables/scripts/b8_money_checks.py`, corrected by ADJ-X7-3/4/9. Register:
 
 | Case | Known answer or source of computation |
@@ -827,7 +830,7 @@
 
 ### 26.8 Gates and kills
 
-**TARGET (GATE-CAP-01).** At M0 freeze the E020 quarry known answer and the capex mutation. The synthetic
+**TARGET (GATE-CAP-01, WP-10, M0).** Freeze the E020 quarry known answer and the capex mutation. The synthetic
 fixture uses 2 Mst/yr for years 1–10, initial cash price $22/st, operating $12/st, annual growth of 2%
 and 2.5% respectively, $2M/yr sustaining spend and no explicit taxes or working-capital flow.
 Subtract $10M at year zero and $8M closure in year 10. On end-year cash at 10%,
@@ -1046,13 +1049,17 @@
 
 ### 27.8 Gates and kills
 
-**TARGET (GATE-DEC-01, M1 evidence pilot).** Register ten material cards, with ambiguous and robust strata.
-Blind independent review to outcomes. Include an observationally equivalent rank-reversing witness
-and a robust positive. Ask a lawful evidence question with actual cost and lag. Require at least
-three initially ambiguous cards resolved after an admitted evidence step. Report the ambiguous
-denominator and the robust controls separately. Require zero omitted in-scope counterexamples
-above the frozen materiality threshold. An already-robust case is a control and counts zero toward
-the three resolutions (B3 §6.9, ADJ-X3-2). Failed scope stays descriptive with a constrained fallback.
+**TARGET (GATE-GYM-06, M1, §32.9).** WP-16 / BD-040 own the ten-card evidence pilot. Freeze ambiguous
+and robust strata with blind independent review, an observationally equivalent rank-reversing witness
+and a robust positive. Require at least three initially ambiguous cards resolved after a lawful evidence
+step with actual cost and lag, and zero omitted in-scope counterexamples above registered materiality.
+Publish the ambiguous denominator and robust controls separately (B3 §6.9, ADJ-X3-2).
+
+**TARGET (GATE-DEC-01, WP-24, M2).** Replay the ten frozen pilot inputs through the normal DecisionCard
+service and require 10/10 permitted views to match the pilot's classifications, evidence costs, cuts,
+flip witnesses and fallbacks. Require zero scope escapes when looking up a card across worlds or grants.
+Use the original GATE-GYM-06 receipt for resolution counts. Failed scope stays descriptive with the
+constrained fallback.
 
 **TARGET (GATE-AUTH-06 and FA-4, M4).** Freeze a sealed company with CEO, region, plant, sales, dispatch,
 controller and compliance decisions on §32 clocks. Test a joint stock/slot conflict and a missing
@@ -1175,7 +1182,7 @@
 INV-DEC-3 | Close every expected opportunity and carry all exposures | §27.5
 G-DEC-1 | Require observable inputs and bounded comparable cases | §27.5
 G-DEC-2 | Revalidate signatories, deadlines and joint exposure at effect admission | §27.5
-GATE-DEC-01 | Stratified evidence pilot resolving at least three ambiguous cards | §27.8
+GATE-DEC-01 | Replay and scope checks for the DecisionCard service using the frozen gym pilot | §27.8
 OPEN-DEC-1 | Register materiality and evidence test support or stay descriptive | §27.9
 OPEN-DEC-2 | Require company authority, cash and mark proof | §27.9
 ```
```

### R1-cod_1-02 — Separate the operator’s duty clock from evidence arrival

§23.1 has the correct legal timing, but §23.4 persists a generic optional due time and a triggering occurrence. That leaves §33's reducer without a durable distinction between the time the operator knew or should have known, when material arrived in a connector, and when a response occurred. It also leaves work-start and examination ordering under-specified for simultaneous timestamps. The legal check and the evidence ingestion check need their own clocks, especially in Replay. The operator must contact MSHA without delay on a covered accident, within 15 minutes of actual or constructive knowledge. A competent person examines the particular workplace before miners begin work there each shift. [30 CFR §50.10](https://www.ecfr.gov/current/title-30/section-50.10) · [30 CFR §50.2](https://www.ecfr.gov/current/title-30/section-50.2) · [30 CFR §56.18002](https://www.ecfr.gov/current/title-30/section-56.18002)

A synthetic covered accident known at 08:02 gives an 08:17 outside limit. Importing the evidence at 08:20 leaves that limit at 08:17. If the response is unobserved, the view can report that the limit passed and response evidence is missing. A later filing or call record needs its own event time and first availability. The previous as-of view stays pinned. Similarly, equal displayed timestamps cannot prove that an examination preceded work. Use these deterministic controls inside GATE-AUTH-03 with a positive for an unaffected workplace. The system still routes real duties to the operator.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -15,7 +15,7 @@
 subject to the rule's exception, and examination records are operator responsibilities. The operator's
 covered-accident notification deadline runs from actual or constructive knowledge, with an outside limit
 of 15 minutes under the specified triggers. Determine the trigger using the regulatory accident definition
-(P04 C11). [30 CFR Part 56](https://www.ecfr.gov/current/title-30/chapter-I/subchapter-K/part-56),
+(P04 C11). [30 CFR §56.18002](https://www.ecfr.gov/current/title-30/section-56.18002),
 [30 CFR §50.10](https://www.ecfr.gov/current/title-30/section-50.10),
 [30 CFR §50.2](https://www.ecfr.gov/current/title-30/section-50.2), accessed 2026-11-28.
 
@@ -130,6 +130,17 @@
 
 Assessment history includes first availability, recording time, timezone, triggering occurrence,
 superseding revision, reason and reviewer evidence. The case lifecycle and effect receipt stay with §33.
+
+**DESIGN (duty clocks).** Each notification case binds the covered-accident classification, operator
+knowledge time or interval, its evidence, the immediate duty, the derived outside limit and observed
+response time/evidence. Keep all of these distinct from the field arrival and recording clocks.
+The immediate duty is urgent as soon as its trigger is known. Where knowledge time or response is
+unproved, expose that gap to the accountable role and preserve the duty. Each examination binds
+workplace, shift, designated examiner, completion time and first work-start occurrence. Require
+proved exam-before-work ordering at the affected workplace even when displayed timestamps tie.
+Replay an old cut and a late-recorded trigger with identical event-time arithmetic where the
+evidence is present. Use receipt order or stronger evidence to resolve a clock tie. Missing ordering
+holds the affected modeled work. The operator owns live response in both cases.
 Preserve enforceable limits, benchmarks, sampling obligations and reporting conditions as distinct rows
 even at the same outfall, parameter and dates. Compare measurements only with compatible method, unit,
 statistic, point and period, preserving qualifiers and censoring. Process effluent and stormwater have
@@ -147,8 +158,10 @@
   or assurance. Preserve genuinely unaffected scope. Use §33 admission for a reservation or change.
 - **G-OBL-2.** Check compatible monitoring basis and current evidence before using the water result.
   Carry benchmarks and enforceable conditions independently. Enforcement discretion has zero authorization weight.
-- **G-OBL-3.** Urgent conditions identify the operator and time basis immediately. The product has no
-  dispatch, withdrawal, filing, certification, clearance or order-removal path into an actual operation.
+- **G-OBL-3.** Urgent conditions identify the operator, evidence gap and applicable duty clock
+  immediately. Require the GATE-AUTH-03 incident fixture to preserve the outside limit through late
+  import. The examination fixture exercises proved precedence, missing ordering and an unaffected
+  workplace. The operator handles live emergency response under its own procedure.
 
 ### 23.6 Refusals
 
```

### R1-cod_1-03 — Prove export boundaries and correction coverage

GATE-AUTH-05 tests an interior gap. A prefix such as {10,11} also appears gap-free when ticket 12 was omitted before export, and genuine zero-ticket shifts are indistinguishable from a dead connector if both sides determine completeness from received rows. §13.3 and §33.9 already require independent coverage, and §17 needs enough support to interpret a residual. Make the source-side close/control roster a concrete attestation. For tenant-filtered streams, globally allocated sequence numbers may skip by design, so an export's observed range alone is insufficient in either direction. Use safe disposition markers where rights allow, and keep the completeness conclusion scoped.

A correction fork can also give arrival-order-dependent accepted quantities. The patch defines when the receiving domain keeps its historical effect, when it holds a proposed adjustment, and how an authorized correction links to the prior observation. The two fixtures check terminal omission and a resolved fork in both delivery orders without collecting more private data or changing who owns custody. This implements ADJ-X8-3/5 and retains WP-26's tenant dependency.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -296,11 +296,18 @@
 }
 ```
 
-One measurement row belongs to one declared source grain. Repeated identical bytes under the same native
-key replay once. Conflicting versions without lineage quarantine that key/window. A legitimate correction
-links its predecessor and effective cut. It issues a compensating disposition through the receiving
-domain rules when that domain already consumed the prior observation. The watermark is the greatest seen
-point under the source contract. A gap can survive below it.
+One measurement row belongs to one declared source grain. The roster binds the expected streams, epoch,
+site/device/shift window and opening/closing controls obtained independently of the batch export.
+A source-side close counter or signed manifest can attest zero expected tickets. A filtered namespace
+needs authorized out-of-scope dispositions or its own independently closed roster. A source without
+a usable close control has coverage unknown at its edges. The received watermark tracks arrival only.
+
+Deduplicate identical bytes by source, native key and version across batches. Resolve the active row
+by approved correction lineage at the requested cut. Quarantine a conflicting same-version hash,
+orphan or competing successor until the issuer supplies an authorized resolution. Retain the last
+proved observation and its historical effects, and mark the affected current coverage disputed.
+When the prior row has already been consumed, send a predecessor-linked correction through the
+receiving domain's own admission and review. A replay never invents a new effect.
 
 ### 24.5 Invariants and guards
 
@@ -348,8 +355,12 @@
 
 1. Native sequences {10,12} leave exactly one gap, 11, despite a received watermark of 12. Admitting the
    authorized row for 11 with the correct epoch closes this gap at the new cut only (X8 §2).
+   Omit terminal 12 from {10,11,12} and require incomplete coverage despite a gap-free received prefix.
+   Compare an empty export with an independent zero-ticket close against an empty export with no close.
 2. A reissue/void chain, duplicate, reset, stale cut, incompatible unit and orphan correction each take
-   their expected path before private import. Replay must agree at both original and corrected cuts.
+   their expected path before private import. Deliver two competing successors in both orders.
+   Require identical unresolved support and zero adjustment until the authorized resolution arrives.
+   Replay must agree at the original, disputed and resolved cuts.
 3. The MVC-2 pilot requires named operator, scope and read-only grant, independently sourced exports,
    reconciliation at an overlapping site/device/time support and explicit unresolved residuals. Register
    coverage and baselines before inspecting any measured difference. Report denominators for exclusions.
```

### R1-cod_1-04 — Fence journal identity across route, cutoff and partition changes

§25.3 says one effect owns one posting mode, while P6A §39.4 sends under a PostSlotKey that includes site, family, period, generation and part. A slot-local writer and idempotency key reject duplicates within that slot. They still need a durable way to reject an overlapping new slot if a cutoff moves, a summary repartitions, or an operator reclassifies from native AR/AP to a summary route. Two balanced journals can each have a valid receipt and still represent one economic event twice. INV-LEDGER-2 and ADJ-P-5 protect the economic effect across retries, and ADJ-X7-1 preserves unknown status until the original disposition is proved.

Scope uniqueness to original economic event, legal entity, book/branch and economic recognition purpose. Product receivable and carrier payable can be separate supported effects arising from the same shipment. Native and summary versions of that same product receivable use the same key. Prepare must reserve the whole slot roster atomically against this index before any possible send. A receipt should attest the original allocation and amount, while a correction needs an explicit predecessor and a resolved outcome. Carry this key and reservation rule into §39.4 and §39.7's existing fixture path. This needs an index and receipt check in the existing ledger and bridge module.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -528,11 +528,18 @@
 inventory dollars and recognized outcomes with their source identities. Each cell has an authoritative
 receipt, justified inapplicability or explicit blocker. Preserve unknown or unmatched cells.
 
-**DESIGN.** Use §39's FMT-FAINTENT-1 and subprocess contract. The `PostSlot` freezes book/branch,
-owner/site/family/period/generation/part, effect roster, original grant tuple, exact reviewed intent and
-plan, and idempotency key before `Sent`. The qualified process is prepared → reviewed → planned →
-sent → committed or unknown, with definite refusal and quarantine recorded separately. Choose native
-AR/AP or one reviewed summary owner for each effect. Use native reviewed detail only inside measured caps
+**DESIGN.** Use §39's FMT-FAINTENT-1 and subprocess contract. For each book/branch, derive the posting
+identity from the original economic event, legal entity and economic recognition purpose. Distinct
+purposes such as receivable recognition and carrier payable recognition require their own source effects.
+Reserve all posting identities in the slot's roster atomically under the book-writer fence before
+`Sent`. Route, period, family and partition select the slot and leave the posting identity unchanged.
+Bind the originally admitted slot, allocation, amounts and disposition to the reserved identities.
+
+The `PostSlot` freezes book/branch, owner/site/family/period/generation/part, effect roster, original
+grant tuple, exact reviewed intent and plan, and idempotency key before `Sent`. The qualified process
+is prepared → reviewed → planned → sent → committed or unknown, with definite refusal and quarantine
+recorded separately. Choose native AR/AP or one reviewed summary owner for each effect.
+Use native reviewed detail only inside measured caps
 and admitted fields. Freeze canonical gross fold by account, unit, side and dimension, with ordered
 source root and exact amounts. Check binary, schema, registered exits, principal and receipt coordinate.
 Reconcile `Unknown` against the same slot. A grant rotation uses read-side lookup and effect/entry
@@ -542,8 +549,11 @@
 
 ### 25.5 Invariants and guards
 
-- **INV-ACCT-1.** One economic effect, one owner and one posted outcome per book coordinate. Each posted
-  outcome needs a matching verified FA receipt and a corresponding source manifest item.
+- **INV-ACCT-1.** One posting identity has one original owner and one posted outcome per book/branch.
+  Exact recovery resolves to its own slot. A competing route or partition holds on any overlapping
+  pending, unknown or committed identity. After proved disposition, any correction joins the original
+  identity through reviewed reversal or supersession. Each posted outcome needs a matching verified
+  FA receipt and source manifest item.
 - **INV-ACCT-2.** Changes of presentation or internal transfer price conserve consolidated external cash,
   lot quantity and actual external costs. Reconcile paired books and remaining inventory independently.
 - **INV-TAX-1.** Unit, situs, property, use, legal trigger and policy date travel with every tax amount.
@@ -620,7 +630,10 @@
 are diagnostics for the pin target. The intake buffer is 8,192 B at the source pin (ADJ R5, ADJ-X7-1/8).
 Measure actual encoded bytes as well as rows and applicable summary limits. M1 is a runtime-module
 subprocess spike with no operator, including exact recovery, duplicate balanced journal, and wrong
-receipt tests. Owned receipt-backed company status and the separate bridge crate unlock at M4.
+receipt tests. Lose the acknowledgment for a native AR item, then move the cutoff and offer that
+item under a different summary part. Require zero second sends, one original entry after recovery
+and close blocked while that entry's status is unknown. A separately owed carrier AP item remains
+eligible. Owned receipt-backed company status and the separate bridge crate unlock at M4.
 
 **TARGET (GATE-ACCT-02, M2–M3 conditional on tenant).** Hold out two distinct operator month-ends
 before fitting. Require 2/2 qualified tie-outs at zero unexplained external-cash and control dollars
```

### R1-cod_1-05 — Bind the tax calculation to the statutory trigger and invoice facts

Minn. Stat. §298.75 subd. 2(a) makes excavated quantity the ordinary operator basis but delays imposition until the earlier of removal from the extraction site or sale. For qualifying Minnesota stockpiles transported without a public road, the earliest sale, stockpile removal or use governs. The current four variants cannot express the latter branch used in the surrounding prose. A stockpile-to-use counterexample also catches code that assesses every custody move or assesses the first sale again after a taxable removal. The current source confirms the ordinary branch ADJ-X7-3 reserved for source authentication. County election, measurement and actual event evidence remain separate. [Minn. Stat. §298.75, subds. 1–3](https://www.revisor.mn.gov/statutes/cite/298.75)

The floored California X7 formula is valid for its fixture, where the stated freight equals the separately stated eligible charge and that component is included in invoice gross. It is insufficient as a general exclusion algorithm. The agency's example (c)(7) uses a $1,100 total, a $100 freight-equalization amount and a qualifying $200 separate actual freight statement, for a $900 tax measure. A blanket floor at the invoice product line of $1,000 misses the agency example. Validate the exact §1628 pathway and distinguish invoice gross, billed/equalized freight, qualifying separate statement and qualifying carrier cost. Rule (b) also requires the sale to precede transportation for its general exclusion; rule (c) has its own landfill facts. Preserve the adjudicated X7 fixture and add official positives and negative branches before any production pack claim. The B8 script alone passes its original values without checking either of these failure modes. [CDTFA Regulation 1628(a)–(c) and examples (c)(5)–(7)](https://cdtfa.ca.gov/lawguides/vol1/sutr/1628.html)

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -454,6 +454,7 @@
     AtTransportFromSite,
     AtSale,
     FirstOfTransportOrSale,
+    FirstOfStockpileSaleRemovalOrUse,
 }
 struct CloseCell {
     coordinate: BookCoordinate,
@@ -510,14 +511,22 @@
 [26 USC §613](https://uscode.house.gov/us/usc/119-118/t26/s613/) and
 [IRS Notice 2026-11](https://www.irs.gov/pub/irs-drop/n-26-11.pdf), accessed 2026-11-28.
 
-**FACT/DESIGN.** Minnesota's county-election production tax measures excavated quantity and has the
-first-of-transport-from-extraction-site or sale trigger for the ordinary operator branch. Apply the
-statute's separate stockpile-without-public-road, importer and transport-apportionment branches only
-when the site and transaction qualify. Keep Ohio severance on its applicable class and effective basis
-(E489–E490, ADJ-X7-3). Freeze state rules and rates again before production pack admission. Texas and
-California need distinct delivery facts and rounding. Test the California qualifying-cost branch as
-`product + max(0, freight_billed − qualifying_carrier_cost)`. Admission of that branch and its KAT
-requires an authenticated policy with carrier, separate statement, title, contract and situs predicates.
+**FACT/DESIGN.** Under Minnesota §298.75 subd. 2(a), measure the ordinary operator base on excavated
+quantity and trigger at the first of removal from the extraction site or sale. For the qualifying
+in-state stockpile branch without public-road movement, use the first of stockpile sale, removal
+or use. Bind county election, taxpayer, original measured lot lineage, quantity basis and triggering
+event. Record taxable slices once, including after later movement, split or sale. Hold unresolved
+earliest-event evidence. Importer and direct multimodal apportionment have separate legal predicates
+and stay OPEN until independently qualified. Keep Ohio severance on its applicable class and effective
+basis (E489–E490, ADJ-X7-3). Freeze state rules and rates again before production pack admission.
+
+**FACT/DESIGN.** Texas and California have distinct delivery facts and rounding. For the California
+fixture with one billed and qualifying separately stated freight amount, use
+`product + max(0, freight_billed − qualifying_carrier_cost)`. For Reg. 1628, bind invoice gross,
+billed/equalized freight, qualifying separately stated charge, eligible shipment leg and carrier cost
+independently. Apply any exclusion to the supported gross measure after testing the correct carrier/
+delivered-price, situs, title and contract pathway. Keep incoming freight and handling outside the
+ordinary carrier exclusion. Keep the special landfill branch OPEN until it has its own qualified cases.
 [Minn. Stat. §298.75](https://www.revisor.mn.gov/statutes/cite/298.75) and
 [CDTFA Reg. 1628](https://cdtfa.ca.gov/lawguides/vol1/sutr/1628.html), accessed 2026-11-28.
 
@@ -601,7 +610,18 @@
 | KAT-AGG-12 | Outlet-constrained excess stockpile with declared reserve parameter. B8 §3.4. |
 | KAT-AGG-13 | PPA with DTL and conditional ARO DTA. B8 §3.4; E486. |
 | KAT-AGG-14 | Issuer rounding interval on defined metric support. B8 §3.4; E471. |
-| KAT-AGG-15 | Severance with a distinct ordinary MN removal/sale trigger. B8 §3.4; ADJ-X7-3. |
+| KAT-AGG-15 | Distinguish measured extraction, ordinary MN removal/sale and qualifying stockpile use. B8 §3.4. |
+
+For KAT-AGG-01, keep the fixture's floored carrier-cost calculation. Add Reg. 1628 example (c)(7):
+a $1,100 invoice total with the $200 qualifying separate actual freight statement gives a $900
+measure. Replay a delivered-at-destination sale under (c)(5) with later title as the full $110 measure.
+
+For KAT-AGG-15, use a synthetic 100-ton lot on the stipulated Minnesota taxable weight basis in an
+electing county at $0.15/ton. In the ordinary branch, extraction produces zero tax and the earlier
+qualifying removal or sale produces $15 once. In the stockpile branch, the qualifying private move
+into storage produces zero tax and first use from the stockpile produces $15 once. Reverse the
+order of later events, replay the same lot and require zero additional liability. Hold an unknown
+road-use or county-election predicate.
 
 For KAT-AGG-04, the synthetic 49,560 st survey minus 50,500 st book close gives −940 st.
 At exact `22000/1653` USD/st the candidate adjustment is −$12,510.59. At literal $13.309/st it is
```

### R1-cod_1-06 — Verify remedy edges and retained cash at their own cutoffs

MOR E1040 describes FTC CRH/Ash Grove and does not support the Pounding Mill sentence. E788/E1034 support Pounding Mill, and the two final judgments are the direct authorities for what the cases required. The Martin Marietta/TXI judgment defines the North Troy quarry and Dallas and Frisco yard assets. Pounding Mill §II.G includes Rocky Gap land, permits, agreements, and DOT testing/approval records. The latter's §IV specifies viability and the acquirer's capability as requirements. These records give an oracle for the required bundle and transfer dependencies. They cannot verify date-specific actual route capacity or a successor permit. Test required topology with the final judgments, then exercise separately evidenced or synthetic permission and service at the same cut. [Martin Marietta/TXI Final Judgment, §II](https://www.justice.gov/atr/case-document/file/502321/dl) · [CRH/Pounding Mill Final Judgment, §§II.G and IV](https://www.justice.gov/atr/case-document/file/1116061/dl)

The gate's current ban on post-transfer cash from divested lots can erase a receivable retained on pre-close service or an assigned transition payment. The source lot, date of service, date of collection and legal right to collect can diverge. Link §25's contractual cash evidence and §23's surviving liability to the remedy timeline. For a synthetic same-date cash cut, a retained $60 pre-transfer receivable and $25 surviving closure payment produce +$35 of retained cash. A $100 receivable from the transferee's post-transfer shipment contributes zero. Require a paired hold when assignment or approval is unresolved, even where the topology fixture has all required nodes.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -664,7 +664,7 @@
 **FACT.** DOJ's 2014 Martin Marietta/TXI judgment included North Troy quarry and Dallas and Frisco rail
 yards. In the 2018 CRH/Pounding Mill judgment the Rocky Gap divestiture included supporting rights and
 records. A rail-fed supply path depends on the quarry, network and yard. Use the documented assets as
-topology tests (E788, E1030, E1040, P04 C02).
+remedy topology tests (E788, E1030, E1034, P04 C02).
 [Martin Marietta/TXI judgment](https://www.justice.gov/atr/case-document/file/502321/dl) and
 [CRH/Pounding Mill judgment](https://www.justice.gov/atr/case-document/file/1116061/dl), accessed 2026-11-28.
 
@@ -786,9 +786,12 @@
 
 **DESIGN (retained cash and PPA).** Compare with/without verified shorter haul, displaced external
 purchases, better resource utilization and procurement, net of service tradeoffs and costs to achieve.
-Remove divested assets, qualifications and contracts on their effective dates and retain transition
-liabilities and stranded costs. Keep working capital and ARO at actual cutoff. Link reviewed reserve,
-plant, contract and obligation fair-value inputs to §25, with tax basis and supported DTL/DTA.
+Bind the authority-checked assignment, effective transfer date and receiving operator separately for
+each affected asset, obligation, contract and qualification. Follow retained receivables, transition
+payments, stranded costs and surviving liabilities to their actual cash dates under §§23 and 25.
+A divested operation supplies zero retained production after its transfer. Assign each related cash
+flow by its documented right or obligation and service/cutoff basis. Link reviewed reserve, plant,
+contract and obligation fair-value inputs to §25, with tax basis and supported DTL/DTA.
 Goodwill is the residual under qualified business-combination policy. Treat conditional DTA,
 stepped-up basis or separate asset allocation explicitly (KAT-AGG-13, E486).
 
@@ -842,10 +845,13 @@
 permit, reserve exclusion, remedy and closure. Require 7/7 expected cash/scope dispositions and zero
 affected tons scheduled outside admitted layer-4 and permit bounds across each case. For at least
 the TXI and Pounding Mill historical cases, hold out the public remedy topology in one dated test per
-case and require both documented independent supply graphs to be reproduced at their stated support.
-Also require zero retained cash from divested lots after effective transfer and exact recovery of
-surviving ARO/collateral in a synthetic close. A historical remedy fixture is a regression, not a
-prediction accuracy sample. Unresolved effective-date, substitute or remedy cases stay conditional.
+case. Require 2/2 agreement with the documented asset bundles and required dependencies. Verify
+synthetic or independently evidenced operating permissions and service in a separate control.
+In a synthetic cutover, the retained firm collects a $60 pre-transfer receivable and pays $25 for a
+surviving closure duty after transfer. An additional $100 from a transferee's post-transfer shipment
+belongs to the transferee. Require +$35 retained cash on that common cash date, zero retained output
+from the transferred asset and exact surviving ARO/collateral scope. A historical fixture tests the
+documented topology. Unresolved effective date, substitution or remedy cases stay conditional.
 
 **Kills.** Failure of conservation or common basis holds the affected comparison under G-CAP-1 and
 retains the constrained baseline. Invoke §32's KILL-FRANCHISE-1 for terminal dominance or a material
```

### R1-cod_1-07 — Compute evidence value over feasible observation policies

The Bayes arithmetic in §27.4 matches ADJ-X7-5. The conditional maximization still leaves the admissible actions under each result implicit. A test's positive result can improve expected margin while leaving a hard permit or qualification predicate unresolved. A second failure occurs if evidence arrives after the funding, option or dispatch slot, when an action previously open can no longer be chosen. An optimizer that maximizes separately on latent states or uses the same original choice set after every test result can convert uncertainty or lateness into artificial value. P4 §31.3 already freezes a common observable information cut and prohibits mid-decision access to latent facts. Apply the same contract to the workpaper behind the registered evidence action.

At prior .30, the §27 payoff fixture gives a true-positive mass of .24 and a false-positive mass of .14. Both worlds survive a positive result. The gross $1.76M result is valid when both investments are lawful and the negative payoff is financial. In a paired synthetic fixture with an unresolved hard permit predicate in the false-positive branch, the result alone cannot admit the affected extraction action, and a safe fallback worth $0 remains the best choice when no other admissible option exists. An authoritative grant can change the legal support. A result after an expired option has zero improvement on the same stipulated baseline even if accurate. Carry this in the BD-040 fixture and replay it at WP-24.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -989,13 +989,21 @@
 Report one-way and joint flips separately and identify a measurement or authorization that can
 actually resolve them (ADJ-X7-6).
 
-**DESIGN (value of evidence).** With admitted prior and test accuracy, compute
-`P(s|z)=P(z|s)P(s)/P(z)` before maximizing expected feasible utility for each outcome.
-Gross EVSI is `Σ_z P(z) max_a E[V(a)|z] − max_a E[V(a)]` on shared cash dates. Subtract
-unconditional study/holding costs once, with branch-specific action delay valued in the affected
-flow instead of a second general charge. Report sensitivity across the registered prior interval.
-Absent a valid prior, test model or lag use `EvsiIndeterminate` and show prior-free regret and the
-possible disposition of each observation. No probability is inferred from a witness count.
+**DESIGN (value of evidence).** Freeze the prior interval, likelihood and distribution of result
+times, including inconclusive, absent and late outcomes supported by the test model. For each
+observable result history `z` with `P(z)>0`, compute `P(s|z)=P(z|s)P(s)/P(z)`. The choice at that
+history uses only its admitted information. Keep hard predicates and commitments for every compatible
+state. A noisy observation may change weights while leaving a required signed grant or approval held.
+
+Maximize expected value over complete, jointly feasible policies on these histories. For independent
+branches with common prior decisions frozen, the result-date value is
+`Σ_z P(z) max_{a∈A(z)} E[V_z(a)|z]`, using actions and safe fallbacks eligible at each result cut.
+Compare with the best eligible no-study policy on the same cash dates, including any irreversible
+choice available before the study. Evaluate branch-specific delays, reserved capacity and expiry
+in the affected flows. Subtract unconditional study/holding costs once and show net value separately
+from the costless, no-delay information value. Report sensitivity across the registered prior
+interval. Absent a valid prior, test model or lag use `EvsiIndeterminate` and show prior-free regret
+and the possible disposition of each observation. Witness counts supply no prior.
 
 **DERIVATION.** In the X7 synthetic ± payoff example, the viable branch pays +$12M and the nonviable
 branch −$8M on a common PV basis. At prior .30 and symmetric accuracy .80,
@@ -1005,8 +1013,12 @@
 and on a negative result, yielding $1.76M gross EVSI before cost or delay. Separately the B3 §3.5
 quote fixture has +$200/−$1,200 paired deltas per 1,000-st offer and gross EVSI $65 at prior .50,
 accuracy .95. It gives zero gross value at symmetric accuracy ≤6/7 at prior .50, or prior ≤.24
-at accuracy .95. Use these to catch both missing Bayes normalization and assuming every test pays
-(ADJ-X3-2, ADJ-X7-5). Neither fixture is a real pricing instruction.
+at accuracy .95. Use these to catch missing Bayes normalization and assuming every test pays
+(ADJ-X3-2, ADJ-X7-5). The original payoffs stipulate lawful choices. In a paired stress, require a
+permit for exercise and leave it absent in the false-positive branch. A positive study without the
+required instrument holds exercise, leaving $0 improvement on the stipulated no-action basis.
+A result after the last lawful exercise date also leaves $0 improvement on that basis, before
+study cost. Exercise remains conditional on instrument and action-time admission.
 
 ### 27.5 Invariants and guards
 
```

### R1-cod_1-08 — Make the signed plan head part of effect admission

§27.4 currently offers §13 CAS or the §33 fenced writer. Independent CAS on a plan root and a separate effect writer make the shared-state invariant vulnerable to a race. Suppose the live opening commitment is 60 dry st, the signed line allows 100 dry st, and a desk prepares another 30 dry st. Compliance ratifies a revision reducing the limit to 70 dry st. Both separate writers can pass their local check: the new plan's snapshot sees 60 and the effect's snapshot sees a cap of 100. The combined state opens with 90 against 70. §13.3 already specifies parent CAS under an epoch-fenced cell head, and §33.5 atomically commits related resources, nonces and effects. Install the authority head on that same reducer, with the normalized exposure behind the cap pinned in the admission read set.

Use both linearizations in GATE-AUTH-06. If the lower ceiling takes effect first, the original preparation stales and a fresh assessment exposes only 10 dry st of headroom. If the 30 dry-st effect commits first, the verified commitment remains 90 and the incompatible revision must record its held disposition or an explicitly authorized transition with no new conflicting release. The fix uses the existing head movement, lost-ack occurrence check and plan types. It preserves the distinction between a signed future proposal and the currently effective allocation.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -961,12 +961,17 @@
 
 Each plan line names an objective, decision window and owner, permitted action classes, resources in
 their proper units and limits on inventory, budget, funding, exposure or authority. It states dependencies
-and reserve amounts, review and expiry, and how a conflict or missed window falls back. Revisions use
-§13 root CAS or the §33 fenced writer. Compare signed parent and epochs, preserve committed effects,
-and invalidate/recheck affected preparations. A child cannot enlarge the parent's cap or reactivate a
-revoked instrument. Future lease expiry releases eligible reservations only, while settled or promised
-effects retain their receipts and exposure until discharge. Pending signatures and stale reviews hold
-the affected action. A draft continues to explain the eligible alternatives.
+and reserve amounts, review and expiry, and how a conflict or missed window falls back. Store signed
+revisions as immutable proposals. Install an effective Sim revision through the same §33 fenced
+company-cell writer that commits effects, using §13 parent-root CAS at that boundary. Compare the
+signed parent, active plan and applicable epochs. Reconcile live debits, outstanding commitments
+and ancestor caps before activating the revised allocations. Bind effective plan/head and scoped
+read versions to admission inside the commit fence. Hold incompatible revisions or apply an
+explicitly attested transition that preserves outstanding obligations and fences further exposure.
+A delegated child may narrow the parent's scope and caps. Revoked instruments stay inactive.
+Lease expiry releases eligible reservations only. Settled or promised effects retain receipts
+and any still-outstanding exposure. Pending signatures or stale reviews hold the affected action.
+A draft continues to explain the eligible alternatives.
 
 **DESIGN (comparison).** Freeze estimand, perspective, unit, discount basis, horizon, risk/service limits,
 evidence time, case membership and common observation rules. Bind `V_s(a)` to the complete action plus
@@ -1058,7 +1063,11 @@
 controller and compliance decisions on §32 clocks. Test a joint stock/slot conflict and a missing
 signatory. Carry stripping, pond, water, maintenance and closure from operating and Reserve periods
 into Franchise. Reconcile all expected opportunities to dispositions and all committed effects to
-one accountable owner and one occurrence. Across matched cases, verify zero unexplained USD,
+one accountable owner and one occurrence. Test both commit orders with 60 dry st already committed,
+a prepared 30 dry-st addition and a cap reduced from 100 to 70 dry st. If the revision wins, the
+old preparation is stale and only 10 dry st are free. If the addition wins, the 90 dry st stay
+committed and the incompatible revision is held or applies its attested safe transition.
+Across matched cases, verify zero unexplained USD,
 exact retained lot and obligation state, and zero unauthorized or duplicate balanced journals.
 Require the §25/§39 book proof where money is labelled posted. Preserve the isolated one-firm world,
 qualified authority, same information and registered baselines. Include a fixed-size cash/service
```

### R1-cod_1-09 — Standardize card inspection and scoped refusal recovery

P3C §27.7 publishes `decision inspect` while P5 §32.8 publishes `gym decision inspect` for the same shared card. P4 returns that type from a public twin route as well. Choose the cross-world noun as the canonical reader and have §32.8 reference that registry entry. That gives §34 one typed reader, flag schema and audience check, including for sealed results. The §31 code 456 means unobservable action-time input, and a 457 may be emitted before there is an authorized card reference. Preserve the originating comparison and its supported flags as the fallback. In §23.6 claim explanation uses a positional reference, but §34 specifies `--ref`. In §24.6 a withheld grant should use the redacted tour given by §33.7. These are easy agent-gate failures to catch by parsing and running the generated recovery templates on delivered refusals, including their no-reference cases.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -155,7 +155,7 @@
 | Code | Exit | Trigger | Scoped next command |
 |---|---:|---|---|
 | FQUARRY-REF-305 (§33) | 7 | Obligation evidence required | `fquarry obligation explain --case <ref>` |
-| FQUARRY-REF-309 (§33) | 4 | Dated source cut unavailable for a read | `fquarry claim explain <authorized-ref>` |
+| FQUARRY-REF-309 (§33) | 4 | Dated source cut unavailable for a read | `fquarry doctor --json` |
 | FQUARRY-REF-454 (§30) | 3 | A modeled comparison prices away a legal constraint | `fquarry plan check --ref <ref>` |
 | FQUARRY-REF-301 (§33) | 7 | Requested effect exceeds world scope | `fquarry robot-docs verb action prepare` |
 
@@ -166,6 +166,8 @@
   accountable role. `fquarry evidence request --draft --case <ref>` prepares the permitted request.
 - `fquarry plan check --ref <ref>` projects scoped constraints. `fquarry action simulate` (§33) alone
   admits a modeled action with resource and obligation effects.
+
+When 309 includes an authorized claim reference, offer `fquarry claim explain --ref <id>` as well.
 
 **DESIGN.** Use FMT-ENV-1. Sim shows applicability and typed disposition, Replay pins the original
 instrument and known-at cut, Shadow provides scoped calendars and evidence drafts, and Reality explains
@@ -323,7 +325,7 @@
 |---|---:|---|---|
 | FQUARRY-REF-436 | 4 | Field coverage unsupported | `fquarry field coverage --batch <ref>` |
 | FQUARRY-REF-437 | 6 | Conflicting native versions | `fquarry field explain --batch <ref>` |
-| FQUARRY-REF-307 (§33) | 7 | Grant or scope withheld | `fquarry desk brief` |
+| FQUARRY-REF-307 (§33) | 7 | Grant or scope withheld | `fquarry robot-docs tour` |
 | FQUARRY-REF-701 (§21) | 7 | Non-public competitor input | `fquarry robot-docs refusal FQUARRY-REF-701` |
 
 ### 24.7 Verbs and agent view
@@ -1025,15 +1027,22 @@
 
 | Code | Exit | Trigger | Scoped next command |
 |---|---:|---|---|
-| FQUARRY-REF-456 (§31) | 3 | Unavailable action-time inputs | `fquarry capital compare --explain` |
-| FQUARRY-REF-457 (§31) | 4 | Incomplete bound or evidence | `fquarry decision inspect --card <ref>` |
+| FQUARRY-REF-456 (§31) | 3 | Unobservable action-time inputs | Originating comparison's information view |
+| FQUARRY-REF-457 (§31) | 4 | Incomplete bound or evidence | Originating comparison's proof-gap view |
 | FQUARRY-REF-302 (§33) | 6 | Plan basis stale | `fquarry plan check --ref <ref>` |
 | FQUARRY-REF-303 (§33) | 7 | Required mandate or signatory unavailable | `fquarry desk brief` |
 | FQUARRY-REF-304 (§33) | 6 | Competing resource/exposure limit | `fquarry plan check --ref <ref>` |
 
+For 456/457 on a capital case, return `fquarry capital compare --set <ref> --as-of <cut> --explain`
+with the authorized original cut and case set. For a twin case use §31.6's scoped view. When an
+authorized card exists, offer the card reader. When the case set or card reference is withheld,
+offer the corresponding `fquarry robot-docs verb` help.
+
 ### 27.7 Verbs and agent view
 
-- `fquarry decision inspect --card <ref> --as-of <cut>` shows alternatives, bounds, flips and available review.
+- `fquarry decision inspect --card <ref> --as-of <cut>` shows permitted alternatives, bounds, flips and review.
+  With no explicit cut, use the card's pinned cut. Register this one reader for §32 gym, §31 twin and
+  §26 capital cards, with current audience checks and the existing sealed projection rules.
 - `fquarry plan show --ref <ref>` and `fquarry plan check --ref <ref>` show authorized revision, signature
   scope, live or pinned exposures, held lines and the baseline when they cannot proceed.
 - `fquarry evidence request --draft --case <ref>` records the permitted next observation. Use §33
```

## Checked and fine

The silica proposal/stay distinction, MSGP continuance versus enforcement discretion, vendor and federal
e-ticketing scope, S-K summary versus technical-report triggers, and Arcosa consideration and enterprise-value
bases agree with their cited scopes. Independent `python3 -I -c` checks reproduced the E020 $104.07M DCF,
both KAT-04 survey amounts, the KAT-11 retained cost, the KAT-14 rounding witness, the 111-row FA source
encoding limit and the $1.76M and $65 evidence fixtures. All nine diffs apply independently and in sequence
to a scratch copy of P3C. FA pinned-binary behavior and tenant qualification remain [U] in this review.
[MSHA proposal](https://www.govinfo.gov/content/pkg/FR-2026-11-12/pdf/2026-23048.pdf) ·
[EPA continuance](https://www.epa.gov/npdes/administrative-continuance-epas-2021-msgp) ·
[Command Alkon dispatch and scale ticketing](https://commandalkon.com/products/dispatch-and-scale-ticketing/) ·
[FHWA e-Ticketing](https://highways.fhwa.dot.gov/sites/fhwa.dot.gov/files/FHWA-HRT-23-047.pdf) ·
[S-K summary disclosure](https://www.ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.1300/section-229.1303) ·
[S-K technical report](https://www.ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.1300/section-229.1302) ·
[Arcosa 8-K](https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm) ·
[CRH closing exhibit](https://www.sec.gov/Archives/edgar/data/849395/000119312526429523/d187492dex991.htm)
