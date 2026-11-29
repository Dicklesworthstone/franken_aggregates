# R2 plan review · agy_2 · P3C

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-agy_2-01 | P3C:§§23–27 | seam | structural | Align every `P3C` gate with `P8` §45.3–§47 `exit`/`capability` stages, `GATE-VERIFY-03`, `WP-27/BD-047`, and `ADJ-R1-2/3`. |
| R2-agy_2-02 | P3C:§25 | correctness | structural | Fix `KAT-AGG-16` ordinary-entry `region` vs feed-detail refusal, add Reg. 1628 `(c)(5)` inputs, and fix `effective` time type. |
| R2-agy_2-03 | P3C:§25 | seam | structural | Bind §21 buyer-credit exposure lifecycle and §22/WP-21 M2 FA-2 internal-transfer Sim fold into §25.4 and §25.8. |
| R2-agy_2-04 | P3C:§23 | seam | major | Add `30 CFR §56.14105` repair lockout and motion-required test release to §23 safety pack and fix `ObligationAssessment::due`. |
| R2-agy_2-05 | P3C:§§25–27 | ergonomics | major | Replace non-command prose remedies on `FQUARRY-REF-440/456/457` and align `[--as-of <cut>]` flags under `G-SCOPE-1`. |
| R2-agy_2-06 | P3C:§§23,25–27 | value | major | State explicit one-sentence rationales ("Why") on the eight `P3C` ADRs whose paragraph omits them. |
| R2-agy_2-07 | P3C:§26 | seam | minor | Align §26.4's `17 CFR §229.1303(b)(3)` 10% summary guard with §14.5's separate M&I-resource and reserve denominators. |

## Changes

### R2-agy_2-01 — Align every `P3C` gate with `P8` §45.3–§47 stages, `GATE-VERIFY-03`, `WP-27/BD-047`, and `ADJ-R1-2/3`

Comparing every gate in `P3C.md` against `P8_lead.md` §45.3–§47 and new rulings `ADJ-R1-2` and `ADJ-R1-3`
reveals five stage-scope, WP/BD, and kill-rule gaps:

1. **`GATE-AUTH-05` (§24.8) conflates M2 exit with M2–M3 tenant capability (`ADJ-R1-2`):** `P8` §45.3 puts
   `GATE-AUTH-05` strictly at `M2 exit` (`WP-22 / BD-045`, kill `KILL-FIELD-1`), whereas `P3C` §24.8 lists
   item 3 (`WP-26 / BD-046` tenant `MVC-2` pilot) inside the `GATE-AUTH-05` numbered acceptance list. Split
   the `WP-26 / BD-046` physical Shadow capability out of `GATE-AUTH-05` so a missing tenant grant (`OPEN-DATA-6`)
   cannot block M2 exit.
2. **`GATE-FA-01` (§25.8) omits paired `GATE-VERIFY-03` (`M1 exit`, `WP-18 / BD-042`, `P8` L115)** and mixes
   M0/M1 `KILL-FA-BRIDGE` with M4 `KILL-PROG-FA` without naming `exit` vs `capability` classes.
3. **`GATE-AUTH-06` (§27.8) omits `exit`, `WP-27 / BD-047`, and companion `GATE-GYM-03`:** `P8` §45.3 binds
   `GATE-AUTH-06` to `M4 exit` (`WP-27 / BD-047`, fallback desk tier) and pairs any admitted company/Franchise
   pricing or efficiency route with `M4 capability` `GATE-GYM-03` (`WP-27 / BD-047`, 0/59 per exploit incl.
   `PX-AGG-21`).
4. **`WP-24` (§27.8)** omits `BD-045` and does not distinguish `WP-24`'s `fquarry-decide` card-verb projection
   from `WP-22`'s MCP `GATE-SURF-02` exit (`P8` L136, L207).
5. **`GATE-AUTH-03`, `GATE-ACCT-01`, `GATE-ACCT-02`, `GATE-CAP-01`, `GATE-CAP-02`, and `GATE-DEC-01`** omit
   explicit `exit` vs `capability` stage classes and `ADJ-R1-3`'s verifier-independence requirement (`GateVerdict::Pass`).

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -192,8 +192,9 @@
 
 ### 23.8 Gates and kills
 
-**TARGET (GATE-AUTH-03, M1 and M3, §45.3).** WP-28 / BD-049 run the minimum synthetic obligation pack
-through the normal §33 release reducer at M1. The signed wedge (WP-17 / BD-041) uses that qualified pack.
+**TARGET (GATE-AUTH-03, M1 exit `WP-28 / BD-049`; M3 exit `WP-25 / BD-046`; kill `KILL-AUTH-3`).**
+WP-28 / BD-049 run the minimum synthetic obligation pack through the normal §33 release reducer at M1
+(verifier `GateVerdict::Pass`, ADJ-R1-2/3). The signed wedge (WP-17 / BD-041) uses that qualified pack.
 Use the existing core authority, ledger, runtime and gym packages. Require one lawful opening and one
 negative per admitted predicate/combinator.
 The frozen minimum is 8/8 held cases from §33. Add six adversarial cases
@@ -205,7 +206,7 @@
 notification with the operator-owned clock and a profitable infeasible alternative. In the synthetic
 shift, operator knowledge at 08:02 local gives an outside limit of 08:17. Connector arrival at 08:20
 leaves that limit intact. Without response evidence, report the passed outside limit and missing response.
-WP-25 / BD-046 repeat the qualifying controls for the added FA-3 water and instrument packs at M3.
+WP-25 / BD-046 repeat the qualifying controls for each added FA-3 water and instrument pack at M3 exit.
 
 **KILL-AUTH-3 (§33).** A single false release freezes the affected pack. Fall back to held scope,
 instrument review and manual operator procedures. Reopen after a qualified current source cut and full
@@ -372,7 +373,8 @@
 
 ### 24.8 Gates and kills
 
