# Round 2 review of P3B by cod_1

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-cod_1-01 | P3B:§19 | seam | major | Keep repair completion separate from authorization to put equipment back into service. |
| R2-cod_1-02 | P3B:§20 | seam | structural | Bind the actual loaded and return itineraries to dated per-leg witnesses. |
| R2-cod_1-03 | P3B:§20 | correctness | major | Measure dispatch benefit on the full offered roster, including abandoned or unserved loads. |
| R2-cod_1-04 | P3B:§21 | seam | structural | Charge customer exposure jointly and carry it from release through settlement. |
| R2-cod_1-05 | P3B:§21 | correctness | major | Bound forecast skill when outcomes disappear after the registered forecast. |
| R2-cod_1-06 | P3B:§22 | correctness | major | Prove yard headroom at every unloading or reclaim event. |
| R2-cod_1-07 | P3B:§22 | seam | structural | Drive FA-2 transfer economics through the Sim fold and a custody-linked event roster. |
| R2-cod_1-08 | P3B:§22 | correctness | major | Certify allocation bounds at the same service level and on the same support. |

## Changes

### R2-cod_1-01 — Require an obligation-backed return to service after repair

§19.4 has PartFitted and ReturnedToService but gives the reducer no separate completion state or evidence contract between them. §19.5 says a service event revises condition. Without a separate availability transition, a replay can install the part and credit the next plant hour while testing or an applicable safety hold is still open. §23.3 and §33.5 require the current instrument, hold and authority versions at effect admission. Section 56.14105 distinguishes ordinary repair from adjustments or testing that require motion and imposes a protection condition in that case. In the model that is a scoped test authorization, with ordinary production requiring its own release. [30 CFR §56.14105](https://www.ecfr.gov/current/title-30/section-56.14105)

The M1 normal-path stage is an exit in WP-14/BD-033, and M2 promotion is a capability in WP-21/BD-045. The current KILL-MAINT-PROMOTE text offers a T0 comparison when a richer card fails but is also the listed fallback if the M1 transition itself fails. A failed release guard must keep the affected asset unavailable, including in T0. The positive and held fixtures prove one part issue, a preserved hold on restart and exactly one later release on its own evidence. The same P8 stage owns the evidence.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -99,6 +99,7 @@
     InspectionObserved(InspectionRef),
     Failed(OutageRef),
     PartFitted(PartIssueRef),
+    WorkCompleted(WorkCompletionRef),
     ReturnedToService(ReleaseRef),
 }
 
@@ -149,6 +150,14 @@
 status and buffer. A committed truck-hour belongs to one assignment at a time. Meter gaps, zero denominators
 and changes in instrumentation are explicit evidence states. ADJ-X6-1/3, R2 fleet and reliability survey.
 