-**TARGET (GATE-AUTH-05, M2, WP-22 / BD-045).** Survey every registered sink and demonstrate 0/20 outbound effects
+**TARGET (GATE-AUTH-05, M2 exit `WP-22 / BD-045`; kill `KILL-FIELD-1`; ADJ-R1-2/3).** Survey every registered
+sink and demonstrate 0/20 outbound effects (closing only on independent verifier `GateVerdict::Pass`)
 in four worlds × five effect categories. Compare 1,000 paired reads with hidden rows present/absent.
 Require 0/1,000 differences beyond the permitted projection in status, counts, labels or refusals.
 Test timings and isolation independently under registered budgets. Fixture admission also requires:
@@ -385,9 +387,11 @@
    their expected path before private import. Deliver two competing successors in both orders in one
    closed roster. Require identical unresolved support and zero adjustment before authorized resolution.
    Replay must agree at the original, disputed and resolved cuts.
-3. At the M2–M3 tenant capability stage (WP-26 / BD-046), the MVC-2 pilot requires a named operator,
-   scope and read-only grant, independently sourced exports, reconciliation at overlapping site/device/time
-   support and explicit residuals. Freeze coverage and baselines before inspecting differences. Report exclusions.
+**Tenant capability (`WP-26 / BD-046`, M2–M3, separate from M2 exit `GATE-AUTH-05`; ADJ-R1-2).** The MVC-2
+physical Shadow pilot requires a named operator, scope and read-only grant (`OPEN-DATA-6`), independently
+sourced exports, reconciliation at overlapping site/device/time support and explicit residuals. Freeze
+coverage and baselines before inspecting differences and report exclusions; absence holds this capability
+pending without failing M2 exit `GATE-AUTH-05`.
 
 **KILL-FIELD-1.** Stop promotion on read/write isolation, permission, completeness or correction failure.
 If a controlled tenant grant remains absent at M3, close real-field expansion for this horizon and keep the
@@ -637,7 +641,8 @@
 
 ### 25.8 Gates and kills
 
-**TARGET (GATE-ACCT-01, M0, WP-10 / BD-021).** Require 15/15 arithmetic cases using R4 §3.10, B8 §3.4 and
+**TARGET (GATE-ACCT-01, M0 exit `WP-10 / BD-021`, verifier `GateVerdict::Pass`; ADJ-R1-2/3).** Require 15/15
+arithmetic cases using R4 §3.10, B8 §3.4 and
 `planning/brenner/deliverables/scripts/b8_money_checks.py`, corrected by ADJ-X7-3/4/9. Register:
 
 | Case | Known answer or source of computation |
@@ -684,16 +689,17 @@
 self-review and missing-grant denials, exact recovery with the grant tuple and lost acknowledgement
 with a rotated grant routed through read-side lookup. X7's binary differed from `455fd0fd`; its results
 are diagnostics for the pin target. The canonical detail cap is 8,192 B (E414, ADJ-X7-1/8).
-Measure encoded bytes, rows and summary legs. At M1, WP-18 / BD-042 exercise abort, restart, exact
-recovery, duplicate balanced journals and wrong receipts through the normal runtime command. The
-held fold sample must tie exactly to the cent with its source roster accounted for. Lose the acknowledgment
-for a native AR item, then move the cutoff and offer that
-item under a different summary part. Require zero second sends, one original entry after recovery
-and close blocked while that entry's status is unknown. A separately owed carrier AP item remains
-eligible. The M4 capability stage (WP-27 / BD-047) admits the FA book with the pin, spike, two held
-closes and release receipts. KILL-PROG-FA retains signed workpapers and `NotBookedInFA` on failure.
-
-**TARGET (GATE-ACCT-02, M2–M3 tenant capability, WP-26 / BD-046).** Hold out two distinct operator
+Measure encoded bytes, rows and summary legs. At M1 exit (`WP-18 / BD-042`, kill `KILL-FA-BRIDGE`, paired with
+M1 exit `GATE-VERIFY-03` on the pinned build per §45.3), exercise abort, restart, exact recovery, duplicate
+balanced journals and wrong receipts through the normal runtime command. The held fold sample must tie exactly
+to the cent with its source roster accounted for. Lose the acknowledgment for a native AR item, then move the
+cutoff and offer that item under a different summary part. Require zero second sends, one original entry after
+recovery and close blocked while that entry's status is unknown. A separately owed carrier AP item remains
+eligible. The M4 capability stage (`WP-27 / BD-047`, kill `KILL-PROG-FA`) admits the FA book with the pin,
+spike, two held closes and release receipts (verifier `GateVerdict::Pass`; ADJ-R1-2/3).
+
+**TARGET (GATE-ACCT-02, M2–M3 capability `WP-26 / BD-046`; kill `KILL-PROG-FA`).** Hold out two distinct
+operator
 month-ends before fitting. Require 2/2 qualified tie-outs at zero unexplained external-cash and control dollars
 under independently supplied receipts, all included tickets and other source effects accounted once,
 and all documented exclusions counted. Use KILL-PROG-FA when the capability lacks qualifying receipts.
@@ -902,7 +908,8 @@
 
 ### 26.8 Gates and kills
 
-**TARGET (GATE-CAP-01, M0, WP-10 / BD-021).** Freeze the E020 quarry known answer and the capex mutation.
+**TARGET (GATE-CAP-01, M0 exit `WP-10 / BD-021`, verifier `GateVerdict::Pass`).** Freeze the E020 quarry known
+answer and the capex mutation.
 The synthetic fixture uses 2 Mst/yr for years 1–10, initial cash price $22/st, operating $12/st, annual growth of 2%
 and 2.5% respectively, $2M/yr sustaining spend and no explicit taxes or working-capital flow.
 Subtract $10M at year zero and $8M closure in year 10. On end-year cash at 10%,
@@ -913,7 +920,8 @@
 It fails the project-ranking gate until the common service, closure and repeatability basis is supplied
 (X7 §2.4, ADJ-X7-6).
 
-**TARGET (GATE-CAP-02, M4, WP-27 / BD-047).** Freeze seven mutation classes for day zero, year slip, lost right,
+**TARGET (GATE-CAP-02, M4 exit `WP-27 / BD-047`, verifier `GateVerdict::Pass`).** Freeze seven mutation classes
+for day zero, year slip, lost right,
 denied permit, reserve exclusion, remedy and closure. Require 7/7 expected cash/scope dispositions and zero
 affected tons scheduled outside admitted layer-4 and permit bounds across each case. For at least
 the TXI and Pounding Mill historical cases, hold out the public remedy topology in one dated test per
@@ -1150,7 +1158,8 @@
 
 ### 27.8 Gates and kills
 
-**TARGET (GATE-DEC-01, M1, WP-16 / BD-040).** Use the same held ten-card cohort as GATE-GYM-06 (§32.9).
+**TARGET (GATE-DEC-01, M1 exit `WP-16 / BD-040`; fallback baseline).** Use the same held ten-card cohort as
+M1 exit `GATE-GYM-06` (§32.9).
 Freeze ambiguous and robust strata with blind independent review, an observationally equivalent rank-reversing
 witness and a robust positive. Require at least three initially ambiguous cards resolved after a lawful
 evidence step with actual cost and lag, and zero omitted in-scope counterexamples above registered materiality.
@@ -1158,12 +1167,14 @@
 both stage verdicts to the same evidence bundle. Only an independent verifier's `Pass` satisfies each stage
 (ADJ-R1-2/3, ADJ-X3-2). Failed scope keeps the constrained baseline.
 
-**TARGET (M2, WP-24).** Under GATE-SURF-02, replay the ten frozen pilot inputs through the ordinary authorized
-DecisionCard service. Require 10/10 permitted views to match the held classifications, evidence costs,
-cuts, flip witnesses and fallbacks. Require zero scope escapes across worlds or grants. Carry the M1
-GATE-DEC-01 receipt into the service. Use a descriptive projection where these checks fail.
-
-**TARGET (GATE-AUTH-06 and FA-4, M4).** Freeze a sealed company with CEO, region, plant, sales, dispatch,
+**TARGET (M2 `WP-24 / BD-045`, card-verb projection under `GATE-SURF-02`).** Replay the ten frozen M1 pilot
+inputs through the ordinary authorized `fquarry-decide` service (`WP-22` owns MCP route parity). Require 10/10
+permitted views to match the held classifications, evidence costs, cuts, flip witnesses and fallbacks with zero
+scope escapes across worlds or grants. Carry the M1 `GATE-DEC-01` receipt into the service and fall back to a
+descriptive projection on failure.
+
+**TARGET (GATE-AUTH-06, M4 exit `WP-27 / BD-047`, verifier `GateVerdict::Pass`; fallback desk tier).** Freeze
+a sealed company with CEO, region, plant, sales, dispatch,
 controller and compliance decisions on §32 clocks. Test a joint stock/slot conflict and a missing
 signatory. Carry stripping, pond, water, maintenance and closure from operating and Reserve periods
 into Franchise. Reconcile all expected opportunities to dispositions and all committed effects to
@@ -1177,7 +1188,9 @@
 §25/§39 M4 book admission capability. Preserve the isolated one-firm world,
 qualified authority, same information and registered baselines. Include a fixed-size cash/service
 score and capital alternatives under ordinary and delayed funding, permit and remedy shocks.
-Roll up the independently qualified cash and service terms only after hard limits pass (§§32–33).
+Roll up the independently qualified cash and service terms only after hard limits pass (§§32–33). Any admitted
+company or Franchise pricing or efficiency route additionally passes M4 capability `GATE-GYM-03` (`WP-27 /
+BD-047`, 0/59 per applicable exploit including `PX-AGG-21` with matched controls; §45.3).
 
 **DESIGN (company trace).** A regional allocation under a signed plan covers a qualified quarry lot, a
 terminal slot and a customer promise. On a water hold at the origin, compliance holds only the affected
~~~

### R2-agy_2-02 — Fix `KAT-AGG-16` `region` vs feed-detail refusal, Reg. 1628 `(c)(5)` inputs, and `EconomicEvent::effective`

Three concrete correctness defects remain in §25:

1. **Contradiction on `KAT-AGG-16` `region` field (`fa@455fd0fd`, `x7_agy2_b8_audit.py`, `P6A` §39.7):**
   `P3C` §25.8 places `"registered region versus unregistered location"` directly after the 111/112/128/129
   external-subledger feed-detail byte-cap checks. Verified directly in `franken_accounting@455fd0fd`
   (`crates/fa-cli/src/external_subledger.rs:104–115`) and by running `x7_agy2_b8_audit.py` (`exit=2`,
   `detail row: unsupported field region`), feed detail rows admit ONLY the six fields `source_digest`,
   `account`, `side`, `amount`, `entity`, `party`. `region` round-trips ONLY on ordinary `PostEntry` legs,
   while both unregistered `location` and passing `region` as an extra feed-detail field refuse (`P6A` §39.7
   L803). Clarifying this prevents a guaranteed M0 `BD-016` implementation trap.
2. **Missing inputs on `KAT-AGG-01` CDTFA Reg. 1628 `(c)(5)`:** §25.8 states `"In appendix (c)(5), the
   title-at-destination variant has a $110 tax measure"` right after a `$1,100 / $200 / $900` `(c)(7)` example,
   omitting `(c)(5)`'s `$100` property + `$10` freight delivered-price inputs and its `$100` shipment-contract
   branch (`18 CCR §1628` appendix `(c)(5)` and `(c)(7)` verified against CDTFA).
3. **Sim-tick clock on real-world accounting events:** `EconomicEvent::effective` (§25.4) is typed `AggTime`
   (which `P2` §9.4 defines as the Sim logical event-queue tick `{ tick, phase, sequence }`), whereas Shadow
   and accounting effective dates use `P2` §9.4's `ObservationTime` (mapped via `SiteCalendar` in Sim).

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -479,7 +479,7 @@
     entity: EntityId,
     source: SourceEventRef,
     custody: Option<CustodyTransferEventRef>,
-    effective: AggTime,
+    effective: ObservationTime, // mapped via SiteCalendar in Sim (§9.4)
     recorded_cut: EvidenceCutRef,
     policy: PolicyRef,
     supersedes: Option<EconomicEventRef>,
@@ -659,8 +659,10 @@
 | KAT-AGG-15 | Distinguish measured extraction, ordinary MN removal/sale and qualifying stockpile use. B8 §3.4. |
 
 For KAT-AGG-01, keep the fixture's floored carrier-cost calculation. In Reg. 1628 appendix (c)(7),