+**DESIGN.** Work completion may consume parts and revise condition while the asset remains unavailable.
+For repairs governed by 30 CFR §56.14105, resolve work and any narrowly scoped motion-required test
+against the applicable §23 obligation case. Bind the return-to-service evidence to asset, work order
+and condition revision. Recheck the current hold and release authority at the §33 commit. Only the
+admitted return-to-service event restores productive hours to the campaign and dispatch. Prior snapshots
+retain their own availability and outstanding duty states.
+[30 CFR §56.14105](https://www.ecfr.gov/current/title-30/section-56.14105), accessed 2026-11-28.
+
 For plant power schedules, match each demand interval to the utility billing meter, effective tariff,
 billing calendar and time-of-use band. Use demand magnitude and integration window on the tariff's own
 basis. Retain measured interval peaks and prior billing periods separately. For a simple ratchet, evaluate
@@ -229,7 +238,10 @@
 the season ends before any failure. Verify that a safety hold returns FQUARRY-REF-305 / 7, shared-slot
 contention returns FQUARRY-REF-304 / 6 and an invalid asset work window returns FQUARRY-REF-431 / 3.
 Measure lost running time on one screen-deck changeover and carry the new condition/slate revision
-after a supported CSS reset. Assert the applicable registered PX conditions under §32.
+after a supported CSS reset. Complete a repair with its safety hold still open and retry after restart.
+Require exactly one consumed part set, zero productive hours under the hold, and exactly one approved
+return when the new scoped release arrives. Include a permitted test window with zero production credit.
+Assert the applicable registered PX conditions under §32.
 
 **TARGET · GATE-MAINT-02 (M2 capability, WP-21 / BD-045).** Freeze matched windows across whole liner lives,
 shifts and abrasive domains. Compare the same feasible maintenance alternatives under T0 and a richer local card on
@@ -243,9 +255,11 @@
 Include per-plant-day CPU and the observed load factor. Target T2 only on single-site Dispatch/Campaign
 stress and bounded Shadow replay. B2 §6.6, ADJ-X1-6, ADJ-X5-1/2/5.
 
-**KILL-MAINT-PROMOTE** If the richer card loses the witnessed flip, fails on a hard guard, or overruns the
-registered evaluation budget, use the T0 availability and cover schedule. Send unresolved windows as
-range-valued alternatives and keep the relevant hard hold in place.
+**KILL-MAINT-PROMOTE** A failed M1 release or exact-replay control holds the affected asset and work
+scope pending a verified rerun. Use only independently proved unaffected or narrowed schedules.
+If the M2 richer card loses the witnessed flip or exceeds its budget, retain the proved T0 availability
+and cover schedule with existing hard holds. Carry unresolved windows as range-valued alternatives.
+Record the failed stage and any separately verified fallback under §45.3 (ADJ-R1-2/3).
 
 ### 19.9 OPEN
 
```

### R2-cod_1-02 — Bind route legality and qualification to the complete dated itinerary

Round one fixed axle and payload math. The surrounding contract still stores loaded and empty PathRefs, one route-wide evidence collection, and one combined CycleRange. §30 (LaneAssessment, INV-TWIN-6) needs a compatible dated witness for each leg and transfer. §18 qualification adds the exact lot revision, project, spec revision and cut. §23.3 can introduce effective-dated restrictions after the gate read, and §33 rechecks the relevant versions at effect admission. A gross-feasible route that enters a posted bridge after a restriction begins is a false legal result even if the vehicle leaves the gate before it begins. A route cache keyed only on the aggregate rule, equipment, gates and evidence cut can give the same answer to two different departure or payload requests.

Carry verified traversal and handoff windows, evidence revisions and observed/contractual lot proof through the M1 route path. Keep the existing Dijkstra fast path for additive cases with fixed predicates. In the timed case, check the arrival interval and inbound turn state before pruning. A lawful detour earns independently verified feasibility even if a cheaper but unsupported alternative prevents a least-cost claim. An M1 synthetic control can depart at 08:00, enter the cheap bridge at 08:25 after its 08:20 restriction and verify the independently eligible detour and directed return. Keep ADJ-R1-1's two rounding cases as they stand.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -364,6 +364,8 @@
 struct RoadRouteAssessment {
     loaded_path: PathRef,
     empty_return: PathRef,
+    itinerary: DatedTraversalWitnessRef,
+    lot_qualification: Option<QualificationReceiptRef>,
     as_weighed_limit: Claim<Pounds>,
     payable_capacity: Claim<Qty>,
     dry_capacity: Claim<DryShortTons>,
@@ -420,11 +422,15 @@
 }
 ```
 
-A candidate path minimizes the declared loaded/return cost for one equipment/load family. Nonnegative
-additive weights permit a deterministic Dijkstra with ties. Evaluate separate state or OD alternatives for
-payload, time calendars, minimum-load, queue or return-path differences. Cache by rule, right, weather,
-asset, equipment, gate and evidence cut. A missing edge weight yields unknown. Record any proved pruning
-bound and expand reverse candidates where unserved demand may be an access omission. B4 §6.4, G-TWIN-3.
+Retain deterministic Dijkstra with ties when costs are nonnegative and additive on a fixed feasible graph.
+For time- or turn-dependent routes, preserve the incoming edge and travel/arrival interval in the state
+or enumerate a bounded set of itineraries. Check loaded and empty traversal, gate and transfer windows
+against their own dated §30 witnesses. A window that straddles a restriction stays conditional until
+the traversal is bounded to a lawful interval. Use §18's exact lot, project/use, spec and cut receipt
+where the action needs qualified flow. Bind departure window, load and deployment revision, direction,
+destination use and witness cuts into the route cache. Conditions changing at admission require recheck
+under §§23 and 33. A proved feasible path may survive an unresolved cheaper candidate. Give a least-cost
+claim only with compatible bounds on omitted candidates. B4 §6.4, INV-TWIN-6, G-TWIN-3.
 
 **FACT and fixture boundary.** The ordinary federal Interstate limits are 20,000 lb for a single axle,
 34,000 lb for a tandem and 80,000 lb overall, with bridge group limits and exceptions. For table parity,
@@ -516,7 +522,10 @@
 and unavailable service. Exercise both FHWA rounding directions. The 3-axle, 9-ft tie goes down from
 42,750 to 42,500 lb, and the 4-axle, 20-ft row goes up from 55,333⅓ to 55,500 lb. Include the 68,000 lb
 consecutive-tandem exception and a one-pound false-legal mutation at a binding limit. M1 (WP-15 / BD-034)
-repeats parity and the exception predicates on the runtime route path. ADJ-X4-1, ADJ-R1-1/2.
+repeats parity and the exception predicates on the runtime route path. On the same route cut, a synthetic
+08:00 dispatch reaches a bridge at 08:25 after its 08:20 closure begins. Reject that itinerary, preserve
+a verified detour and its separate empty return, and re-evaluate on a changed departure or load.
+ADJ-X4-1, ADJ-R1-1/2.
 
 For a wider M2+ restriction-scope claim, require 0 false approvals in 299 independently chosen
 eligible-to-check restriction/route/date families. `1−0.05^(1/299) = 0.00997` is the one-sided 95% upper
```

### R2-cod_1-03 — Include unserved loads in the primary dispatch time estimand

The round-one cohort split prevents hiding losses between customer pickup and arranged haul. Inside one cohort, §20.8 still leaves the mean time denominator undefined. The allowed one-point service loss and a P90 guard permit dropping a single slow non-mandatory load, reporting only completed waits, and passing the 10-minute target. On 100 equal-window offers, 99 at 10 minutes and one at 1,010 minutes mean 20 minutes. Drop the slow load and the completed mean becomes 10 minutes. The P90 is unchanged and service shrinks by exactly one point. With a common 1,020-minute follow-up, the restricted mean on the offered cohort is 20.10 minutes for the dropping policy versus 20.00 minutes for the baseline. This should be a deterministic falsifier alongside the registered physical service and power design in WP-15/BD-035.

Predeclare the required physical service milestone and follow-up window before policy selection. Keep genuine missing observation times in a supported interval so agents cannot turn lack of visibility into speed. The score uses minutes and unserved outcomes, consistent with ADJ-X3-6. The new estimator keeps the existing cohort checks and does not confer producer savings or price any legal restriction.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -460,7 +460,11 @@
 Poisson arrivals and exponential service, use `ρ = λ/(cμ)` and `ErlangC/(cμ−λ)` h for `ρ < 1` as a diagnostic.
 Burst arrivals, blocked stages, staffing breaks and correlated service use event replay. Print all stages,
 P50/P90/P95 and their denominators, offered and on-time-in-full quantities, unserved and abandoned dispositions,
-and both yard turnaround and full round trip. B4 §6.5, X4 §2.4, §32.
+and both yard turnaround and full round trip. Register the same observable service milestone and follow-up
+duration `H` from first required staging for both policies. On the original offered roster, use restricted
+time to service `min(T,H)` in minutes, with value `H` for known unserved or abandoned loads. An unobserved
+outcome contributes a supported interval up to `H`. Qualify an improvement only on the supported bound.
+Score service and tail outcomes separately. B4 §6.5, X4 §2.4, §32.
 
 ### 20.5 Invariants and guards
 
@@ -543,9 +547,12 @@
 INT-AS-001.
 
 **TARGET · GATE-DISP-02 (M1 capability, WP-15 / BD-035).** On paired day/shared-shock blocks compare a
-registered physical 10-min advantage in overall cycle-wait/load. Require no worse P90 cycle and at most
-one percentage-point on-time-in-full loss overall and within every active cohort, with zero missed
-mandatory commitments. Preserve offered-load service, trim-back delays and carryover at the common cutoff.
+registered physical 10-min advantage in overall restricted time to service per offered load. Require
+no worse P90 cycle and at most one percentage-point on-time-in-full loss overall and within every active
+cohort, with zero missed mandatory commitments. Preserve trim-back delays and carryover at the common
+follow-up. On a synthetic 100-offer cohort with `H = 1,020 min`, the baseline serves 99 at 10 min and one
+at 1,010 min. A candidate drops the slow offer. The restricted means are 20 and 20.10 min, respectively.
+Reject the claimed improvement even if completed-load P90 and the one-point service guard pass.
 Freeze comparable P90 support and service denominators. Keep unsupported active cohorts unresolved
 and withhold the associated and all-cohort service claims. Use the sizing approximation
 `n_eff = Dm/[1+(m−1)ρ]` for `D` days and `m` observed eligible loads/day. Model clustering at analysis.
```

### R2-cod_1-04 — Charge shared buyer credit on the same head as stock and service

Round one added a credit cut to QuoteVersion and required a firm-admission recheck. It left the debited exposure and its lifecycle implicit. Two sales desks can pass the same credit snapshot while reserving independent lots and truck slots. With a $100 synthetic buyer cap and $30 already open, two $60 releases are each individually eligible and jointly create $150 exposure. The §33.5 reducer already handles joint scope and ancestor caps. Use it for credit so stock and service commit only with the eligible portion of the buyer exposure.

An accepted release can progress to shipped-but-unbilled, receivable and final cash across different clocks. If dispatch frees the original reserve before invoicing, it creates false headroom. If the invoice adds exposure with the reservation intact, it can freeze subsequent sales even after lawful fulfilment. Carry one lineage under a signed exposure policy, transition an exact slice between states and emit source events for §25 to classify. Include simultaneous release, partial, and exact retry in the WP-15/BD-035 candidate. This implements the credit predicate already in §21.4 and avoids a new work package.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -774,10 +774,17 @@
 support. Label seasonal adjustment, recycled volume and import assumptions before any market comparison.
 
 At acceptance, pin the quote terms and covered shipment dates. An index clause binds series, base
-observation, reset dates, publication lag and vintage, cap/floor and fallback. Recheck credit at firm
-admission against the exposure cut and retain the credit evidence with the commitment. If an index
-or credit input is missing, hold the affected new commitment or use an expressly authorized fallback.
-Carry accepted terms into each shipment and §25 cutoff without repricing past receipts.
+observation, reset dates, publication lag and vintage, cap/floor and fallback. A firm's credit policy
+binds debtor, any approved shared cap group, currency, effective cut and the exposure basis. At firm
+admission reserve the chargeable amount in the §33 company cell along with stock, service windows and
+any ancestor caps. Evaluate peer releases on the same debit set. An indicative offer uses no credit
+unless its terms carry an admitted explicit hold.
+
+Carry an amount by original release and unsettled slice through commitment, shipped-unbilled and open
+receivable. A transition moves the same exposure between these statuses, linking custody and §25 events.
+Discharge only the eligible amount on accounted payment, approved credit or cancellation. Recheck
+against the active head on amendment or retry. Missing index or credit evidence holds the affected
+commitment or invokes its expressly authorized fallback. Preserve the accepted terms and prior cuts.
 
 For a fixed campaign, use avoidable production/fulfillment cost plus evidenced displaced contribution
 and committed terms for the contribution floor. Retain local constrained plant-hour and inventory duals as
@@ -847,6 +854,7 @@
 | FQUARRY-REF-704 | 7 | Real quote, bid or customer-specific price prescription | `fquarry market scope --json` |
 | FQUARRY-REF-705 | 4 | Unsupported response or share claim | `fquarry market compare-actions --explain` |
 | FQUARRY-REF-706 | 7 | Suppression or lineage failure | `fquarry robot-docs refusal FQUARRY-REF-706` |
+| FQUARRY-REF-304 (§33) | 6 | Shared buyer cap exhausted | `fquarry plan check --ref ID` |
 
 For legitimate response comparisons, an `Indeterminate` result with bounds is success at the evidence
 grade under §12. Refuse a stronger claim or prohibited data path. Outputs on both paths preserve privacy.
@@ -886,7 +894,10 @@
 under the separate §32 registered denominators. B4 §§6.6/6.8, ADJ-X2-5, ADJ-P-8, C133.
 
 **TARGET · GATE-MKT-01 (M1 candidate and M2 per-lane capability).** WP-15 / BD-035 owns the M1 candidate.
-WP-21 / BD-045 owns the M2 lane receipts. Freeze a cohort of 30
+WP-21 / BD-045 owns the M2 lane receipts. In the M1 synthetic candidate, two same-clock $60 firm
+releases against a $100 buyer cap and $30 opening exposure cannot both commit in full. Admit
+one $60 release on the registered priority with $90 closing exposure. Partial shipment, invoice cut
+and exact retry preserve that exposure until a supported amount is discharged. Freeze a cohort of 30
 independent opportunity blocks and report assignment, actionable, abstained, lost support and settled
 denominators. Target ≥24/30 actionable for the operational default. Assess above-floor pricing in its
 own cohort and keep pending until independent own variation qualifies. Judge economic performance by
```

### R2-cod_1-05 — Bound own-forecast comparisons over missing outcomes

§21.4 acknowledges missing opportunities and missing outcomes, but §21.8 scores mature cohorts with a single Brier ratio and no possible-label rule for missing outcomes. §11 and §33 preserve the expected opportunity roster outside the reporter and distinguish unresolved from ineligible. Observing only easy wins can change the sign of the apparently frozen public or tenant comparison. In a two-opportunity synthetic panel, both candidate probabilities are .90, and both baseline probabilities are .50. If the only observed outcome is a win, the paired candidate-minus-baseline loss is −.24 on observed cases. Across both eligible cases it is −.24 if the other outcome was also a win and +.16 if it was a loss. A descriptive monitor can publish both quantities without implying a robust improvement or freezing the M2 exit.

Freeze the independent roster, due/grace cut and the handling of partial, canceled or never observed wins in the monitor contract. Take the extrema of paired loss differences using the same possible label per opportunity, not independently worst candidate and baseline scores. Any credible coupling among missing labels should tighten those extrema only when independently supported. This gives WP-21/BD-045 a runnable M2 monitor control without changing the separate M0 fixtures or ADJ-R1-2's monitor treatment.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -907,9 +907,15 @@
 For KA-AGG-03 (DR1:334), the year opens at `1.0M × ($20−$9) − $6M = $5M` modeled EBITDA.
 Reprice to `0.9M × ($21.60−$9) − $6M = $5.34M`, or $4.54M with a further $0.8M stranded shift
 cost. Pass both paths with explicit fixed-cost step and unchanged physical basis (ADJ-X2-3).
-At M2 (WP-21 / BD-045), score mature own forecast cohorts against frozen historical rates with
-`Brier = Σ(p−y)^2/n`. This stage reports monitor evidence under §45.3.
-Publish horizon, covered outcomes, unresolved count and sensitivity.
+At M2 (WP-21 / BD-045), register the independent opportunity roster, expected outcome and maturity cut
+before settlement. Freeze the comparator and typed rules for partial awards, cancellations, abstention
+and missing outcomes. For resolved cases report `Brier = Σ(p−y)^2/n` and paired loss differences.
+Keep still-unresolved eligible cases in the full-roster denominator. Bound their paired terms over
+each compatible common outcome `y`, using observed losses exactly. Disclose the resolved-only
+comparison, the full-roster interval and each disposition count. Suppress a directional claim when
+the interval spans zero or the forecast/comparator is missing without an admitted fallback.
+As a synthetic control, two cases with candidate .90 and comparator .50 and one observed win give
+a resolved-only difference of −.24 and a full-roster interval [−.24, +.16]. This is a monitor (§45.3).
 Hold assessed support and vintages fixed. The DOT and regional public lanes use §11's registered
 monitors and §29's support-specific transfer gates. **KILL-MKT-8Q** Retire the eight-quarter milestone
 criterion. It needs at least 24 months plus reporting lag and lacks a free matching metro series.
```

### R2-cod_1-06 — Enforce terminal peak occupancy before crediting reclaim

Round one supplied rail charge clocks, equipment turns and yard qualification. GATE-LOGI-01 still treats storage and unloading throughput as if they could be added directly. §22.4's closing ledger balances mass, but an end-of-window balance can hide a mid-window overflow. On the same 8,000-st train and 7,000-st storage fixture, a 1,000-st reclaim after unloading yields 7,000 st closing and 8,000 st peak. Advancing that same eligible reclaim before the second unload yields 7,000 st peak and exactly the same closing stock. A nominal downstream rate gives zero transient headroom unless the coupled piler/bin, truck-out slot and approved material are available when needed. Water, wrong-bin segregation and an obligation hold can invalidate a planned reclaim even though the gross terminal period balances.

§17's custody nodes and §30's stock/in-transit coverage already provide the event and parcel identity. Maintain occupancy at the bin and event grain on the documented capacity basis. Count a simultaneous unload and removal together only where the actual handling mode supports it. Specify the ordered replay in the existing M2 WP-21/BD-045 stage so the operator can see the decisive window and the safe fallback.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1111,6 +1111,11 @@
 
 For each terminal cell and event interval, `closing = opening + accepted arrivals − shipments − measured loss`
 on dry solids and water. A sealed simulated loss or measured spill has a named sink, never a balancing plug.
+Enforce the bin's occupancy cap after each ordered unload and reclaim event. Convert parcel mass to a
+volume-based cap using compatible bulk-density evidence. Held lots occupy capacity. Credit reclaim
+before the next unload only when §17 custody, §18 eligibility, §20 truck-out and §23 holds allow
+that movement in the same staged schedule. Count simultaneous unload and reclaim as one transition
+only where the handling mode proves they can occur together. Missing support holds the affected batch.
 For an enumerated demand cell, `fulfilled + outside + shortage = requested` on one use and quantity basis.
 Unknown population coverage is recorded alongside this balance. Keep outside source caps and commitments
 explicit. From §16 bring joint recipe coefficients and shared plant hours. From §19 bring availability,
@@ -1189,9 +1194,11 @@
 
 At M2 (WP-21 / BD-045), require exact dry/water closure and expected feasibility in `fquarry-logistics`
 through three independent timed controls.
-A synthetic 80-car train at 100 payable st/car brings 8,000 st against 7,000 st available storage plus
-admitted unload-throughput. The excess is 1,000 st and requires a delayed, split or refused hold under
-actual batch terms. In the late-train case, no stock can ship before acceptance. Test notice present and
+A synthetic 80-car train brings 100 st/car on a stipulated one-to-one payable/dry basis into an empty
+7,000-dry-st bin. Unload two 4,000-dry-st waves. A 1,000-dry-st reclaim after both waves leaves 7,000 dry st
+closing but breaches headroom by 1,000 dry st. The same eligible reclaim between waves yields a 7,000-dry-st
+peak and passes. Repeat with the truck-out slot held and require the excess to stay in transit or be delayed
+under the batch terms. In the late-train case, no stock can ship before acceptance. Test notice present and
 absent under the fixture's rail terms, keep an empty set reserved until its next origin availability,
 and hold a borderline lot on unsupported yard gradation. In the barge control,
 cut allowable payload or unload time with low water and show delayed or unserved remainder at the last
```

### R2-cod_1-07 — Qualify FA-2 transfer cash without depending on book admission

§22.5 says §25 posts and eliminates paired internal entries. P8 WP-21 requires simulated settlement and elimination at M2. P3C §25.3 and P5 §33.5 instead route EconomicEvent records into the deterministic Sim fold, with posted money subject to the separate §39 admission. A reader can implement the territorial yard footprint and postpone all usable cash until M4, or promote a model-side balanced journal to posted status. Either breaks the M2 evidence contract. §17's transfer receipt should be the physical anchor for each recognition purpose. The intercompany invoice, third-party carrier accrual, cash payment and external sale are separate events with different effective dates.

In a synthetic follow-on to the KA-AGG-08 price-invariance control, move 100 payable st at a $12/st original cost plus $2/st eligible inbound third-party freight. Sell 60 and retain 40. Changing only the internal transfer price from $15/st to $25/st should leave $840 in consolidated original cost of goods sold, $560 in retained stock and a single $200 carrier payment when actually settled. Carry custody into the receiving lot and check the earlier pre-payment cut, so a transfer entry cannot by itself create external cash. This adds a bounded WP-21 control on existing types, reusing KAT-AGG-11's lot-following idea without moving GATE-ACCT-02 or the M4 book gate.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1144,7 +1144,11 @@
   Keep each set encumbered until the evidence supports its next origin availability. A future
   empty return can support conditional planning on an explicit schedule.
 - **INV-LOGI-3** Internal transfer price changes leave same-basis external contribution invariant with
-  identical physical, tax and outside transactions. §25 posts and eliminates paired internal entries.
+  identical physical, tax and outside transactions. Bind both entities' transfer facts and downstream
+  lot ancestry to the §17 custody effect. Stage separate §25 economic effects for eligible inward
+  freight, internal receivable/payable, external recognition and actual settlement on their own clocks.
+  At M2 the Sim fold reconciles paired eliminations and remaining lot cost as `NotBookedInFA`.
+  Use §39's separately qualified receipts for posted claims.
 - **G-LOGI-1** An unknown through-leg excludes firm fulfilment. A public topology claim stays within
   the independently assessed segment/use support. A contract right can be unavailable despite topology.
 - **G-LOGI-2** No grant from an invalid certificate. Each solver result declares feasible objective and
@@ -1197,6 +1201,12 @@
 cut allowable payload or unload time with low water and show delayed or unserved remainder at the last
 mile. Include a ship-to-yard replay under GATE-TWIN-05, with historically correct North Troy, Dallas and
 Frisco candidates and an alternate-feed removal/replacement test. ADJ-X6-5/6, B4 §§6.4, 6.8, C131–C132.
+
+In the M2 transfer control, 100 payable st at $12/st original cost carry $2/st eligible inbound freight.
+Sell 60 st and retain 40 st. At $15/st and $25/st internal transfer prices, require $840 in consolidated
+cost of external sales, $560 in retained stock, and zero external cash from the intercompany transfer.
+One $200 carrier payment enters cash only at settlement. Replay receipt and payment cuts and exact retry,
+with unchanged lot ancestry and the `NotBookedInFA` disposition (§25, KAT-AGG-11).
 
 **TARGET · GATE-LOGI-02 (M0 oracle exit and M2 solver capability).** Run 12/12 fixed tiny oracle families
 at M0 (WP-10 / BD-021) for signed balances, ties, capacity, co-products, storage, batch, shortage, scales,
```

### R2-cod_1-08 — Verify allocation bounds on identical service and candidate support

§22.4 reports a continuous lower bound L and U_int−L. It leaves the constraint and objective scope of L implicit when a batch enumeration or sparse solve omits candidates. An exact solution on the restricted graph is an upper bound for full minimization if it passes full feasibility, but its lower bound does not automatically transfer. In a synthetic single-period case with a 100-dry-st fixed service target and two admissible $5/st and $8/st full-capacity lanes, a restricted solve on the second lane gives L=U_int=$800. The full-scope optimum is $500. A zero-gap certificate for the reported whole comparison is false. The same scope error occurs when the compared runs silently price different shortage/service levels. §30 G-TWIN-3 already limits pruning to a proved scope, and ADJ-X4-2 requires an independent continuous bound.

Bind each bound to its objective, accounted service scope and the full eligible or conditionally modeled graph cut. Require exclusion evidence for omitted alternatives or an actual relaxation that lower-bounds the full registered problem. A separately checked schedule remains usable with conditional bounds when the full proof is missing, which preserves the capped solver fallback. The two-lane failure belongs in the M2 WP-21/BD-045 solver extension and does not alter the 12/12 M0 oracle denominator.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1081,6 +1081,7 @@
     outside: Qty,
     shortage: Qty,
     unknown_or_excluded: Vec<CoverageItem>,
+    objective_scope: AllocationObjectiveRef,
     bounds: ObjectiveBounds,
     discrete: Option<ExecutableLoadSchedule>,
 }
@@ -1125,12 +1126,17 @@
 schedule. Reject negative mass, shortages that hide violated obligations, and scaled arithmetic overflow.
 On return, independently check unscaled balance, mode/lot integrality, axle payload and physical calendar.
 
-For continuous minimization, `g=(U−L)/max(1 USD, |U|, |L|)` for feasible `U` and an independently valid
-lower bound `L`. Aim for `g≤10⁻⁴`. An actionable integer schedule has its own feasible cost `U_int`.
-Report `U_int−L` as the discrete gap bound in USD. Show the paired continuous-to-discrete cost change
-`U_int−U` with the continuous optimality gap. Check the discrete gap
-against the registered decision margin and all hard constraints. A rounded solution gets no credit on
-the LP certificate alone. ADJ-X4-2, X4 §2.2, B4 §6.8.
+Freeze the allocation objective with the graph cut, service commitments and target, allowed outside
+supply, eligible lot/slot support, and treatment of shortage. Compare costs on that same service and
+shortage basis. Bind any candidate exclusion to the relevant scope and proof under §30 G-TWIN-3.
+
+For continuous minimization, `g=(U−L)/max(1 USD, |U|, |L|)` for admissible `U` and independently verified
+lower bound `L` on the registered full problem. Aim for `g≤10⁻⁴`. An actionable integer schedule has its
+own feasible cost `U_int`. Report `U_int−L` as the discrete gap bound in USD on the same objective.
+Report `U_int−U` as the change against the reported continuous incumbent. An enumerated subset can
+yield a feasible incumbent. A lower bound on that subset has only the subset's scope, unless exclusion
+or relaxation evidence covers the omitted alternatives. Where full scope stays unresolved, return the
+checked schedule and conditional bounds. Verify integer feasibility separately. ADJ-X4-2, X4 §2.2, B4 §6.8.
 
 ### 22.5 Invariants and guards
 