-a $1,100 invoice total and a $200 qualifying separate statement of actual freight yield a $900
-tax measure. In appendix (c)(5), the title-at-destination variant has a $110 tax measure.
+a $1,100 invoice total (10 units at $100 + $100 freight equalized) and a $200 qualifying separate
+statement of actual freight yield a $900 tax measure. In appendix (c)(5), on a $100 property + $10
+freight delivered-price contract, the shipment-contract branch taxes $100 while the explicit
+title-at-destination variant taxes the full $110 measure.
 
 For KAT-AGG-15, use a synthetic 100-ton lot on the stipulated Minnesota taxable weight basis in an
 electing county at $0.15/ton. In the ordinary branch, extraction produces zero tax and the earlier
@@ -678,9 +680,11 @@
 Accept zero unexplained cents and zero unsupported unit coercions; fixtures carry their stated
 hypothetical periods and bases.
 
-**TARGET (GATE-FA-01, M0, M1 and M4, §39).** KAT-AGG-16 at M0 remeasures the pinned build (WP-10 / BD-016).
-The X7 binary accepted 111 minimal rows at 8,168 B and refused 112/128 rows (FA-REF-192). At 129 it refused usage.
-Require that positive and the negative paths, registered `region` versus unregistered `location`,
+**TARGET (GATE-FA-01, M0 exit `WP-10 / BD-016`; M1 exit `WP-18 / BD-042`; M4 capability `WP-27 / BD-047`).**
+KAT-AGG-16 at M0 (`KILL-FA-BRIDGE`) remeasures the pinned `455fd0fd` build. The X7 binary accepted 111 minimal
+feed rows at 8,168 B and refused 112/128 rows (FA-REF-192); at 129 it refused usage. Require those positive
+and negative paths, ordinary `PostEntry` registered `region` round-trip versus unregistered `location` and
+extra feed-detail field (`region` on a 6-field detail row exits 2 as unsupported; E416–E417, §39.7),
 self-review and missing-grant denials, exact recovery with the grant tuple and lost acknowledgement
 with a rotated grant routed through read-side lookup. X7's binary differed from `455fd0fd`; its results
 are diagnostics for the pin target. The canonical detail cap is 8,192 B (E414, ADJ-X7-1/8).
~~~

### R2-agy_2-03 — Bind §21 buyer-credit exposure slice and §22/WP-21 M2 FA-2 internal-transfer Sim fold into §25

Two Round 2 seams from `P3B.md` (§21.4 and §22.5/§22.8) and `P8_lead.md` (`WP-21`) require matching contract
language in `P3C` §25:

1. **Buyer-credit exposure slice lifecycle (`P3B` §21.4):** `P3B` §21.4 charges shared buyer credit in the §33
   company cell and carries one release/slice lineage across `commitment → shipped-unbilled → open receivable →
   discharge`, linking custody and §25 events so dispatch does not prematurely free credit headroom before
   invoicing and invoicing does not double-count exposure. §25.4 (`Contract, cutoff and credit`) must explicitly
   bind that discharge transition to accounted payment, approved credit or cancellation.
2. **M2 FA-2 simulated transfer elimination (`P3B` §22.5/§22.8, `P8` `WP-21`):** `WP-21` requires M2 internal
   transfers through simulated settlement and elimination (`100 st` at `$12/st` original cost + `$2/st` eligible
   inbound freight, `60` sold / `40` retained → `$840` consolidated COGS, `$560` retained stock, `$200` carrier
   cash at settlement, invariant to `$15/st` vs `$25/st` transfer markup; verified in `python3 -I`) on §25's
   pure-Rust Sim fold (`NotBookedInFA`), without depending on M2–M3 tenant `WP-26` (`GATE-ACCT-02`) or M4
   book admission (`GATE-FA-01`). State this explicitly in §25.4 (`Consolidation`) and §25.8.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -508,8 +508,10 @@
 - **Contract, cutoff and credit.** Read FOB or delivered control and collectability evidence, accepted
   load and carrier obligations. Present freight gross if principal, net if agent on the approved control
   facts. Treat billed taxes, rebate-cliff provisions, earned royalty, receivables, payable and cash as
-  distinct outcomes. True up rebates on changed facts with a dated correction. Register any shipping
-  fulfillment election. Hold unsupported retainage, change-order and progress accounting.
+  distinct outcomes. Track each buyer-credit slice from §21/§33 across commitment, shipped-unbilled and
+  open receivable so only accounted payment, approved credit or cancellation discharges the slice without
+  double-counting or premature release. True up rebates on changed facts with a dated correction. Register
+  any shipping fulfillment election. Hold unsupported retainage, change-order and progress accounting.
 - **Joint product and stock.** Pool eligible costs through split-off and support an approved relative
   sale value, units or eligible by-product NRV method. Expense abnormal idle, waste or handling on their
   own lines. Cap absorption at the approved normal-capacity policy. Keep eligible inward cost distinct.
@@ -526,8 +528,10 @@
   asset cost, accretion, revisions and receipts. Bond collateral is a separate cash/exposure view and
   agency release requires §23 evidence. Keep outstanding closure cash in continuation exactly once.
 - **Consolidation.** Match entities, AR/AP and transfer pairs on gross cash, lot ancestry and cutoff. Handle
-  older layers, returns and partial disposition across periods. A derived worksheet may reference
-  FA-certified entity statements. Group posting and consolidation certificates require separate proof.
+  older layers, returns and partial disposition across periods. At M2 (`WP-21`, §22), the pure-Rust Sim fold
+  consumes §17/§22 custody-linked inbound freight, internal transfer pairs, external recognition and carrier
+  settlement as `NotBookedInFA` without waiting on M4 book admission. A derived worksheet may reference
+  FA-certified entity statements; group posting and consolidation certificates require separate proof.
   Defer unsupported CTA, control/minority and tax effects.
 - **Metric intervals.** `PublishedMetric` binds issuer, release vintage, reporting entity/perimeter, stage,
   price basis, currency, numerator and denominator support, third-party/internal inclusion and rounding.
@@ -700,7 +704,9 @@
 For a group-close claim, run the synthetic group close over 2 periods × 3 transfer-price
 cases × 2 disposition cases = 12 deterministic scenarios, plus partial sell-through and WIP mutations.
 Require zero unmatched counterparty identities even when their amounts net to zero, zero duplicate
-balanced posts and exact cost/remaining-margin release.
+balanced posts and exact cost/remaining-margin release. M2 FA-2 simulated transfer elimination (`WP-21`,
+`GATE-LOGI-01` §22.8: 100 st at `$12 + $2` inbound freight, 60 sold / 40 retained → `$840` COGS, `$560` stock,
+`$200` carrier cash at settlement) runs on the §25 Sim fold (`NotBookedInFA`) independently of `WP-26`.
 
 Apply **KILL-FA-BRIDGE (§39, BET-8).** An unexplained duplicate, broken SoD, mismatched receipt or unsupported
 close freezes the affected lane. Retain signed local outbox/workpapers and simulated cash.
~~~

### R2-agy_2-04 — Add `30 CFR §56.14105` repair lockout and motion-required test release to §23 and fix `due` type

1. **§19↔§23 machinery repair seam (`P3B` §19.4/§19.8):** `P3B` §19.4 now separates `AssetEvent::WorkCompleted`
   from `ReturnedToService` and delegates `30 CFR §56.14105` machinery-repair lockout and narrowly scoped
   motion-required adjustment/testing protection to §23's obligation pack. `P3C` §23.1 and §23.3 currently cover
   `30 CFR §56.18002` (workplace exams) and `§50.10`/`§50.2` (15-min notification) without `§56.14105`. Add the
   eCFR-verified `30 CFR §56.14105` rule to §23.1, §23.3 Surface MNM safety, and `GATE-AUTH-03` (§23.8).
2. **Temporal type on `ObligationAssessment::due` (§23.4):** Regulatory due timestamps (such as the `08:17`
   local 15-min MSHA deadline or permit/DMR due dates) are real-world calendar timestamps (`ObservationTime` in
   `P2` §9.4, mapped via `SiteCalendar` in Sim), not Sim logical queue ticks (`AggTime`).

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -15,7 +15,10 @@
 subject to the rule's exception, and examination records are operator responsibilities. The operator's
 covered-accident notification deadline runs from actual or constructive knowledge, with an outside limit
 of 15 minutes under the specified triggers. Determine the trigger using the regulatory accident definition