@@ -1207,6 +1213,9 @@
 An admitted continuous sparse result requires `g≤10⁻⁴` ($100 at a $1M denominator) and a valid primal
 in original units. The discrete solution must preserve hard constraints and fit the registered margin
 after its gap. Include a rounding adversary with two products trying to spend the last truck slot.
+For a synthetic 100-dry-st service target with admissible $5/st and $8/st lanes of sufficient capacity,
+an $800 lower bound derived on the $8/st lane alone fails for the full graph, whose best cost is $500.
+Verify the $800 schedule separately and withhold whole-graph optimality absent a compatible bound.
 ADJ-X4-2, X4 §2.2, B4 §6.8.
 
 **KILL-LOGI-FIRM** False service certification or missing rights disable firm coverage for the affected
```

## Checked and fine

All ten P3B gates match their 16 registered rows in §45.3 (six M0, five M1, five M2). All nine distinct
in-part WP/BD references resolve to their §46–47 owners, and the referenced twin and runtime stages have
their own receipts. The two FHWA rounding directions and consecutive-tandem exception agree with the official
table and rule. Independent `python3 -I -c` checks reproduced the cube-out, haul/capture, energy-intensity,
ratchet, freight alternatives, affiliate margin and terminal break-even arithmetic, including the
$30.40/$35/$28 per payable st comparison and 750,000 st/yr threshold. The patches add fixture requirements.
All eight apply individually and in order to a scratch copy. [FHWA Bridge Formula Weights](https://ops.fhwa.dot.gov/FREIGHT/publications/brdg_frm_wghts/bridge_formula_all.pdf) ·
[23 CFR §658.17](https://www.ecfr.gov/current/title-23/section-658.17)