-(P04 C11). [30 CFR §56.18002](https://www.ecfr.gov/current/title-30/section-56.18002),
+(P04 C11). Machinery repairs require power off and blocking against hazardous motion, permitting motion or activation
+only for adjustments or testing that require it while persons remain effectively protected (§19.4).
+[30 CFR §56.18002](https://www.ecfr.gov/current/title-30/section-56.18002),
+[30 CFR §56.14105](https://www.ecfr.gov/current/title-30/section-56.14105),
 [30 CFR §50.10](https://www.ecfr.gov/current/title-30/section-50.10),
 [30 CFR §50.2](https://www.ecfr.gov/current/title-30/section-50.2), accessed 2026-11-28.
 
@@ -61,9 +64,11 @@
   Check boundary, approved hours, setbacks, disturbed and reclaimed acres and available surety. A proposed expansion
   stays held. See the Pennsylvania bonding and blasting permit precedents (E905–E907, B7 §3.6).
 - **Surface MNM safety.** Key mine, contractor, workplace, shift, orders and inspection-event IDs. Separate
-  violation, assessment, contest, vacatur and abatement (E605, E716, E724–E726). Gate shifts and asset availability.
-  Keep the designated surface-mobile program and inspection records distinct from conveyor controls. An urgent
-  actual case goes to the responsible operator immediately under its independent emergency procedure.
+  violation, assessment, contest, vacatur and abatement (E605, E716, E724–E726). Gate shifts and asset availability,
+  binding `30 CFR §56.14105` repair lockout holds so a narrowly scoped motion-required test window stays distinct
+  from return-to-service release (§19.4). Keep the designated surface-mobile program and inspection records
+  distinct from conveyor controls. An urgent actual case goes to the responsible operator immediately under its
+  independent emergency procedure.
 - **Silica.** Match jurisdiction/date profile, personal exposure class, worker role, method, duration, QA and reviewer
   (E596–E604). Preserve proposal, rule and stay together. A personal-exposure hold needs appropriate personal data.
   Escalate unresolved applicability privately to industrial hygiene.
@@ -122,7 +127,7 @@
     coverage: CoverageState,
     enforcement: EnforcementState,
     evidence: Vec<ClaimRef>,
-    due: Option<AggTime>,
+    due: Option<ObservationTime>, // real-world deadline; mapped via SiteCalendar in Sim (§9.4)
     duty_clock: Option<DutyClockEvidenceRef>,
     reviewer: PrincipalRoleRef,
     finance: Option<EconomicEventRef>,
@@ -200,8 +205,10 @@
 for distinct limit types at one outfall, operator change under MSGP, process versus stormwater,
 portable relocation, late known-at correction and liability after sale. The operator-change stress
 uses a different instrument/coverage branch from the base changed-operator case. Require six of six
-expected outcomes and six of six paired unaffected controls. Assert exact independent replay of held
-scope, m³, acres and USD on the fixture's own bases. Exercise urgency, missing examination and required
+expected outcomes and six of six paired unaffected controls. Assert exact independent replay of held scope,
+m³, acres and USD on the fixture's own bases. Include a `30 CFR §56.14105` repair-hold fixture separating a
+scoped zero-production test window from return-to-service release (§19.8). Exercise urgency, missing
+examination and required
 notification with the operator-owned clock and a profitable infeasible alternative. In the synthetic
 shift, operator knowledge at 08:02 local gives an outside limit of 08:17. Connector arrival at 08:20
 leaves that limit intact. Without response evidence, report the passed outside limit and missing response.
~~~

### R2-agy_2-05 — Replace prose refusal remedies on `FQUARRY-REF-440/456/457` and align `[--as-of <cut>]` flags

`P6A` §36.5 `G-SCOPE-1` and §36.7 `GATE-SCOPE-01` parse every executable refusal remedy at its admitted
milestone and include an unparseable refusal remedy as a required CI negative control. In `P3C`:

1. `FQUARRY-REF-440` (§26.6) puts prose (`Original capital comparison and cut`) in the `Scoped next command`
   column instead of `fquarry capital compare --set <ref> --as-of <cut> --explain`.
2. `FQUARRY-REF-456` and `FQUARRY-REF-457` (§27.6) put prose (`Originating comparison's information view` /
   `proof-gap view`) instead of the concrete §31.6 commands `fquarry twin bound --case <id> --show-information-cut`
   and `--show-proof-gaps` (retaining the capital-case and card-reader routing note below the table).
3. §25.6 (`FQUARRY-REF-438`, `302`) and `P6A` §39.6 (`FQUARRY-REF-502`) emit `fquarry acct close --period
   <period> --explain` without `--as-of <cut>`, while §25.7 lists `--as-of <cut>` as required; §27.7 similarly
   says `--as-of <cut>` defaults to the card's pinned cut while omitting brackets. Mark `[--as-of <cut>]`
   optional on both `acct close` and `decision inspect`.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -624,7 +624,7 @@
 
 ### 25.7 Verbs and agent view
 
-- `fquarry acct close --period <period> --as-of <cut> --explain` shows expected effects and blockers.
+- `fquarry acct close --period <period> [--as-of <cut>] --explain` shows expected effects and blockers.
 - `fquarry acct verify --close <ref>` checks source and outcome coverage and reconciles cash and amounts.
 - `fquarry tax explain --event <ref> --as-of <cut>` gives trigger, jurisdiction, basis and review needs.
 - `fquarry acct status --slot <id>` and `fquarry acct reconcile --slot <id>` use the §39 slot contract.
@@ -884,7 +884,7 @@
 
 | Code | Exit | Trigger | Scoped next command |
 |---|---:|---|---|
-| FQUARRY-REF-440 | 4 | Comparable horizon or cash/closure scope missing | Original capital comparison and cut |
+| FQUARRY-REF-440 | 4 | Common horizon/scope missing | `fquarry capital compare --set <ref> --as-of <cut> --explain` |
 | FQUARRY-REF-111 (§14) | 3 | Reserve-summary guard failed | `fquarry deposit check-sk1300 --snapshot <ref>` |
 | FQUARRY-REF-305 (§33) | 7 | Permit, transfer or remedy unresolved | `fquarry obligation explain --case <ref>` |
 | FQUARRY-REF-701 (§21) | 7 | Non-public competitor material | `fquarry robot-docs refusal FQUARRY-REF-701` |
@@ -1121,20 +1121,20 @@
 
 | Code | Exit | Trigger | Scoped next command |
 |---|---:|---|---|
-| FQUARRY-REF-456 (§31) | 3 | Unobservable action-time inputs | Originating comparison's information view |
-| FQUARRY-REF-457 (§31) | 4 | Incomplete bound or evidence | Originating comparison's proof-gap view |
+| FQUARRY-REF-456 (§31) | 3 | Unobservable action inputs | `fquarry twin bound --case <id> --show-information-cut` |
+| FQUARRY-REF-457 (§31) | 4 | Incomplete bound or evidence | `fquarry twin bound --case <id> --show-proof-gaps` |
 | FQUARRY-REF-302 (§33) | 6 | Plan basis stale | `fquarry plan check --ref <ref>` |
 | FQUARRY-REF-303 (§33) | 7 | Required mandate or signatory unavailable | `fquarry desk brief` |
 | FQUARRY-REF-304 (§33) | 6 | Competing resource/exposure limit | `fquarry plan check --ref <ref>` |
 
 For 456/457 on a capital case, return `fquarry capital compare --set <ref> --as-of <cut> --explain`
-with the authorized original cut and case set. For a twin case use §31.6's scoped view. When an
-authorized card exists, offer the card reader. When the case set or card reference is withheld,
-offer the corresponding `fquarry robot-docs verb` help.
+(and for 440, `fquarry robot-docs verb capital compare` when `<ref>` is withheld). For a twin case use
+the §31.6 commands above. When an authorized card exists, offer `fquarry decision inspect --card <ref>`.
+When a reference is withheld, offer the corresponding `fquarry robot-docs verb` help.
 
 ### 27.7 Verbs and agent view
 
-- `fquarry decision inspect --card <ref> --as-of <cut>` shows permitted alternatives, bounds, flips and review.
+- `fquarry decision inspect --card <ref> [--as-of <cut>]` shows permitted alternatives, bounds, flips and review.
   With no explicit cut, use the card's pinned cut. §32 gym, §31 twin and §26 capital cards use this reader,
   with current audience checks and the existing sealed projection rules. Any gym-scoped alias resolves
   to the same registry entry, scope check and renderer.
~~~

### R2-agy_2-06 — Add explicit one-sentence rationales ("Why") on the eight `P3C` ADRs missing them

Audit of all 15 ADRs in `P3C.md` for an explicit rationale ("why") in their own paragraph or section `.2`:

| ADR | Section | Rationale status before R2 | Action |
|---|---|---|---|
| `ADR-OBL-01` | §23.3 | Present in paragraph ("so a late amendment can hold… while the old decision remains reproducible") | Keep |
| `ADR-OBL-02` | §23.3 | Missing explicit Why in paragraph (§23.2 kills verb-only permission without stating concurrency/pricing risk) | Add 1-sentence Why |
| `ADR-FIELD-01` | §24.3 | Present ("This ordering exposes missing loads and measurement drift that a copied ERP row cannot.") | Keep |
| `ADR-FIELD-02` | §24.3 | Present ("since a draft accepted by an automatic action system can have a real effect") | Keep |
| `ADR-FIELD-03` | §24.3 | Present ("A corrected ticket can change today's view and preserves yesterday's receipt.") | Keep |
| `ADR-ACCT-01` | §25.3 | Missing explicit Why (states clocks differ, not why single-effect classification prevents double counting) | Add 1-sentence Why |
| `ADR-ACCT-02` | §25.3 | Missing explicit Why (omits FA subprocess budget bottleneck vs audit-receipt authority) | Add 1-sentence Why |
| `ADR-ACCT-03` | §25.3 | Missing explicit Why in both paragraph and §25.2 (omits fabricated EBITDA from transfer markup/inventory) | Add 1-sentence Why |
| `ADR-TAX-01` | §25.3 | Missing explicit Why in both paragraph and §25.2 (§25.2 has no tax row) | Add 1-sentence Why |
| `ADR-CAP-01` | §26.3 | Missing explicit Why in paragraph (omits rank inversion from unequal horizons/unpermitted rock/omitted closure) | Add 1-sentence Why |
| `ADR-CAP-02` | §26.3 | Present ("This avoids funding a volume projection that assumes the grant it is intended to investigate.") | Keep |
| `ADR-CAP-03` | §26.3 | Missing explicit Why in both paragraph and §26.2 (omits why subtracting headline EBITDA misstates retained cash) | Add 1-sentence Why |
| `ADR-DEC-01` | §27.3 | Present ("This keeps an uncertain decision reviewable even when an expected value is unavailable.") | Keep |
| `ADR-DEC-02` | §27.3 | Present ("This preserves operational continuity across plan edits and revocation.") | Keep |
| `ADR-DEC-03` | §27.3 | Partial (omits why independent desk budgets double-spend shared capacity and unproved marks distort company scores) | Add 1-sentence Why |

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -53,7 +53,9 @@
 authority and hold epochs at the §33 commit boundary. Disturbance, available assurance, linked stock or
 plant effects, and finance intent enter the same Sim company-cell disposition. A sale, portable move or
 lease exit triggers an applicability review and preserves outstanding cases pending a documented disposition.
-The hard constraint is evaluated before any economic comparison (INV-P6, ADJ-P-5, ADJ-X8-4).
+The hard constraint is evaluated before any economic comparison, because separate permission checks allow
+concurrent actions to breach permit, assurance or hold limits or price away a legal bar (INV-P6, ADJ-P-5,
+ADJ-X8-4).
 
 **DESIGN.** Each pack maps evidence to the operation and names the fallback for held scope.
 
@@ -441,27 +443,32 @@
 reconciled dry st, lot, origin entity, stripping phase, normal-capacity hours and actual hours.
 Keep the §21 `FreightRole`, `CarrierRelationship`, `ControlTransferPoint` and `TransferTitleCutoff`
 and separate product, customer freight, carrier AP, fuel/detention, taxes and internal legs (ADJ-X4-6).
-Only the controller's approved policy interprets these facts. One effect key owns one posting mode.
-Ticket, invoice, tender, delivery, stock and payment clocks can differ.
+Only the controller's approved policy interprets these facts, and one effect key owns one posting mode,
+because classifying once per custody/contract key prevents duplicate revenue, freight or cost entries across
+asynchronous ticket, invoice, tender, delivery, stock and payment clocks.
 
 **ADR-ACCT-02 — Split simulation arithmetic from posting authority.** The deterministic pure-Rust
 fold consumes `EconomicEvent` records for multi-world scoring and labels all money `NotBookedInFA`.
 Sampled worlds are oracled against the admitted FA fixture path. FA subprocess receipts are the only
-authority for posted money in audit, conformance and the M4 company tier. Shadow uses read-only
-authorized FA evidence and review drafts. No serving identity writes a real book (ADJ-X7-2/8, §39).
+authority for posted money in audit, conformance and the M4 company tier. Shadow uses read-only authorized
+FA evidence and review drafts, and no serving identity writes a real book; this split avoids FA subprocess
+bottlenecks inside multi-world scoring while keeping audit authority strictly receipt-backed (ADJ-X7-2/8, §39).
 
 **ADR-ACCT-03 — Reconcile by external cash and lot ancestry.** Match physical custody, book cost and
 customer/carrier cash on the same frozen close cut. Preserve distinct book, management and tax bases.
 Eliminate intercompany sales and balances and remove unrealized margin from stock, including downstream
 WIP and finished goods. Release the elimination on verified external disposition. Aggregate cash must
 be invariant to internal transfer markup, presentation and allocation changes with fixed physical and
-external tax facts. Use §32's cash-and-terminal convention once per remaining claim and obligation.
+external tax facts. Use §32's cash-and-terminal convention once per remaining claim and obligation, because
+internal transfer markups or uneliminated inventory profit can fabricate EBITDA without consolidated cash.
 
 **ADR-TAX-01 — Determine tax at the applicable trigger and jurisdiction.** Register mineral, end use,
 property and interest, local election, actual transport leg, evidence, dates and rounding policy.
 Keep sales/use, severance, income, deferred and economic cash-tax schedules independently keyed.
-Unknown exemption, basis, election, utilization or taxpayer blocks an authoritative line. Allow
-explicit scenario branches for comparative cash only (E454–E465, ADJ-X7-3).
+Unknown exemption, basis, election, utilization or taxpayer blocks an authoritative line. Allow explicit
+scenario branches for comparative cash only, because aggregate sales, severance and depletion liabilities
+switch on statutory triggers, end use, situs and delivery-title facts that book accounts alone do not encode
+(E454–E465, ADJ-X7-3).
 
 ### 25.4 Types, policies and interfaces
 
@@ -764,7 +771,8 @@
 and market-absorbable supply. Price only a dated feasible path on the joint slate, with payables, royalties,
 water, haul, outlet and sustaining work attached. Require the same horizon, service and closure basis
 across projects. When systems are demonstrably repeatable and the service is comparable, an approved
-replacement-cycle or equivalent annual comparison may level unequal lives (ADJ-X7-6, IW-15).
+replacement-cycle or equivalent annual comparison may level unequal lives; otherwise unequal horizons,
+unpermitted rock or omitted closure costs invert project rankings (ADJ-X7-6, IW-15).
 
 **ADR-CAP-02 — Buy evidence and rights as staged options.** Use parcel/phase evidence and apply only current
 permissions to the operating schedule. Spend on diligence, application, construction and ramp as each stage's
@@ -778,7 +786,9 @@
 hold-separate, transition service and delayed or failed-close cases as separate dated feasible systems.
 Price only verified retained external synergies with cost to achieve and the relevant leakage, delay and
 capacity constraints. Link purchase accounting separately. Keep §21 lineage, bid-tab and competitor wall
-controls across diligence and derivatives (IW-05, P04 C01–C04, ADJ-P-8).
+controls across diligence and derivatives, because divesting a quarry or rail yard changes feasible network
+capacity, haul cost and retained liabilities in ways subtracting headline target EBITDA misses (IW-05,
+P04 C01–C04, ADJ-P-8).
 
 ### 26.4 Types and interfaces
 
@@ -990,8 +1000,10 @@
 **ADR-DEC-03 — Qualify each desk and then the integrated company.** FA-4 couples plant, commercial,
 compliance, regional capacity and finance rather than giving desks independent total budgets.
 Concurrent outcomes share the same opening state, resources and effective cutoff. The consolidated
-cash proof and terminal-mark gate are independent of the delegation proof. A reproducible workbench
-case can teach a company decision while Franchise scoring remains held (§§25, 32–33, ADJ-X3-5).
+cash proof and terminal-mark gate are independent of the delegation proof. A reproducible workbench case
+can teach a company decision while Franchise scoring remains held, because independent desk budgets
+double-spend shared capacity and unproved terminal marks can dominate multi-year company scores (§§25,
+32–33, ADJ-X3-5).
 
 ### 27.4 Shared types and comparison
 
~~~

### R2-agy_2-07 — Align §26.4 `17 CFR §229.1303(b)(3)` 10% summary guard with §14.5 separate denominators

Round 1 (`R1-cod_2-01` in `P3A.md` §14.5) updated the `§229.1303(b)(3)` 10% individual-property summary check
to bind the same registrant, fiscal year-end and qualified-person summary, evaluate **separate** company
denominators for combined measured-and-indicated resources and combined reserves, and leave materiality unknown
on a site-only perimeter. `P3C.md` §26.4 still writes `"combined measured and indicated resources or reserves as
specified"` without specifying separate denominators or site-only unknown status. Align §26.4 to §14.5.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -824,9 +824,11 @@
 A hypothetical project price or printed group total cannot qualify a parcel.
 
 **FACT/DESIGN (reporting guard).** Carry product-specific quality, owned/leased split, geography,
-regional/divisional price basis and fiscal-year-end rationale into §14's summary guard. The 10%
-property-level summary inclusion threshold is based on combined measured and indicated resources
-or reserves as specified. Separate it from the material-property qualified-person technical-report
+regional/divisional price basis and fiscal-year-end rationale into §14's summary guard. Bind the 10%
+summary materiality check (`§229.1303(b)(3)`) to the same registrant, fiscal year-end and qualified-person
+summary using separate company denominators for combined measured-and-indicated resources and combined
+reserves, leaving materiality unknown on a site-only perimeter (§14.5). Separate it from the
+material-property qualified-person technical-report
 obligation for initial disclosure or material change with the regulation's exceptions. Support published,
 QP-reviewed and scenario assumptions with their own authority (E487–E488, E665–E668, E778).
 [17 CFR §229.1303](https://www.ecfr.gov/current/title-17/section-229.1303), accessed 2026-11-28.
~~~

## Rulings challenged

None. All adjudicated rulings (`ADJ-X1..X8`, `ADJ-P-1..12`, `ADJ-R1-1..3`) are upheld; changes
`R2-agy_2-01` through `R2-agy_2-07` enforce `ADJ-R1-2`, `ADJ-R1-3`, `ADJ-X7-1..9`, and `ADJ-X8-1..5`.

## Checked and fine

Independently recomputed in `python3 -I` and verified by executing `b8_money_checks.py` (`rc=0`) and
`x7_agy2_b8_audit.py` (`rc=0`): §23.8 duty clock (`08:02 + 15 min = 08:17` unaffected by `08:20` arrival);
§24.5 X8 differencing (`100 − 60 = 40 st`); §25.8 `KAT-AGG-01..15` (including `KAT-01` `$25,500 / $18,500 /
$2,103.75 / $1,341.25`, TX half-even `$20.62` vs `$20.63`, Reg. 1628 `(c)(7)` `$1,100 − $200 = $900`; `KAT-02`
RSV/physical/by-product; `KAT-03` `$245,454.55 / $204,545.45`; `KAT-04` `−940 st` → exact `−$12,510.59` vs
literal `−$12,510.46`; `KAT-05` `$1.80 / $0.20`; `KAT-06` `$800,000 / $665,168.54 / $1,465,168.54 / $160,000`;
`KAT-07` `$34M / $160k / $1.7M / $3.25M / $1M / $160k` + CFR `$133,170.70`; `KAT-08` ARO `$1,559,023.63` to
`$5,000,000`; `KAT-09` `$140k / $520k / $660k`; `KAT-10` `$465.6k / $14.4k / −$33.6k`; `KAT-11` `$117,000`
and `$13,000` invariant across `$10/$20/$30/st`; `KAT-12` `$720k`; `KAT-13` `$98.75M / $3.75M / $95M / $405M`;
`KAT-14` `226.763703..226.781457 Mst`; `KAT-15` `$15` on `100 t × $0.15/t` and `$180k / $172k / $24k`; `KAT-16`
`65 + 111 × 73 = 8,168 B ≤ 8,192 B < 8,241 B`); §26.8 `GATE-CAP-01` DCF (`$104.07M` base, `+$5.78M` land PV =
`$109.85M`, `$114.07M` omitting day-zero `$10M`) and cutover (`+$60 − $25 = +$35`); §27.1 permit mask
(`−$2M + $6M / 1.10² = +$2.96M`); §27.4 EVSI (`P(+) = 0.38`, weighted `+$1.76M`, conditional `+$4.63M`; B3
`+$200/−$1,200` gross EVSI `$65`, accuracy threshold `6/7`, prior threshold `0.24`); and §27.8 `GATE-AUTH-06`
(`60 + 30 = 90` vs cap cut `100 → 70` leaving `10 dry st` free). All `49` `E###` anchors resolve in `MOR_CASE.md`
with all four `[CORRECTED]` entries (`E457`, `E462`, `E486`, `E775`) applied accurately, `P3C.md` has `0` lines
`> 118` columns, and Round 1's nine integrated fixes (`R1-cod_1-01..09`) were not re-proposed.
