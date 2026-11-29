# FrankenAggregates — deep review and proposed revision plan

**Reviewed on:** November 28, 2026  
**Source:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`, 10,878 lines, 124,229 words  
**Source SHA-256:** `778c057e4365cd0e0cb1593153d4397fbec31214558f6e32eca16bb752b7c640`  
**Disposition:** proposed revisions and extensions; the source plan and repositories have not been changed.

## Executive judgment

The ambition is justified. The strongest version of this project is an enterprise decision and experimental-science platform: it understands material, equipment, people, commitments and cash; proposes feasible actions; identifies the evidence that could change a decision; and learns which interventions actually improve an operator's outcomes. The national public twin, private site twin, sealed gym, materials corpus and accounting bridge are complementary parts of that platform.

The plan already contains unusually strong work on units and bases, coproduct economics, information timing, source support, nonanticipative policies, full-set directional bounds, lot genealogy, business-effect identity, independent opportunity rosters, hidden-world custody and accounting continuity. Those are valuable architectural assets. A generic critique asking for uncertainty, a human in the loop, provenance or a digital twin would miss how much is already specified.

I found several definite mistakes and internal inconsistencies, plus a larger set of contracts that should become more explicit before implementation. The clearest immediate corrections are the ascending-bin/lower-triangular crusher convention; the claim that same-method clay indicators are extensive; lifetime alpha accounting changing from claim family to policy; a confidentiality enum that cannot express simultaneous restrictions; the royalty calculation using a reserve share as a production share; the BD-044 self-dependency; and the missing mirror registry in the assembly inventory. The blast prose is more precise than its proposed executable certificate, which loses decisive timing and measurement semantics.

The deeper issue is composition. A correct local rule can become misleading when joined to another subsystem. Marginal confidence intervals do not automatically form a jointly valid world set. A pool of null simulations does not establish validity in every null regime. Eligible mass does not establish that the material is reclaimable before a promise expires. A future production plan does not possess an actual lot-release test. A balanced, exactly reproduced journal does not prove the original transaction was classified correctly. A robust optimizer can invent impossible adverse paths if it loses persistent cross-time dependence.

The revision should make those compositions explicit while expanding the useful positive paths. The largest opportunities are: tenant-private calibration; operator-run causal experiments; optimization of downstream concrete/asphalt performance; experimental design that prices actual measurement operations; process-topology and capital-portfolio synthesis; real model-in-the-loop confirmation; an executable circular-materials business; and a practical decision cockpit shared by people and agents. Together these would make the system substantially more capable than a simulator plus an audit framework.

This review contains **55 detailed revision items** and **eight integrated flagship extensions**. They are deliberately classified as corrections, incomplete contracts, clarifications or ambition increases. An item is not an allegation of an implemented bug merely because it contains a failing synthetic example. Each counterexample identifies what the revised contract or its acceptance evidence must exclude.

## How the review was performed

The review covered all 47 numbered sections and Appendices A–J, with parallel specialist reading of physical engineering, business/accounting, and inference/gym design, followed by skeptical cross-review. Apparent omissions were searched across the complete attachment before being retained. The final wording incorporates cases where a second section already supplied part of the answer.

Read-only GitHub inspection covered the load-bearing runtime, simulation, mining and accounting references. The review inspected source and manifests; it did **not** run or qualify the future aggregates implementation, build every sibling repository, or reproduce the research scripts and verification ledger absent from the attachment. Exact arithmetic counterexamples and the registry omission were independently recomputed. External factual corrections use primary sources, with URLs alongside the relevant finding.

Two important evidentiary limits remain. First, the historical FrankenSim and FA pins could not be resolved through the connected repositories even though accessible current revisions could be read. That is an observed reproducibility limitation, not proof that the historical local work was wrong. Second, the attachment references a substantial companion evidence corpus that was not included. Claims depending on that corpus remain reported premises until the proposed evidence bundle is available.

**Priority definitions:** P0 means correct the contract before claiming the affected capability or guarantee; it does not mean halt unrelated development. P1 means an important interface or capability to address before its associated release. P2 means a valuable extension or clarification that can be staged. Architectural items A01–A14 use equivalent milestone-based priorities in their bodies. Several deliberate expansions require changing the plan's current scope; that is a proposal to raise ambition, not a finding that the current scope contradicts itself.

## Highest-priority changes

| Item | Change | Why it is load-bearing |
|---|---|---|
| P01 | Resolve size ordering and triangular solve direction | The wrong recurrence loses mass in an exact two-bin example. |
| P03 | Give each quality property its own mixture law | Matching test methods do not turn sediment ratios or plasticity into additive masses. |
| P04 | Preserve blast timing, measurement basis and authorized method in certificates | The executable object must be capable of checking the rule named in the prose. |
| I01 | Use one claim-family identity for lifetime error spending | Policy revisions must not restart the testing budget. |
| I02–I03 | Separate numerical proof, set coverage and null-family validity | These are different guarantees with different failure events. |
| I06, I14 | Compose confidentiality rules and resolve tenant-calibration scope | A private source may carry several restrictions; a private Sim is not automatically public. |
| P13 | Remove the unsupported leased-ton royalty estimate | Leased reserve share does not identify annual royalty-bearing shipment share. |
| A01–A02 | Repair the bead dependency cycle and registry inventory | The implementation handoff fails its own mechanical rules. |
| A03 | Publish the frozen plan-evidence/build bundle | Load-bearing historical checks must be independently reproducible. |
| A04–A07 | Close wire exactness, durable storage, hiding commitments and build-independence contracts | Correct domain mathematics needs trustworthy transport, persistence and evaluation. |
| B03, P08–P09 | Represent driver state, reclaimable stock and pending future production | A physically legal quantity or truck is not by itself an executable delivery commitment. |
| B05–B07, B13 | Complete receivable, quality-incident and accounting-evidence lifecycles | Value and obligations continue after dispatch, invoicing and a successful bridge posting. |

## What should be preserved

Preserve the separate dry-solids/water accounts; OD/SSD/wet and short-ton/metric-ton bases; physical lots shared across SKUs; source approval versus actual lot acceptance; joint coproduct cash; return-route and axle feasibility; common information and nonanticipative recourse; full-set proof rather than sampled-world proof; independent offered-opportunity denominators; honest missing and inconclusive outcomes; immutable original evidence plus explicit corrections; unknown posting outcomes; external cash versus bookkeeping entries; and the boundary between a benchmark score and real authority.

Preserve the existing recognition that selected operator adoption is observational concordance rather than causal uplift. Preserve actual changeover work windows and the independent physical-calendar check. Preserve the serial kernel as a reference and the already-planned cross-world parallelism. Preserve the rule that a noisy survey residual cannot automatically manufacture a spill, theft or write-off. Preserve the source-specific scope of legal and measurement rules. The proposals below strengthen the useful interfaces around these choices.

The review also deliberately rejects an initially suspected error: Vulcan's $124.6 million production-stripping disclosure is an annual cost included in inventory produced, not a year-end inventory balance. The remaining caveat is the produced-versus-shipped denominator and timing. That is distinct from the verified leased-reserve/leased-production denominator mistake.

## Report structure

1. Physical engineering and material-state revisions — P01–P13.
2. Inference, evidence and gym revisions — I01–I11, I13–I14; the causal study proposal is consolidated into B15 and Flagship 2.
3. Commercial, accounting and enterprise revisions — B01–B15.
4. Architecture, reproducibility and delivery revisions — A01–A14.
5. Eight flagship extensions, cross-domain acceptance season, proposed replacement clauses, implementation sequence and verification limits.


## I. Physical engineering and material state

### P01 — Resolve the triangular-order contradiction before implementing the crusher

**Classification:** definite mathematical/interface inconsistency. **Priority:** P0 for T1 admission. **Confidence:** high. **Locations:** §16.3, lines 2009–2019; `SizeGridSpec`, lines 2046–2049; Appendix D.3, lines 9919–9926.

The plan specifies strictly ascending size apertures, column-vector feed, and a mass-conserving breakage matrix whose columns describe the daughters of each parent class. It then calls the Whiten transfer matrix lower triangular and proposes a lower-triangular recurrence. With ascending sizes and breakage only to equal or smaller particles, the breakage matrix is **upper triangular**. Lower triangular is correct after ordering the working coordinates by decreasing size. The plan needs to state that permutation explicitly rather than rely on two incompatible conventions.

The closed form itself is correct:

\[
x=Cf+CBx,\qquad p=(I-C)f+(I-C)Bx=(I-C)(I-BC)^{-1}f.
\]

Here is an exact two-class counterexample in ascending order `[fine, coarse]`:

\[
B=\begin{pmatrix}1&1/2\\0&1/2\end{pmatrix},\quad
C=\operatorname{diag}(1/4,4/5),\quad f=(0,100)^T.
\]

Solving coarse before fine gives `x=(200/9,400/3)` and `p=(200/3,100/3)`, conserving all 100 units. A forward recurrence in ascending order treats the not-yet-solved coarse contribution as zero, gives `x=(0,400/3)`, and emits only `250/3 = 83.333…` units. This recreates exactly the kind of boundary mass loss that lesson L22 is intended to prevent.

**Proposed revision:** keep the external size grid ascending if useful for cumulative passing curves, but specify a canonical decreasing-diameter permutation for all triangular solves, store its digest, and map outputs back. Alternatively use upper-triangular back substitution directly. Require `B_ij=0` whenever the daughter diameter exceeds the parent diameter, and check column sums over pan and overflow as well as named bins. Preserve the visible bypass term.

**Acceptance:** the above exact fixture; arbitrary reordering of input class IDs; zero classified feed; positive and unforced trapped classes; an independently solved dense system; and a mutation that flips the solve direction. Compare individual bin masses, external closure and circulating load, not only total mass.

**Repository evidence:** current accessible FrankenSim `circuit.rs` at full SHA `986403454878a41ae315d4b88664c863264c00d8` explicitly sorts classes by decreasing diameter before its recurrence. Its implementation is therefore a useful ordering example, even though its grinding model remains unsuitable as a drop-in Whiten adapter. The historical plan pin could not be fetched; see A03.

Source: [GitHub source](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-material/src/comminution/circuit.rs)

### P02 — Replace the universal cone-feed limits with equipment/application cards

**Classification:** overgeneralized factual claim with a potentially restrictive design consequence. **Priority:** P1. **Confidence:** high. **Location:** §16.1, lines 1958–1963.

The statement that Metso “caps cone feed at 0% −5 mm and ≤3% moisture” promotes a handbook recommendation to a universal physical limit. Metso's current engineering discussion explicitly distinguishes product ranges and says GP Secondary cones can handle some fines. Its manufactured-sand guide varies admissible moisture with application, feed curve and cavity; the same guide describes differing CSS adjustment behavior across GP and HP designs.

**Proposed revision:** represent the handbook entry as an edition-scoped recommendation for its named application. Define `EquipmentOperatingEnvelope` by manufacturer/model, chamber/liner, eccentric throw, speed, CSS, feed size curve, free moisture, clay response and operating mode. Distinguish a mechanical hard limit, an empirical operating envelope and a vendor recommendation. Only the first two can support a categorical physical refusal, and each needs its own support. This increases useful scope while retaining disciplined extrapolation.

**Acceptance:** the same feed can pass one supported machine/application and fail another; missing model-specific support returns a bounded scenario rather than invoking a universal `0% fines` rule. A cone family that requires an empty cavity for CSS adjustment must incur its supported transition, while an admissible under-load adjustment has a different transition contract.

Primary sources:

- [Primary source](https://www.metso.com/insights/blog/aggregates/selecting-cone-crusher-chamber/?r=3)
- [Primary source](https://www.metso.com/globalassets/aggregates/brochure-manufactured-sand-application-guide-en-4920.pdf)

### P03 — Remove “clay indicators” from the extensive-additivity rule

**Classification:** definite rule-level semantic error. **Priority:** P0 for material acceptance. **Confidence:** high. **Location:** §18.3, lines 2507–2527, especially line 2512.

Rule 2 groups ASTM C117 fines and “clay indicators” as extensive on a common method. A matching method is necessary for combining observations, but it does not establish an additive mixture law. C117 washed-fines mass can be added with the compatible dry-mass denominator. Sand Equivalent is a sediment-height ratio under a prescribed test; plasticity and other clay response measures likewise cannot be assigned a dry-mass weighted average merely because the methods match. The later false-friend ban between Sand Equivalent and MBV does not fix same-method blending.

**Proposed revision:** enumerate individual property laws. Keep `WashedFineDryMass` extensive. Keep mineral-specific clay mass extensive when actually measured as mass. Give Sand Equivalent, plasticity, organic response and analogous test results separate non-additive defaults. MBV may have an admitted response law only when its specimen preparation, denominator and interaction assumptions are demonstrated. A calibration may permit prediction within a witnessed blend envelope; it should never arise from a property-name category.

**Acceptance:** a 60/40 blend of C117 results still returns the correct 14% fines in the existing fixture. The same blend using Sand Equivalent values must not silently return their mass-weighted average as an acceptance result. The result should request a blend test or use an explicitly admitted model. Unit tests should also distinguish a measured clay mass from a clay-sensitive index.

**Why this is more than terminology:** an agent could choose the cheapest combination of two unsuitable sands based on a fabricated linear cleanliness value and then pass the release gate. The framework correctly rejects that behavior for LA abrasion and ASR; clay indices need the same rigor.

Primary source: WSDOT's T176 procedure defines the numerator and denominator as sand and clay readings and specifies sedimentation/reading rules: [Primary source](https://wsdot.wa.gov/publications/manuals/fulltext/M46-01/t176.pdf)

### P04 — Make blast certificates represent the rule they claim to check

**Classification:** under-specified certificate with explicit incorrect simplifications. **Priority:** P0 for blast fixtures. **Confidence:** high. **Locations:** §15.1, §15.3–15.5, lines 1753–1762, 1790–1797, 1813–1827 and 1858–1869.

The plan correctly says the coal rule is a synthetic reference and does not automatically apply to quarries. Keep that boundary. The remaining issue is that even the named reference cannot be faithfully checked by the proposed record.

`charge_per_delay_lb` is a scalar. The reference rule's quantity is explosives detonated in **any 8-millisecond period**, which is not necessarily the largest charge attached to a nominal delay label. Two charges 4 ms apart can each lie below a scalar threshold while their combined charge within an 8-ms window exceeds it. Delay uncertainty can matter as well. A maximum can be accepted as a certified derived field, but the certificate must bind the underlying timing/charge record and its calculation.

The prose in §15.1 already distinguishes the relevant airblast measurement bases. The executable `max_airblast_db` field nevertheless discards those decisive semantics: low-frequency cutoff, flat versus C weighting, response convention, calibration and any required approval. A dBC slow measurement is not interchangeable with a flat peak measurement. Flyrock checks in the text mention half-distance and the permit boundary, but the same reference also includes the controlled area. Finally, INV-BLAST-2 permits exceeding the baseline scaled-distance charge if a calibrated curve is witnessed. The selected instrument must explicitly authorize the alternative method; fitted data alone do not grant the exception.

**Proposed revision:** create a typed `BlastRuleMethod` union, a derived charge-window certificate, `AirblastMeasurementBasis`, per-axis vibration/frequency evidence, controlled-area geometry and method-specific authorization. Have each dated instrument select the applicable branch. Preserve distinctions between a prediction bound, a measured result and an authorized criterion. Replace the claim that lowering charge per delay necessarily increases drilling cost with a conditional result of a model that also permits timing/decking and other admissible changes; charge per delay and total powder factor are different controls.

**Acceptance:** two individually acceptable charges in the same rolling window must fail the combined test; identical dB numbers on incompatible measurement bases must not compare; an unapproved alternative curve must not override the base method; control-area flyrock failure must be caught even when the dwelling and permit-boundary checks pass. Keep the existing instrument applicability negatives.

Primary source: [Primary source](https://www.ecfr.gov/current/title-30/chapter-VII/subchapter-K/part-816/section-816.67) . Relevant distinctions are in (b), (c), and (d)(2)–(4). These observations concern faithful implementation of the plan's own synthetic reference, not a claim that the coal rule applies to an aggregate site.

### P05 — Make water a coupled site system, not just a wash-recipe balance

**Classification:** major physical-model extension required by the intended operating scope. **Priority:** P1. **Confidence:** high. **Locations:** §16.3–16.5, lines 2028–2034, 2086–2091 and 2104–2115; §14.4 line 1646; §23.3 lines 3999–4003.

The plan already closes process water and explicitly mentions stormwater/dewatering in obligations. It does not yet specify the physical transitions linking rainfall, runoff, groundwater inflow, pit sumps, pumping, clean/process-water segregation, ponds, recycle and stored product water. A legal limit and an algebraically closed recipe are insufficient to infer that a plant can operate through a wet week or a drought.

A simple synthetic counterexample: 50 mm of rain over a 10-ha contributing catchment with an explicitly assumed runoff coefficient of 0.8 brings `0.05 × 100,000 × 0.8 = 4,000 m³` into the receiving system. A pond with 2,000 m³ spare headroom cannot remain feasible just because the process recipe withdraws and returns equal water. Conversely, groundwater inflow can create both a pumping obligation and a usable source; it should not be assumed equal to a permitted withdrawal statistic. USGS explicitly distinguishes dewatering from beneficial mining withdrawals.

**Proposed revision:** add `SiteWaterNetwork`, catchment and stage-storage curves, dynamic sump/pond levels, inflow scenarios, pump curves and outages, storm bypass segregation, evaporation/seepage, and dated withdrawal/discharge permissions. Treat unknown hydrogeology as structural scenarios, not a national point estimate. Couple pumping energy, depth-dependent extraction accessibility, dust-suppression water, product drainage and winter constraints to the existing campaign and maintenance interfaces. A coarse bounded water model can serve the first site; this does not require a full groundwater PDE solver before the wedge.

**Acceptance:** a closed-process-water recipe must still fail a storm-headroom case; a pump outage can block an extraction phase without inventing lost reserves; wet product drains water without losing dry mineral; alternative storage/pump configurations must change feasible campaigns and cash on the same weather realization. Meter withdrawal, recirculation and dewatering separately.

Primary source for the external inflow/distinct-water-use premise: [Primary source](https://www.usgs.gov/mission-areas/water-resources/science/mining-water-use) . The storm counterexample is an explicit dimensional calculation, not an empirical site claim.

### P06 — Add hydraulic separation capacity and water quality to the pond model

**Classification:** physical completeness gap distinct from P05. **Priority:** P1. **Confidence:** high. **Locations:** ADR-WASH-01 and `WashPondState`, lines 2028–2034 and 2086–2091.

Water volume, settled dry fines and bulk consolidation density are useful storage variables, but they cannot establish that recycle is sufficiently clarified or that fines settle before the return flow is reused. Two ponds can have identical working volume and accumulated solids while differing greatly in effective surface area, short-circuiting, influent size/mineral distribution and achievable clarification. A larger empty volume is not a certificate of acceptable effluent.

**Proposed revision:** add suspended-fines inventory by relevant size/mineral classes, supported settling/partition response, hydraulic loading and short-circuit/bypass parameters, clarified-return quality, sludge consolidation/rehandle, and filter/thickener cycle capacities. Treat flocculant dose and residual chemistry as explicit additions with cost, provenance and admissible support. Preserve product-fines versus water-quality tradeoffs rather than assuming all removed fines settle instantaneously. An empirical `WashTreatmentEnvelope` is enough for T0 if it is defined over those inputs and challenged outside them.

**Acceptance:** two states with the same pond volume but different turbidity/settling states produce different admissible recycle rates; a conserved but overloaded wash circuit refuses or derates; changes in clay response alter clarification and product outcome without changing conserved mineral mass. Independently check solids and water through filter-press cycles, retained cake and cleaning periods.

Primary research support: the quarry-specific study [Primary source](https://pmc.ncbi.nlm.nih.gov/articles/PMC12251051/) investigates flocculation and settling behavior rather than treating conservation alone as purification. General surface-mining sedimentation mechanics are documented at [Primary source](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=9101OLC6.TXT) . These sources support the model dimensions, not universal coefficients.

### P07 — A campaign LP must produce a physically realizable mode schedule

**Classification:** interface and acceptance specificity; not evidence that the plan omits changeovers or permits an infeasible executable schedule. **Priority:** P1 before campaign execution. **Confidence:** high in the mathematical requirement, medium that a new abstraction beyond the intended schedule validator is needed. **Locations:** §16.3/16.4 and Appendix D.4; §19.3/19.4; §22.4 lines 3820–3832.

The LP permits continuous hours in each regime with `Σ h_k ≤ H`. Section 19 correctly records screen-deck changeovers and CSS resets, and §22 correctly observes that batches and equipment cycles destroy pure network structure, permits schedule-family enumeration and explicitly requires an independent physical-calendar check. These requirements can encompass the correct implementation. Make their plant-boundary witness explicit: the **chosen sequence**, its initial configuration and mandatory transition occupancy must be checked before LP hours become an executable campaign. Merely removing already scheduled maintenance windows before the LP would not prevent selection of a combination that creates an additional unscheduled transition. This is an adversarial test for the existing intended validator, not a demonstrated implementation defect.

Toy case: an 8-hour shift can make A or B at 100 dry st/h, with demand of 400 st for each. The relaxed LP returns 800 st. A required 2-hour A-to-B changeover leaves at most 6 production hours if both products are made, hence at most 600 st. Both the original fractional plan and its individual slates can pass every conservation test while the shift is impossible.

**Proposed revision:** add a mode-transition automaton: starting configuration, allowed transitions, time/resource cost, startup/transient product disposition, minimum campaign size and any machine-specific under-load changes. The M1 solution can enumerate a small legal sequence family, solve the continuous allocation within each, and independently replay the winning sequence. Larger cases can use MIP, constraint programming or decomposition behind the same certificate. Label LP duals as values of the relaxation or of a fixed admitted sequence; do not interpret them as marginal values across discrete schedule changes.

**Acceptance:** the two-regime example must not return 800 realizable tons; a plan that resets to a previous configuration pays the second transition; plant, crew, loader and lab constraints must be checked on the emitted schedule. Retain an independently feasible schedule if an advanced solver times out.

### P08 — Separate physical stock from stock that can be reclaimed on time

**Classification:** state/dispatch interface gap. **Priority:** P1. **Confidence:** medium-high. **Locations:** §17.3–17.4, lines 2290–2315; §16 lot allocation and §19 fleet/work windows.

The plan correctly adds pile layers and segregation variance. It still equates an eligible physical lot balance with `available_free(l,k)` without defining a reclaim frontier, access path, live/dead storage or required rehandle. Loader availability does not prove access to a particular layer. This matters for both quality and service: selecting a convenient inventory label cannot excavate a buried layer or avoid mixing at the interface.

**Proposed revision:** add `ReclaimableInventoryView` derived from the pile revision, allowed reclaim method, accessible faces/layers, loader geometry and rates, hold boundaries and planned rehandles. Use conservative empirical access fractions for T0; geometry can refine them later. Model contamination/segregation through the actual reclaimed parcel, then re-evaluate its lot revision. In the campaign, physical tons and accessible tons must be separate constraints.

**Acceptance:** bury 100 st of qualified material under 50 st that needs a separate destination. A 100-st immediate promise cannot use the buried quantity unless the rehandle, destination and time are feasible. The transformation must conserve both layers and create the appropriate new mixture or preserved-lot ancestry. A FIFO or perfect-mixing assumption must be named and challenged rather than silently built into the simulator.

This connects deposit/plant and loader state to the source-grounded geometry machinery; it does not require claiming centimeter-level stockpile truth from public imagery.

### P09 — Distinguish future production promises from lot release certificates

**Classification:** circular interface risk. **Priority:** P1. **Confidence:** medium-high on the need for a more explicit manufactured-lot contract. **Locations:** §16.3–16.5, §18.5 lines 2607–2610, §20.3 and Appendix D.4.

Section 22 already permits conditional ATP for scheduled arrivals. The unresolved seam here is manufactured future lots with pending assays and acceptance. The LP includes production that becomes available in future periods. Its flows must be zero unless §18 certifies the physical lot eligible, and `INV-QUAL-1` allows reservation only for a `Pass` on the exact dated use. For a not-yet-produced lot, the actual sample and project acceptance evidence may not yet exist. If interpreted literally, this makes prospective production planning circular; if bypassed informally, it leaks forecast quality into actual release authority.

**Proposed revision:** introduce three separate objects: a source/process-based production capability certificate, a capacity-backed and explicitly conditional promise, and an actual lot shipment-release certificate. Bind expected production/assay/acceptance lead times and the fallback to a promise. Reserve future plant capacity without pretending that a future lot has already passed. When the lot exists, transform its contingent commitment into a physical reservation only through the ordinary dated qualification gate. Show the distinction to both commercial and dispatch agents.

**Acceptance:** a scheduled lot can contribute to a conditional capable-to-promise result while remaining unreleasable. A late or failed assay consumes the real delay and triggers the recorded fallback; it never rewrites the earlier claim as though acceptance had been known. Two promises cannot spend the same future capacity. Existing eligible stock can still support the ordinary immediate reservation path.

This expands the usefulness of the system while keeping the stringent release rule intact.

### P10 — Preserve sufficient material state; a processing-stage label is not a shape measurement

**Classification:** lossless cross-domain state contract needs clarification; the shown schema is illustrative. **Priority:** P1 for richer plant models. **Confidence:** medium-high. **Locations:** `StreamComposition`, `ConditioningStage` and `ProcessRegime`, lines 2050–2066; §18.3 moisture/shape laws.

Tracking the last processing stage is an improvement over a size-only model, but that label alone is not sufficient physical state. This finding concerns the shared stream interface, not a claim that the plan intends to ignore its existing §18 property and water distinctions. Different particles leaving the same stage and size class can retain different shapes because of feed history, velocity, chamber and wear. A second pass through a VSI can change morphology even if the nominal size bin and last-stage enum remain unchanged. The same issue appears in moisture: §18 correctly distinguishes absorbed, free-surface and slurry water, while the proposed shared `StreamComposition` stores only total water. Total mass remains enough for a truck-weight calculation but not necessarily for screen blinding or effective concrete water.

**Proposed revision:** supplement process provenance with a compact admitted material-state descriptor: method-specific shape/texture distributions or sufficient statistics by size class, mineral/material fractions where relevant, and separated water reservoirs with supported exchange laws. Preserve explicit `Unknown` states when the extra information is not measured. Use mode-specific T0 envelopes without pretending the enum uniquely predicts the property. Plant transitions should update actual state and provenance independently.

**Acceptance:** two streams with identical PSD and last-stage labels but different supported shape distributions must retain distinct D4791 or downstream-workability outcomes. Two streams with equal wet mass but different absorbed/free-water partitions must have equal payload and potentially different processing/demand behavior. Reprocessing in the same stage must be capable of changing morphology without relabeling it as a new size distribution.

Primary research context: [Primary source](https://research.chalmers.se/publication/92345) separates size and shape models and identifies multiple process parameters affecting shape. This does not provide a universal local calibration, which must remain evidence-gated.

### P11 — Close conservation globally, not only within each event's tolerance

**Classification:** numerical design risk and possible gym exploit. **Priority:** P1. **Confidence:** high as a general compositional risk; no implementation is alleged. **Locations:** `INV-P9`, §16.5 and §17.5; repeated tolerance `max(0.001 kg, 1e−8 × largest term)`.

A tolerance is an error allowance, not a proof of conservation under arbitrary composition. If every transform can create a small positive amount while staying inside its local allowance, repeated splits, transfers, recirculation or reconciliation can accumulate systematic inventory. A million-kilogram matching term permits 0.01 kg at that boundary. A sequence of 100,000 accepted +0.009 kg residuals accumulates 900 kg even though every local check passes. This is a deliberately adversarial arithmetic example, not a predicted implementation error.

**Proposed revision:** use exact extensive ledger quantities where practical, independently of approximate physics calculations. Alternatively carry an explicit signed numerical-conservation account per material component, path and episode, with a strict global bound. Never expose a tolerated residual as sellable stock or turn it into a reconciliation adjustment. Keep metrology uncertainty separate from floating-point error; a wider measurement distribution cannot excuse deterministic mass creation.

**Acceptance:** subdivision of one operation into many, repeated zero-net cycles and reordering of independent transfers leave final extensive inventory unchanged within one declared global budget. Plant solvers must close their numerical residual before custody promotion. Negative and positive residuals must be reported rather than discarded independently. The adversarial policy that seeks maximum event count cannot improve cash or inventory.

### P12 — Make the seven-layer reserve bridge a projection of joint feasible production

**Classification:** important design clarification. **Priority:** P2 interface clarification before reserve/capital promotion. **Confidence:** medium-high. **Location:** §14.3–14.5, especially lines 1569–1578 and 1641–1657.

The scalar bridge is an excellent reporting aid. Section 26 already requires a dated feasible path on the joint slate, and `CapitalCandidate` already carries `FeasibleScheduleRef`. The revision is to bind `ReserveBridgeSnapshot` to that same witness. Without that binding, independently populated stages 5–7 could incorrectly behave like per-domain percentage deductions; the plan does not explicitly require such an erroneous computation. Quality blending and joint coproduct output create complementarities; market absorption is shared across sites, products, years and routes. Two individually nonconforming source streams can form a conforming blend. Conversely, two quarries can each appear able to sell 100 units into the same 100-unit market if market-absorbable reserves are computed independently.

**Proposed revision:** add an explicit common `FeasibleScheduleRef` or feasible-set reference to the reserve bridge; retain rights and bank material as physical inventories. Derive recoverable feed, qualified products and market-absorbable quantities from a referenced, dated joint extraction/processing/qualification/market schedule or certified feasible set. Store the projection's scenario, horizon, coproduct vector, co-dependent sources, network and approximation bounds. The bridge can still report seven layers, but the last layers are conditional views rather than independent geological stock accounts. Separate a physical resource revision from a change in the chosen economic schedule.

**Acceptance:** complementary sources survive a joint blend despite failing separately; shared market capacity cannot be counted once for each site; removing a blending source changes the other source's saleable projection; a royalty or route change revises economic quantities without altering bank mass. Reconcile acquisitions and divestitures on a common joint horizon.

This connects the already strong coproduct and market architecture to the slow decisions whose value motivated the project.

### P13 — Correct the leased-ton royalty inference and the ambiguous physical anchor

**Classification:** definite denominator error unless a missing production denominator can be supplied; ambiguous source fixture. **Priority:** P1 for calibration. **Confidence:** high. **Locations:** §14.1 lines 1535–1539; §16.1 lines 1944–1946.

The plan calls Vulcan's $128.6M royalty expense approximately $1.54 per leased ton while citing 37% leased **reserves**. The primary 10-K confirms the 37% figure is a share of in-ground reserves. It is not the share of current shipments mined from leased properties. On the plan's 226.8M shipment denominator, the supported company-wide diagnostic is `128.6/226.8 = $0.5670` per shipped ton. The conditional formula is `$0.5670/s`, where `s` is the actual share of matching royalty-bearing shipped tons, with a further bridge for minimum royalties or other scope differences. At `s=.20`, that is $2.835; at `s=.60`, $0.945. Those are sensitivities, not estimates.

**Proposed revision:** remove the unqualified leased-ton rate or label the assumed share and basis explicitly. Require a matched royalty-bearing production/sales observation before site/lease calibration. Royalty minima, credits and contract bases should remain distinct from physical extraction intensity.

Also replace the illustrative slate's “5% moisture/loss” bucket. If the 1.0M st feed is dry, the missing 5% must be a named dry-solids destination. If it is wet and contains 5% water, then the four listed dry product yields need normalization to the 0.95M dry feed. Mixing water and dry loss in one percentage is incompatible with the plan's own conservation law. Preserve the source as an ambiguous reported example if desired, but do not admit it as a physical calibration input.

**Acceptance:** the royalty converter rejects a reserve-share denominator when a current flow share is required. The slate parser rejects mixed `moisture/loss` destinations and requires independently closed dry solids and water. The related $124.6M production-stripping disclosure describes annual costs included in inventory produced, so it is not a closing-inventory stock: a per-ton calibration still needs matched produced versus shipped scope and timing. A period-end excess/obsolete allowance divided by annual tons is a stock/flow diagnostic and cannot establish recurring marginal disposal cost. Keep those distinct treatments explicit in calibration and workpapers.

Primary issuer source: [Primary source](https://assets.contentstack.io/v3/assets/bltfd7cf707acd5b8e3/blt87646227279b1682/699756861eaffc0008e45f85/2025_Form_10-K.pdf) . The reserve split appears in Item 2, and royalties in Note 12.

## II. Inference, evidence and the gym

### I01. The lifetime error-budget key changes between sections

**Where.** §32.9, lines 6544–6557, versus §40.7, lines 8877–8881; Appendix D.8, lines 10003–10013.

**Existing correct rule.** §32.9 keys the confirmation family across aliases, users and task variants, and expressly requires a changed policy, analysis or sample to consume a fresh request under the same family budget.

**Defect.** §40.7 instead calls the index the “i-th superiority claim in the policy's lifetime.” That is materially different. An implementation keyed to `PolicyArtifactId` will restart at α₁ = .025 whenever the policy bytes change. The strongest language in §32 does not make a contradictory definition in the statistical conventions harmless; implementers often treat that conventions section as authoritative.

**Counterexample.** Submit 100 independent true-null policies, each with a new digest. If each is “request 1,” the probability of at least one false promotion is `1 − .975^100 = .9204827`. Correct family spending through 100 requests totals only `.05 × 100/101 = .049505`. The example is independent merely to compute the exact 92.0%; the family-spending union bound itself does not require independent tests when each request has the stipulated conditional validity.

**Revision.** Make a canonical `ClaimFamilyId` and its selection scope the sole key for error accounting. A policy digest, author alias, task alias, comparator version or new model checkpoint must never implicitly create a new family. A genuinely different family requires a recorded definition and an explicit account of whether claims will later be selected or combined. Use exactly the same language in §11, §32, §40, Appendix D and the registry.

**Suggested replacement for §40.7.** “Confirmation index i counts the i-th inferential request in the registered claim family's lifetime, including changed policies, analyses, samples, users and aliases within its selection scope. It is never reset by a new PolicyArtifactId. Existing admissions retain their original index through retries and independent reproduction.”

**Acceptance.** Modify an otherwise identical policy's unused byte, alias its task, change its author, cancel after admission and restart. In each case the next genuinely new inferential request advances the same counter. Exact retries retain the same counter. A verifier recomputes the cumulative spend from an externally rooted family roster.

**Confidence.** High. This is a direct internal inconsistency and an exact probability calculation, not a criticism of the correctly specified intersection-union test.

### I02. A certified lower bound needs two different certificates

**Where.** §8.4, lines 680–685; §31.4, lines 5988–6030; §31.5, lines 6034 onward; §§16–17 calibration gates.

**What is already right.** The plan carefully labels a certified bound as conditional on its manifest and distinguishes a certified enclosure, a partial-identification interval and an uncertainty interval. It also requires nonemptiness, full variant coverage and policy feasibility. Do not remove those provisions.

**Remaining gap.** The plan has no explicit composition contract for the confidence that a data-derived admissible set contains the relevant true state or distribution. A solver may prove `min_{s ∈ S_hat} Δ(s) > m` exactly even if `S_hat` was assembled from many individually calibrated intervals that almost never contain the whole true world. Numerical certification cannot repair statistical exclusion at set construction.

**Counterexample.** Suppose 100 independent capacities, moisture corrections or demand quantities each get a valid marginal 95% interval. Intersecting all 100 intervals yields true-world coverage `.95^100 = .0059205`, only 0.592%. Every individual interval can have its promised coverage while the world set excludes truth 99.408% of the time. Dependence may change this number in either direction; it does not justify treating marginal coverage as simultaneous coverage.

**Revision.** Give `ObservationConstraintSet` a separate `CoverageContract` with: target object (a state, a parameter, the full identified set, a future path or a distribution); confidence level; conditional or marginal interpretation; sampling and dependence assumptions; joint-set construction method; expiry; and the set of decisions sharing its error budget. Exact physical bounds need no statistical alpha. Estimated constraints require a simultaneous construction, an explicit allocation such as Bonferroni, a validated joint model, or an honest “conditional only” disposition.

`BoundReceipt` should carry both `NumericalProofReceipt` and `SetCoverageReceipt`. A simple certificate says “positive throughout this declared model set.” A stronger certificate may additionally say “the construction covers the target world with at least 1−β under these assumptions.” If a policy-selection test also spends α, the combined claim needs an appropriate composition argument; a conservative bound is α + β when the two failure events are the relevant ones. Do not add a fictitious solver alpha to deterministic exact proof; numerical uncertainty belongs in the outer enclosure unless an explicitly randomized proof procedure is used.

An especially useful architecture is one jointly valid world set feeding many downstream decisions. It can protect all deterministic functionals of that same covered state simultaneously, rather than forcing an unrelated Bonferroni tax on every rendered card. A refreshed set or adaptive look must satisfy its own registered temporal contract.

**Acceptance.** Add the 100-interval example. Its marginal checks pass; its proposed 95% whole-world claim must fail. Then use jointly allocated intervals or a known joint confidence region and verify the resulting decision certificate's coverage under a held generator. Mutate one constraint from an exact enclosure to an estimated interval and require the stronger certificate to lose its eligibility until its coverage receipt is supplied.

**Why this matters.** Without this distinction, the system's impressive solver proofs can create a misleading sense that “all possible worlds” means all statistically plausible real worlds. With the distinction, this becomes a reusable, unusually rigorous confidence-aware optimization engine.

**Confidence/source.** High that the additional contract is needed; this is not an allegation that the plan currently claims unconditional real-world certainty. Imbens and Manski explicitly distinguish uncertainty in estimated identification bounds, coverage of a parameter and coverage of an identification region. Primary paper: [Primary source](https://cemmap.ac.uk/wp-content/uploads/2020/08/CWP0903.pdf) .

### I03. The 2,000-null-world gate validates the distribution that generated those worlds

**Where.** §11.7, lines 1185–1197; §32.9, lines 6537–6542; §40.2, line 8768; §40.7.

**What is correct.** The exact-binomial gate and its operating-characteristic arithmetic are sensible for independent Bernoulli trajectories sampled from the declared null distribution. The plan properly notes that a nominal 5% detector will generally fail to prove a ≤5% ceiling at that finite sample size. Do not “fix” that by weakening the confidence calculation.

**Remaining scope problem.** A pooled null panel certifies a generator-average alarm probability. It does not certify validity for every null regime in a composite family. Nor does a finite-horizon panel alone prove an indefinite-horizon monitoring guarantee. The plan's monitor and `Registered e-process` labels need these distinctions as machine-readable contracts.

**Counterexample.** Let 98% of generated null trajectories come from an easy regime with a 1% false-alarm probability and 2% from an admissible regime with a 90% false-alarm probability. The pooled rate is `.98×.01 + .02×.90 = .0278`. The first gate, ≤80 alarms in 2,000 worlds, passes with probability about .999309. The rare regime remains catastrophically miscalibrated. No binomial error occurred: the tested estimand was the mixture average.

**Revision.** Define `NullFamilySpec` and `AlarmEventSpec`: the null hypothesis, parameter domain, weights if relevant, observation filtration, allowed stopping rules, trajectory horizon, the event counted as an alarm, and `AverageUnderGenerator` versus `UniformOverFamily`. A panel of finite registered regimes can use all-required per-regime validation, with joint power planned. Uniform validity over a continuum needs a justified least-favourable argument, a verified envelope, or an analytic sequential-validity result. Simulation of a handful of favourable points cannot supply that result.

For an e-process, store the actual mathematical object: the filtration, null class, betting or likelihood-ratio construction, predictable parameter-selection rule, and proof obligation that the stopped quantity has expectation at most one under every admitted null. Register how missing outcomes, clipping, delayed observations, cluster reuse and model updates preserve or reset that guarantee. Calling a score an e-process is not an implementation contract.

For ongoing public tapes, distinguish “ever signals in a 24-month segment” from “signals at one update.” A per-update 3% chance across 100 independent updates produces an ever-alarm probability of `1−.97^100`, about 95.2%. A valid anytime rule or an explicit finite-horizon spending design resolves this; the existing per-validation α_j budget controls a different error event.

**Acceptance.** Include the rare-regime mixture above, a temporally dependent null, delayed/censored outcomes and an adaptive parameter update. The mixture may earn `AverageUnderGenerator`, but not `UniformOverFamily`. Repeated online looks must be covered by the documented alarm contract rather than silently reusing a one-look calibration.

**Confidence/source.** High as a distinction in inferential scope; the existing simulation gate is not intrinsically invalid. The author-hosted text by Ramdas and Wang explains the requirement that a composite-null e-variable satisfy its expectation constraint for every null distribution: [Primary source](https://www.stat.cmu.edu/~aramdas/ebook-final.pdf) .

### I04. Keep one required uncertainty root, but allow it to describe several interacting uncertainties

**Where.** §8.3, lines 632–635; `UuTerm` at lines 654–657; `DecisionClaim` line 671; INV-CLAIM-2, lines 722–723; §27.4's joint-flip language.

**Defect in the proposed type.** `UuTerm` is an exclusive choice among contamination, a catch-all model and a scalar flip margin. A quarry decision can simultaneously depend on shared scale bias, moisture uncertainty, a structurally different screen-yield model, uncertain lot eligibility and a transport-rate interval. Requiring exactly one enum variant does not make these uncertainties jointly represented. A single `CatchAll` could theoretically hide all of them, but the plan does not require the typed decomposition, dependence or coverage inside it. That would defeat the point of a typed claim contract.

**Counterexample.** Let an action's advantage be `Δ = 100 − x − y` dollars, with both x and y uncertain in [0,60]. Holding the other at zero, neither one-variable perturbation can reverse the action. The jointly admissible point (60,60) does reverse it. A card with one scalar `FlipMargin` can omit that reversal. Conversely, if a verified constraint says x+y≤80, taking independent marginal maxima fabricates a reversal. Both mistakes concern the joint uncertainty geometry, not the marginal interval widths.

**Revision.** Replace “exactly one UU term” with “exactly one validated uncertainty-root reference.” That root owns a versioned graph of components, shared latent variables, coupling constraints, discrepancy families and decision-specific influence. It can include a probability-free region and a statistical model without collapsing one into the other. Scalar thresholds become derived views of a `DecisionBoundary` over a stated metric/domain. A separate residual term accounts for declared missing mechanisms; it does not masquerade as complete protection from every unknown unknown.

Keep the useful prohibition on absent uncertainty declarations. A bounded exact contractual result may refer to an uncertainty specification that explicitly proves no numerical sensitivity while retaining uncertainty in applicability or future conditions. Do not force a fake contamination probability onto an exact unit conversion or a witnessed fixed obligation.

**Acceptance.** Test the two-variable example with independent versus coupled support; a shared calibration bias that cancels in a contrast; two independent biases that do not cancel; correlated tail draws; and an unmodelled mechanism recorded without invented probability. A renderer may display one concise warning, but the referenced uncertainty object must retain every material component.

**Confidence.** High as a schema revision; not a claim that a single root is inherently wrong. The single-root invariant is useful and should remain.

### I05. “Weakest material evidence” needs an influence proof, not a total ordering of evidence labels

**Where.** ADR-CLAIM-02, lines 624–627; evidence classes, lines 680–685; INV-CLAIM-1, lines 720–721; G-TWIN-1, lines 5285 onward.

**Problem.** `Measured`, `Derived`, `Transferred`, `Assumed` and the other classes describe different properties, not naturally ordered grades. A precise derived contractual identity can be more decision-relevant than a noisy measurement. Two independent measurements can legitimately improve an estimate. An uncertain common input can cancel exactly in a policy contrast. Monotone taint is appropriate for access and use restrictions, but not a complete calculus of numerical evidence.

**Counterexample.** Suppose `V(a,s)=u(s)+10` and `V(b,s)=u(s)+7`, where u is unknown. The absolute valuations remain uncertain; the paired difference is exactly +3 in every common world. Applying “weakest ancestor” indiscriminately would deny a perfectly defensible comparison. Similarly, `A−A=0` is exact if the same identified quantity is used twice; `A−B` need not be exact even when their current estimates happen to match.

The word “material” can accommodate the right result, but only if materiality is defined through a validated sensitivity/dependency analysis. Otherwise every implementation will invent its own interpretation.

**Revision.** Maintain separate graphs for full provenance, active numerical influence and authority/access constraints. Full provenance remains append-only. Rights and secrecy constraints continue to propagate according to their own policies even if the number cancels. Numerical certainty may improve only through a registered derivation or evidence-combination rule with explicit assumptions, measurement identities, dependence and a proof/witness. Use an evidence vector or use-specific admissibility relation rather than a global best-to-worst enum ordering.

**Suggested replacement.** “A transform may not create unsupported evidential strength. Its output evidence is computed from the inputs that materially influence the stated measurand, under a registered derivation, dependence model and support proof. Full ancestry, rights and access restrictions remain available independently of numerical cancellation.”

**Acceptance.** Test exact common-input cancellation, false cancellation between independent measurements, triangulation from independent versus duplicated sensors, and a derived result with numerically irrelevant restricted data. The last fixture must preserve the applicable disclosure restriction unless a separately authorized declassification rule permits release.

**Confidence.** High. This is a necessary clarification to make the existing word “material” enforceable and to avoid penalizing the paired-comparison architecture the plan already prefers.

### I06. The confidentiality type cannot express the rules the invariants require

**Where.** §38.4 `ConfidentialityRule`, roughly lines 8152–8161; `DataSourceRecord.confidentiality`, around line 8199; INV-DATA-1/2 in §38.5; Appendix F.3.

**Defect.** `DataSourceRecord` contains one `ConfidentialityRule` enum value. The alternatives include `AgencySuppression`, `PiiStripRequired`, `TenantOperatorOnly`, California and TOARC rules. A single source can be subject to more than one: a tenant export can include personal contacts; an agency table can contain suppressed cells and personal contact fields; a merged source may retain several jurisdiction-specific constraints. The invariants require a monotone confidentiality join, but the proposed source type can hold only one alternative.

**Revision.** Use a canonical set/conjunction of typed confidentiality predicates, each with its support, applicability, authority and release context. Do not replace the enum with an ordinal “strictest wins”: these requirements are not ordered substitutes. Store per-column/record rules where appropriate, with a conservative artifact-level summary. The disclosure-history checker evaluates every applicable rule against the recipient and proposed release, including joint history.

**Acceptance.** One input simultaneously carries `TenantOperatorOnly` and `PiiStripRequired`; stripping PII does not authorize a public release. Another carries agency suppression and a statutory operation-count rule; meeting the count does not override suppression. Joining them in either order yields the same canonical rule conjunction. A source correction can narrow a rule only through an explicit scope/authority revision, never by selecting a different enum variant.

**Confidence.** High. This is a direct representational mismatch with the plan's own stated policy. The specific legal applicability remains the responsibility of the plan's instrument/rights records; the type should be able to express the result of that analysis.

### I07. Preserve known direction even when materiality is unresolved

**Where.** §31.4, `BoundDisposition` lines 5983–5985 and classification rules lines 6020–6024; GATE-TWIN-07's explicit `[1,4]` example around lines 6093–6097.

**Problem.** With a materiality margin m=3 and an enclosure [1,4], the plan intentionally returns `EnclosureUnresolved`. Yet the improvement's direction is fully proved: every admitted paired feasible world is positive. Only whether the advantage clears the materiality threshold is unresolved. A single enum combines direction, materiality, feasibility, model consistency and numerical convergence. That makes it easy for a downstream agent or summary to confuse “positive but materiality unresolved” with “we do not know which action is better.”

**Revision.** Return orthogonal fields: `FeasibilityStatus`, `DirectionStatus`, `MaterialityStatus`, `CoverageStatus` and `NumericalProofStatus`, plus explicit witnesses. A compact disposition can remain for workflow routing, derived from these fields. For [1,4], return paired-feasible, positive, materiality-unresolved, complete set coverage, outer-enclosure verified. For [-2,-1] at m=3, retain negative direction with below-materiality magnitude. A sign-crossing outer bound without opposite-sign feasible witnesses remains distinct from a witnessed sign reversal.

This does not relax any promotion gate. A material-superiority claim still requires L>m. It makes more of the already-proved information useful to the manager and the planning agent.

**Acceptance.** Exhaustively test intervals on both sides of zero and ±m, singleton zero, a numerical outer gap, a feasible sign flip and proposed infeasibility. Every textual and machine projection must retain the strongest true directional statement without promoting materiality or feasibility.

**Confidence.** High as an improvement in semantic precision; the current enum need not produce a false statement if carefully explained, but it encourages unnecessary loss of information.

### I08. Add prior-free expected-regret value of evidence

**Where.** §§16.3, 27.4, 31.4 and 32.3–32.5; Appendix D.6. Relevant lines: 1995–1998, 5006–5035, 6026–6030, 6221–6225.

**What is already right.** The plan correctly refuses to manufacture an EVSI probability, accounts for test sensitivity/specificity, inconclusive outcomes and lag, and offers minimax regret without a prior. Preserve those rules.

**Opportunity.** The plan does not specify the optimization order for prior-free noisy measurements. Worst-case realized error, worst-case expected regret over supported sampling noise, and Bayesian EVSI are different quantities. If every noisy result has positive likelihood in every world, strict support-only filtering may not remove any world. That does not mean the test has no decision value.

**Worked example using the plan's payoffs.** Choose an offer action with incremental value +$200 in H and −$1,200 in L; the fallback pays zero. A symmetric 95%-accurate test is available, with known diagnostic performance but no prior on H versus L. A policy that acts after a positive result and otherwise falls back has expected regret $10 in H and $60 in L relative to the best action in that state. With a $50 test cost, its worst-state expected regret is $110. Deterministic no-action has worst-state regret $200. The test can therefore be useful without any prior probability on H.

If randomized action policies are admitted, the no-test minimax expected-regret policy acts with probability 1/7 and has regret $171.4286. After testing, acting with probability .8 on a positive and zero on a negative yields expected regret $48 before cost, $98 after the $50 cost. The resulting improvement in worst-state expected regret is $73.4286. These are exact small finite-state calculations, not estimated economic benefits.

The adversary in this criterion chooses the state before the test's sampling noise; it does not get to choose the worst test error on every execution. If that stronger adversary is intended, report the different result. The diagnostic model and its uncertainty still require evidence, and a positive noisy signal never substitutes for a required legal instrument.

**Revision.** Add `EvidenceValueCriterion::{BayesExpected, MinimaxExpectedRegret, WorstRealization}` or an equivalent typed specification. Optimize a complete observation-and-action policy, including costs, delays and feasible fallbacks. Under uncertain test accuracy, take the outer worst case over the admitted diagnostic family. Report an EVSI number only for the Bayesian case, and call the prior-free result regret reduction rather than EVSI.

**Acceptance.** Reproduce the exact example, verify zero or negative net benefit for a sufficiently expensive test, and include a full-support likelihood example where no world disappears yet expected regret improves. Include a missing-accuracy case that remains indeterminate. Check that expectation is taken before the outer worst case precisely where the registered criterion says it is.

**Confidence.** High. This would turn “ask for more evidence” into a more capable experimental-design engine while respecting the plan's aversion to unsupported priors.

### I09. Robust replanning must preserve coherent whole-world dependence

**Where.** §27.4's minimax-regret policy; §31.3–31.5 world generation and common information; §32's six clocks and robust/scenario baselines.

**What is already right.** The generator includes correlated mechanisms and the plan explicitly disallows clairvoyant recourse. The concern is the unspecified contract between that whole-world model and future multistage robust optimization or repeated replanning.

**Counterexample.** A two-period operating option has cost paths (0,10) or (10,0), and those are the only admitted complete worlds. Its worst total cost is 10. A guaranteed alternative costs 15. An optimizer that independently takes the worst cost at each period manufactures the path (10,10), reports cost 20 and incorrectly prefers the 15 option. No information leak occurred; the solver silently enlarged the ambiguity set by pasting together incompatible pieces.

For quarry decisions, the persistent state may be rock characteristics, a scale bias, a carrier contract or a long-lived weather regime. Allowing nature to change that state independently whenever it is adverse can make robust planning needlessly conservative. The reverse mistake—forgetting an adverse regime after each replan—can understate cumulative risk.

**Revision.** Register the semantics of ambiguity over histories: static persistent mechanisms, allowed transition kernels, observation-based conditioning, and whether the controller precommits a policy or reoptimizes under a stated time-consistent criterion. Dynamic programming may use a rectangular formulation only when its relationship to the intended joint model is proved or deliberately adopted and disclosed. Otherwise preserve the latent state or optimize over coherent complete histories.

**Acceptance.** Add the (0,10)/(10,0) example and a shared-bias quarry example. Compare exact full-history enumeration with the proposed dynamic solver and with successive dated replans. The solver may not change the world family without a manifest revision. A deliberate rectangular conservative extension must show its value penalty and additional worst-case witnesses.

**Confidence/source.** High as a needed future optimizer contract, not a claim that the current proposed simulator already breaks dependence. Shapiro's primary paper defines rectangularity in relation to dynamic decomposition and time consistency: [Primary source](https://pubsonline.informs.org/doi/10.1287/opre.2015.1466) .

### I10. Marginal calibration is not calibration of the decisions the system chooses to act on

**Where.** §11.4 calibration summaries; §29.8 transfer intervals/WIS/WAPE; §§16–17's coverage gates; §31 directional decisions and §32 action qualification.

**Counterexample.** Suppose 90% of ordinary observations have 100% interval coverage and the 10% of observations near a lucrative bottleneck have zero coverage. Overall coverage is exactly 90%. A planner selecting only the bottleneck opportunities acts precisely in the failing stratum. The plan's existing stratification and regret tests are helpful, but they do not define a reusable selection-aware risk contract for arbitrary future decision policies.

**Revision.** Make the action-selection rule, claimed benefit range, binding constraint and relevant tail part of each calibration/promotion support. Freeze a protected set of economically relevant strata before evaluation. Report coverage and loss on the complete opportunity roster and separately on opportunities selected by the frozen policy, including rejected or indeterminate ones. For sparse strata, report uncertainty or retain a conditional claim rather than borrowing global calibration as if it were local.

Where a bounded loss and the required exchangeability or other assumptions hold, investigate risk-controlling prediction/calibration methods. Do not promise universal distribution-free conditional coverage: that is impossible without further restrictions. Use a clearly scoped guarantee, such as risk on a declared selection mechanism or on a registered group family, with a fresh holdout for adaptive subgroup discovery.

For the quarry product, relevant strata include near-specification quality, nearly saturated terminal capacity, unusually wet feed, high-value time windows, unseen equipment regimes and small but high-consequence reserve phases. A volume-weighted WAPE can remain useful for national reconciliation, while the economic decision loss addresses a different question. Neither should impersonate the other.

**Acceptance.** Plant the 90%/10% example. The global coverage report remains correct, but a proposed selected-cohort calibration certificate fails. Test a data-adaptively discovered subgroup on fresh evidence and ensure the same holdout cannot both discover and certify it. Include a width/sharpness control so infinite intervals cannot earn useful-action credit.

**Confidence/sources.** High as an additional qualification scope. Barber, Candès, Ramdas and Tibshirani distinguish marginal and conditional predictive coverage and show the limitation of unrestricted conditional guarantees: [Primary source](https://www.stat.berkeley.edu/~ryantibs/papers/limits.pdf) . Conformal Risk Control is one possible method family, subject to its assumptions: [Primary source](https://arxiv.org/abs/2208.02814) . The plan need not adopt that particular algorithm to adopt the correct contract.

### I11. Distinguish circular estimation from ordinary shared structure in validation lineage

**Where.** §29.5 INV-TWIN-5; ADR-DATA-04 in §38.3; `MeasurementLineage` in §38.4; INV-DATA-5.

**Existing strength.** Rejecting an MSHA-hours model's “independent validation” against USGS totals partly imputed from the same hours is correct. The public tape can still legitimately forecast the publication, and the plan already makes that distinction.

**Remaining design ambiguity.** `shares_input_with` and complete/disjoint ancestor closure can conflate several very different relationships: target estimated from the predictor; independent measurements sharing one physical site; correlated errors from a common reporting process; shared metadata; and a known exact component common to prediction and outcome. Some require withholding physical-validation claims; others require blocked inference or a differently defined estimand. Refusing every possible shared ancestor can also prevent valid learning from the independently observed remainder.

**Concrete example.** A total is Y=X+Z, where X is already observed and Z is measured independently later. A forecast `Y_hat=X+Z_hat` mechanically inherits information about X. That does not validate prediction of the entire physical production process, but the score on `Y−X=Z` versus `Z_hat` is informative when the subtraction and independence are supported. The system should be able to retain that narrower valid evaluation rather than either count all of Y as independent or reject the experiment wholesale.

**Revision.** Give lineage edges typed roles: exact arithmetic dependency, estimator input, shared measurement error, shared sampling/reporting unit, common physical driver and metadata-only relation. Define the evaluation purpose and score support before applying a rule. Arithmetic feedback into the claimed target remains disqualifying for the asserted independent test. Shared reporting shocks trigger grouping/covariance. A separately witnessed residual can have its own validation contract. An unproved lineage remains unproved; typing is not permission to assume independence.

**Acceptance.** Keep the USGS/MSHA negative control. Add independent belt and truck measurements from the same site, copied reports from two agencies, a metadata-only coordinate join, and the Y=X+Z residual example. Each must receive the correct distinct disposition. No simple same-site match should automatically establish either independence or circularity.

**Confidence.** Medium-high. Existing prose is sophisticated and may intend this distinction, but the wire/lineage schema and guard do not make it explicit. Treat as clarification and capability expansion, not removal of the current circularity guard.

### I13. Thirty- to forty-year worlds need persistent regime paths, not only sampled weather departures

**Where.** §31.3's generator; §32.4 Reserve and Franchise horizons; §32.5 AGG-MS families; public NOAA/FEMA inputs in MVC-1.

**Existing coverage.** Weather, demand, inflation, permit timing, outages and combined stresses already appear. The physical review separately addresses explicit water and hydraulic dynamics. This finding concerns the temporal structure of the uncertain world used for multidecade capital choices.

**Gap/opportunity.** The plan does not state a model for nonstationary common regimes across ten to forty years: persistent water availability; clustered extremes; changing population and construction demand; road/rail access transitions; material substitution; recycling; energy infrastructure; changing approval regimes; and the covariance between those paths and investment value. A wider one-year weather distribution is not equivalent to a persistent change in the regime under which an asset earns money.

**Revision.** Add a `RegimePathSpec` with persistent latent states, explicit transitions or deterministic scenario paths, common shocks, dependencies and an evidence ceiling. Use structural scenario families when no frequencies are defensible. Distinguish a weather-resampling experiment from a stress path and from a calibrated projection. Generate the same common regime across all sites, demand cells, water constraints and transport nodes affected by it; do not independently perturb each desk into an incoherent world.

For reserve and Franchise cards, show which investments remain attractive across these paths, what early observations distinguish them, and which commitments are reversible. Incorporate the value of retaining alternative sources, stockpiles, rail/yard access or phased capital. That supplies useful strategic analysis without pretending to forecast a single future.

**Acceptance.** Two worlds share an identical observed past but have different persistent future regimes. A short-horizon dispatch decision can agree while a water-dependent expansion or terminal commitment reverses. The card must show both, with coherent site-demand-logistics consequences and no probability assigned merely from how often the generator sampled a path. Test that a regime is shared across affected assets and that it cannot be silently resampled at annual close.

**Confidence.** High as a valuable addition. This is not a factual claim that a specific climate or demand transition will occur; it is a requirement to expose long-horizon structural assumptions.

### I14. Resolve the contradiction about using tenant data to improve that tenant's twin

**Where.** §24.5 INV-FIELD-2, lines 4270–4271; §38.7's Shadow boundaries; §43.2 RISK-09, line 9208; site-calibration ambitions in §§16–17 and MVC-2.

**Conflict.** INV-FIELD-2 permits tenant input to a sealed scenario under a separately lawful purpose and admitted projection. RISK-09's mitigation says “no tenant data in Sim generators.” These produce different answers to the central question: may a cooperating producer use its own measurements to calibrate a private simulator that benefits only that producer?

**Revision.** State one explicit rule. My recommendation is an optional tenant-local `TwinCalibration` purpose and research/evaluation compartment that inherits tenant grants, retention, identity and audience restrictions, with no public release or cross-tenant training by default. Its admission binds tenant, source grant, permitted model family, calibration versus evaluation role, output recipients and expiry. Public analog worlds remain public-only. A tenant's data, fitted parameters, embeddings, simulation seeds and results are all restricted derivatives unless an independently authorized release rule says otherwise. The world kind and the confidentiality compartment are separate axes: `Sim` means counterfactual/model-conditional, not automatically public.

This is different from pooled multi-company pricing or learning; the competition wall remains. It is also different from admitting field-calibrated simulation results as causal operating improvement; B15 supplies the separate path for that.

**Acceptance.** A private tenant calibration succeeds inside its granted compartment. Identical requests with another tenant, a public recipient or a public generator fail. A granted purpose change is versioned and independently reviewed. The resulting policy performance remains model-conditional unless a separately registered field study earns a stronger scope.

**Confidence.** High that the wording conflicts; the recommended resolution is a product/design decision rather than a claim of permission under any particular customer's contract.

## III. Commercial, accounting and enterprise decisions

### B01 — Replace the universal “no federal source observes site data” claim with a coverage statement

**Type / priority / confidence:** factual overstatement; P1; high.

**Location:** §1.3, lines 277–280; cross-reference §§14 and 26 and Appendix J.

The thesis says that no federal source observes site tonnage, capacity, price, reserves or customers. That is too strong. There is no comprehensive, consistent, timely public federal census of all those site variables. That is materially different from no observations. Federal disclosure repositories contain property-specific reporting for some issuers and properties. Item 1304 expressly provides for individual material-property descriptions and reserve/resource tables. The plan itself already uses SEC reserve and technical information.

The distinction matters because the absolute statement can cause the observation model to discard sparse but unusually useful evidence. It also understates the selection problem: a disclosed material property is a selected subset, not an interchangeable sample of all quarries. Even an issuer's site production is a reported quantity with a measurement operator, period and reference point, not a declaration of latent physical truth.

**Proposed revision:** “No public federal dataset comprehensively and consistently observes site production, effective capacity, transaction prices, economic reserves and customer demand across the industry. Selected SEC property disclosures and other records provide narrower observations; their selection, basis, vintage and independent verification must be modeled explicitly.” Add an observation class for property technical reports and issuer mine tables rather than treating SEC solely as a company-total anchor.

**Acceptance:** An example property-specific disclosure enters at its actual property and period support; it does not expand coverage to undisclosed sites or overwrite independently measured data. A withheld-property test demonstrates that inference remains wider for sites lacking the disclosure. Show the discrepancy between issuer-reported production and effective capacity explicitly.

**Primary source:** 17 CFR 229.1304, [Primary source](https://www.ecfr.gov/current/title-17/section-229.1304) . This supports the narrower existence claim, not an assertion that every aggregates issuer reports every quarry. Avoid claiming the property-summary rule mandates site production for all sites; SEC correspondence explicitly distinguishes aggregate summary production from material individual-property disclosure.

### B02 — Expand M&A beyond public screening with a separate diligence lane

**Type / priority / confidence:** deliberate scope expansion; P1 before claiming private-target diligence capability; high on the limitation.

**Location:** §21.5 INV-WALL-1, lines 3516–3524; §26.4 transaction workpaper, approximately 4778–4785; §26.5 G-CAP-3; Appendix F.3 item 5, lines 10287–10300.

The plan requires zero non-public competitor data in any store and excludes it from transaction workpapers. A target quarry company's unpublished volumes, costs, customer contracts, leases and liabilities are exactly what a buyer must assess in diligence. If the target competes with the buyer, the blanket input ban makes actual target underwriting impossible. Public scenario screening remains possible. NONGOAL-3, §26.9 and §26.10 already make that current limitation explicit, so this is an ambition increase beyond the chosen scope, not a hidden contradiction within it.

This is not an argument to let target data reach operational pricing or a shared model. The correct design is a separate transaction-specific data purpose and an actual isolation boundary. FTC guidance recognizes legitimate diligence needs while describing clean teams, limited access and reviewed output as safeguards. It does not provide a general legal safe harbor; the scope must be determined for the actual transaction.

**Proposed revision:** Add `DealCleanRoom` alongside `TenantOperatorOnly`, with a transaction identifier, authorized source right, permitted task, membership approval, independent identity/process/storage, expiration and required disposal/retention disposition. People or agents responsible for competitive pricing/planning must not receive raw sensitive data. Only reviewed, appropriately aggregated underwriting outputs cross into the investment committee. Deny operational quotes, future coordination, cross-tenant model updates, general training and public publication. A failed or abandoned deal terminates access and enforces the agreed derivative-data lifecycle. Deal completion does not silently merge authority: use the actual dated control transition and lawful retained rights.

Clarify the related “own transaction” case. An invoice or signed supply contract with a firm that also competes is an own-authorized transaction fact for its specified purpose; it should not automatically become a prohibited rival strategy signal. The classifier must distinguish the object and purpose, not merely the counterparty's industry.

**Acceptance:** With the same target ledger, a clean-room reviewer can compute an authorized valuation workpaper while a commercial desk, model-training job and public export all receive a denied projection. A withdrawn transaction invalidates access and prevents derivatives re-entering operational features. In a simulated merger, no joint operating decisions become available before the admitted control date.

**Primary source:** FTC, “Avoiding antitrust pitfalls during pre-merger negotiations and due diligence,” [Primary source](https://www.ftc.gov/enforcement/competition-matters/2018/03/avoiding-antitrust-pitfalls-during-pre-merger-negotiations-due-diligence) . The design above is a proposed architecture inferred from the legitimate-use/safeguard distinction, not a legal clearance claim.

### B03 — Add driver legality as a resource state, not just legal truck geometry

**Type / priority / confidence:** operational omission; P0 for executable haul feasibility; high.

**Location:** §20.3–20.5, especially lines 3010–3018 and 3122–3138; §22.4–22.5; §23 scope packs. Full-document searches found no hours-of-service, driver-qualification, CDL or driver duty-state contract.

The route model carefully checks axles, bridge groups, weight restrictions, empty returns, calendar and payload. A physically legal truck on a legal route can still be unavailable because its driver has exhausted applicable driving or duty time, lacks a required qualification, or is operating under an inapplicable exception. Replacing a tractor does not reset the driver's clock. A queue reduction can have discontinuous value when it enables the final lawful trip or avoids stranding the vehicle after unloading.

The short-haul exception is especially important. It does not mean “no hours limit.” The official FMCSA summary distinguishes driving limits, the duty window and recordkeeping exceptions; its listed short-haul branch includes a 150-air-mile radius and return/release within 14 hours. Intrastate operations and distinct exceptions require their own applicability records.

**Proposed revision:** Introduce `DriverDutyState`, `DriverQualificationRevision`, `CarrierRuleApplicability`, `DutyEvent` and `CrewVehicleAssignment`. Bind a complete proposed tour to the driver's opening state, driving/on-duty/off-duty categories, actual reporting location, observed prior assignments, rule edition, exceptions, jurisdiction and return feasibility. Keep driver identities tokenized in permitted projections. Contractors supply scoped evidence rather than the system assuming a fresh driver at every arrival. Treat a change of vehicle as different from a change of qualified operator.

**Acceptance:** Two identical last loads are physically feasible but only the driver with sufficient remaining duty/driving time can serve. A long gate queue makes one tour infeasible. An empty return crosses the remaining limit and is rejected despite an on-time delivery. Switching trucks does not reset duty. A valid short-haul recordkeeping exception does not grant unlimited driving. Missing contractor opening duty state stays conditional rather than being silently treated as zero.

**Primary sources:** FMCSA, [Primary source](https://www.fmcsa.dot.gov/regulations/hours-service/summary-hours-service-regulations); 49 CFR part 395 official annual CFR, [Primary source](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol5/xhtml/CFR-2025-title49-vol5-part395-subpartA.html). Freeze the applicable current rule and state regime at pack admission; the proposal is not a universal rule table.

### B04 — Model regulatory jurisdiction by activity and boundary, not just “this is an aggregates site”

**Type / priority / confidence:** regulatory-model omission; P1; high.

**Location:** §23.3–23.4, lines 3988–4069; company/owned-downstream scope in §§21, 25, 27. The complete document contains no OSHA reference and no Part 46/48 training pack.

The generic obligation scope can express an activity, but the concrete safety pack is surface metal/nonmetal. An end-to-end enterprise also includes processing, downstream asphalt/concrete, yards, road transport, contractors and potentially underground stone. These do not share one jurisdiction simply because one corporate entity owns them. The OSHA/MSHA agreement explicitly allocates concrete and asphalt batch operations and identifies the arrival of aggregate at the plant stockpile as an important boundary. Construction at a site can differ from operation of the completed facility.

**Proposed revision:** Add a typed `JurisdictionAssessment` over activity × workplace × operator × equipment × phase × date. Explicitly support surface MSHA, underground MSHA where admitted, OSHA/state-plan operations, road transport and marine/rail interfaces, leaving unqualified branches unknown. Add qualification/training/contractor evidence to worker eligibility and the schedule. Regulatory conditions compose; a site's MSHA record does not erase other applicable environmental, transport or worker obligations.

**Acceptance:** A co-located quarry and operating ready-mix plant receive different applicable safety packs on the documented boundary. A portable crusher move triggers a new applicability assessment rather than inheriting the prior site's pack. A construction-to-operation transition does not reuse the same jurisdiction receipt without review. Employee/contractor eligibility remains separate from whether the asset is mechanically available.

**Primary sources:** OSHA/MSHA interagency agreement, [Primary source](https://www.osha.gov/laws-regs/mou/1979-03-29); implementing directive, [Primary source](https://www.osha.gov/enforcement/directives/cpl-02-00-042-0). The detailed site determination is activity-specific; the proposed graph should represent disagreement and documented resolution.

### B05 — A credit-limit gate is not a customer cash-flow model

**Type / priority / confidence:** economic state omission; P1; high.

**Location:** §21.4, lines 3474–3478; §25.4 contract/credit bullet, 4438–4443; §26 funding workpaper; §32.5 settlement, 6388–6413.

The plan correctly rechecks credit before firm admission and keeps receivables separate from settlement. It does not specify a receivable lifecycle, collection/insolvency mechanism, common contractor/project exposure, payment-security rights or how unpaid receivables are marked in gym continuation. Searches found no bad-debt, credit-loss, collection, DSO or lien-right state. “Credit approved” is a dated decision, not a guarantee that a receivable becomes cash.

Without this mechanism, an agent can improve sales or end-season financial marks by extending terms, shifting shipments toward fragile customers, or accepting highly correlated claims from different subsidiaries of the same contractor. Two offers with identical delivered contribution can have sharply different cash, loss and liquidity consequences. Payment bonds and private-project lien rights can change recovery, subject to their actual procedures and dates.

**Proposed revision:** Add `ReceivableClaim` with invoice/control transfer, invoice dispute, due date, payer/legal debtor, common-risk group, remittance allocation, security/guarantee/bond/lien evidence, collection history and approved expected-recovery model. Preserve separate `GrossDue`, `Disputed`, `CollectibleEstimate`, `BookedAllowance` and actual cash. Make short-payments, deductions, customer insolvency, dispute aging and recovery costs explicit events. Evaluate working-capital actions over collection dates and continuation marks, with dependence on construction-cycle/customer exposure.

**Acceptance:** A nominally higher-margin 180-day sale can lose to cash terms after collection risk and financing. Two customer IDs backed by the same debtor consume the same exposure limit. A partial remittance closes only the matched amount. A security deadline changes supported recovery without inventing a right. A final-day shipment cannot create free value by leaving its receivable at face value without an admitted mark.

**Primary source:** Martin Marietta 2025 Form 10-K, [Primary source](https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-20251231.htm) , source lines 2507 and 2568 explicitly discuss customer concentration, uncollectible receivables, payment bonds and lien rights. This supports the business mechanism; the specific transition model is a proposed design.

### B06 — Extend lot genealogy through post-delivery quality failures and reverse flows

**Type / priority / confidence:** missing end-to-end contract; P1; high.

**Location:** §§17–18 forward lot genealogy/release; §21 `CommercialEvent` and disputes; §22 `DeliveryDisposition`; §25 returns and partial disposition. Existing text mentions disputes and returns but has no full quality-incident, affected-lot, reverse-custody or downstream-loss lifecycle.

A shipment can pass source and lot release evidence, be incorporated into concrete/asphalt, and later become subject to a test correction, durability issue, contamination finding or source-approval suspension. The epistemic ledger can preserve the old decision and record new evidence, but the business needs to identify affected shipments, remaining stock, recipients, projects, recoverable products, contract remedies and obligations. Simply downgrading the latest source card does not settle the material or monetary consequences.

**Proposed revision:** Add `QualityIncident` and `AffectedPopulation` derived from actual parcel genealogy and time windows. Track suspected, supported and excluded populations; distinguish returnable material, rework, disposal, installed material, replacement shipment, customer credit, claim cost and insurance recovery. Rework/return are new physical events with conserved mass and water and explicit custody, not erasure of the original sale. No public or real notification is automated by this proposal; the system produces the authorized affected-population and response workpaper.

**Acceptance:** One upstream lot contaminates two downstream blended lots. The graph identifies the shipped and remaining quantities, excludes independently clean lots, retains the originally valid release record and creates no negative physical stock. A partial refund and replacement cannot both reverse the same source revenue twice. An installed-load case keeps potential removal/replacement obligations in the terminal mark. A later exculpatory test resolves the same incident rather than opening an unrelated positive claim.

**Reasoning:** This follows from the plan's own genealogy, financial continuity and no-double-counting invariants. It is a design expansion, not an assertion that all quality complaints require a legal recall. Recycled-material acceptance also needs a contaminant/source-history branch; EPA's C&D guidance identifies contaminants such as asbestos, PCBs and lead: [Primary source](https://www.epa.gov/smm/best-practices-reducing-reusing-and-recycling-construction-and-demolition-materials).

### B07 — Separate evidence sufficiency for loss attribution from accounting-estimate selection

**Type / priority / confidence:** overbroad design invariant; P1; high on distinction, medium on operator-specific accounting outcome.

**Location:** §17.3 lines 2288–2291; §17.5 lines 2359–2368; §25.4 line 4449; §25.5 lines 4535–4538; KAT-AGG-04; glossary `SurveyPostingGate`.

The plan correctly refuses to turn an unexplained noisy inventory residual into a physical loss. It then hardens this into “a survey discrepancy inside measurement noise cannot alter the financial books.” Those are different propositions. A statistical test of whether zero discrepancy can be rejected is not an accounting measurement policy. Updating a best supported quantity estimate need not require a statistically significant loss, and changing the detection threshold should not by itself move the books.

For a simple illustrative estimation problem, let the prior stock estimate be 10,000 st with SD 500 st and an independent survey be 9,800 st with SD 500 st. Under a stipulated Gaussian model the updated estimate is 9,900 st, although the survey difference is well within its noise band. The update does not establish a 100-st spill, fraud or operational loss. Whether and how the controller uses it in an accounting estimate is a separate approved policy decision. Conversely, a statistically significant residual is not by itself sufficient evidence to post a specific loss cause.

**Existing positive route:** KAT-AGG-04 already admits an identified, separately supportable correction. Preserve that route and the ban on automatic unexplained write-offs.

**Proposed revision:** Keep `SurveyPostingGate` as the admission interface, narrow its blanket no-change wording, add an explicit `ResidualAttributionGate` for the detection decision, and distinguish (a) a measured/estimated closing-stock revision, (b) an identified physical loss/correction, (c) an accounting valuation/measurement change, and (d) a fraud or bias attribution. Keep automatic unexplained plug entries prohibited. Permit the controller-approved estimate-selection workflow to use multiple evidence sources, support, uncertainty and materiality; it must reconcile a defined estimated balance rather than manufacture a named physical sink. A change of estimate retains old and new methods and affects its proper accounting period.

**Acceptance:** Noise-only residual cannot generate a physical spill or automatic write-off. An independently authorized, policy-supported estimate revision can be represented despite overlapping uncertainty intervals. A significant but unidentified residual cannot be mislabeled theft. Repeated small same-sign residuals accumulate in a monitoring state; they do not disappear because each test separately lacks power. Change alpha while holding the evidence and accounting policy fixed and verify no automatic financial change.

**Primary source:** PCAOB AS 2501, [Primary source](https://pcaobus.org/oversight/standards/auditing-standards/details/AS2501), and AS 2810, [Primary source](https://pcaobus.org/oversight/standards/auditing-standards/details/AS2810). These standards frame estimates through appropriate evidence, reasonable methods and assumptions; they do not prescribe the statistical no-post rule. The numerical example is a derivation, not a proposed GAAP policy.

### B08 — Specify the commercial decision package and horizon for the existing floor

**Type / priority / confidence:** conditional interface clarification; P2; medium.

**Location:** §21.3 ADR-MKT-03/04, §21.4 cost floor around 3481–3489; FQUARRY-REF-703 at 3546.

The plan properly distinguishes avoidable cost from full-cost allocations and re-solves campaign cash to avoid double-counting displaced contribution. The hard refusal attaches to an offer, and an offer could already mean the complete package. The plan does not mandate the erroneous per-line implementation below. It should explicitly define the controlled action so that implementation cannot accidentally interpret the floor that way. In a joint-product, multiyear, customer-package business, one line may be loss-making while the admitted complete package creates positive incremental value. Minimum-volume commitments, fixed-price protection, rebates, a buyer's all-or-none award, future service obligations and disposal avoidance can all make line-level screening wrong.

A synthetic example: a separately priced coarse/fines bundle costs $100 to fulfill jointly. The buyer will purchase the bundle for $120, allocating $110 to coarse and $10 to fines. A stand-alone fines fulfillment scenario costs $15. An implementation that rejected the $10 fines line on that stand-alone floor would destroy the $20 package contribution. This is a negative acceptance fixture, not evidence that the current text necessarily requires that outcome. The repair is not to ignore costs; it is to compare the actually coupled action with a coherent baseline and common constraints.

**Proposed revision:** Represent `CommercialDecisionPackage` with coupled offers/releases, all-or-none or contingent terms, commitment horizon, candidate campaign and outside option. The floor is a necessary cash/exposure constraint of the admitted package where such a constraint is a policy choice. Show line-level economics for explanation without asserting that all allocations independently govern feasibility. A deliberate strategic-loss experiment remains explicit, bounded, authorized and separately scored rather than slipped through an unsupported lifetime-value claim.

**Acceptance:** A profitable bundle passes even when one explanatory line is below a stand-alone cost. An apparently profitable line fails when the package forces a costly stranded co-product. Re-solve with a different royalty/return/credit branch and compare actual incremental cash once. A discount offered to retain a customer receives no unmeasured retention benefit by default.

### B09 — Replace lever-wide bans on real-world learning with estimand-specific qualification

**Type / priority / confidence:** ambition-limiting design choice; P1; high on logical overreach.

**Location:** §2.3 lines 390–398; §21.3 and §21.8 own-price variation; §24.8 selected adoption; kill KILL-PROG-INVERSION.

The plan's power calculations for annual pricing moves and rare strategic outcomes are useful. They do not establish that every pricing or capital-related causal question requires decades. An annual-list-price elasticity estimate, recovery of underbilled contract fuel charges, prevention of an erroneous rebate, and a randomized approved quote treatment are different estimands. The plan already contains the machinery for own variation and complete opportunity cohorts, but the blanket ban “No real-world claim about pricing, reserves or capital skill” can suppress narrower measurable successes.

**Proposed revision:** Retain the prohibition on unsupported general managerial-skill claims. Replace lever names with an `EstimandAdmission` contract: intervention, authority, unit, horizon, assignment/instrument, interference model, counterfactual, coverage and reachable information target. Read-only Shadow stays observational; an operator-run intervention needs a separate explicitly authorized study mode that records assignment and adherence without adding live dispatch/quoting actuators. Fast quote-to-cash leakage checks can be verified against contractual and cash evidence. Prospective customer experiments, if actually authorized, require their own design. No generic rule should inherit a causal claim from a benchmark.

**Acceptance:** A read-only correlation never passes a causal gate. A deterministic contractual billing correction is validated on its documentary and settlement basis, without claiming price elasticity. A completed properly scoped intervention can qualify its narrow effect even when a broad annual-price-skill claim stays pending. Cross-customer and shared-capacity interference must be considered in the experimental unit.

**Rationale:** The blanket impossibility inference does not follow from the plan's narrower fixed-design power calculations. This is a logical/modeling distinction, not a claim that observational data automatically identify demand curves.

### B10 — Integrate procurement commitments and customer commitments in one liquidity horizon

**Type / priority / confidence:** valuable expansion; P2; high.

**Location:** §§19, 21, 25, 26. Existing spare/crew/maintenance constraints and treasury cash schedules are good foundations. There is no explicit purchase-order, supplier confirmation, receiving, payable-match or procurement-options state machine.

The company can reserve a scarce wear part or book a railcar in one model while its financial side sees only a later invoice. In reality, deposits, cancellation fees, minimum purchase commitments, supplier delays, partial receipts and common supplier concentration link maintenance, plant availability and cash. Merely adding a payable at receipt misses choices before delivery and leaves the company's working-capital policy incomplete.

**Proposed revision:** Add a compact procurement domain: approved demand, request/quote, purchase commitment, expected arrival, partial acceptance, quality hold, invoice, three-way discrepancy, settlement and return. It supplies capacity/availability evidence to maintenance and gross exposure to the company cell. The procurement state should handle hired crushing, purchased aggregate, diesel/energy, explosives, tires, liners and service contractors through typed product/service contracts. A single commitment cannot be consumed by multiple maintenance plans.

**Acceptance:** A supplier failure moves the same event through spare availability, revised production, customer service, cancellation/recovery cash and cash need. A prepaid item does not become inventory before custody. One received part cannot satisfy two orders. Identical dollar liabilities with different due dates produce different liquidity feasibility. Purchasing a higher-cost locally available part can win when it avoids an evidenced plant outage.

### B11 — Add a first-class downstream performance and mix-design value loop

**Type / priority / confidence:** ambitious feature; P2; high on usefulness, empirical effectiveness must be tested.

**Location:** §§16, 18, 21 and 30. The plan understands use-specific qualification and downstream receiving requirements, but it mostly treats the customer specification as an externally fixed constraint.

The more powerful product is a joint quarry/customer optimization: which gradation, shape, fines chemistry and absorption profile minimizes the receiving concrete or asphalt product's total cost while satisfying its performance requirements? This could reveal a premium intermediate fraction or manufactured-sand blend that lowers cement/paste/binder demand, improves workability, or reduces rejected loads. It creates an engineering basis for value beyond commodity price or delivered radius.

**Proposed revision:** Define a purpose-limited `DownstreamPerformanceContract` using an authorized mix-design/test pack. Couple aggregate slate and blending choices to receiving mixture response, cost, energy and lifecycle metrics with uncertainty and experimental support. Start with a narrow concrete-mixture use case, then asphalt and stabilized base. Expose the customer's total functional cost and the producer's captured cash separately; do not assume all created value becomes producer margin. Use shared typed materials and simulation interfaces with FrankenSim and relevant chemistry/concrete/asphalt siblings rather than duplicating their solvers.

**Acceptance:** On a held mix-design panel, an aggregate alteration must pass required fresh and hardened performance tests and its economic comparison. Include a counterexample where improving packing worsens workability or durability. No untested blend receives certification through arithmetic alone. A Pareto card reports producer cash, customer cost, performance and material/energy use, with the actual trade-offs.

**Primary source:** FHWA, “Improving Concrete through Optimizing Aggregate Gradation,” [Primary source](https://www.fhwa.dot.gov/pavement/concrete/trailer/resources/hif17038.pdf); TxDOT aggregate guidance, [Primary source](https://www.txdot.gov/manuals/mnt/pdm/materials_investigation_and_selection_information/concrete_mat-i1014264/_aggregates-i1051729.html). These support the physical/economic mechanism; they do not guarantee a particular savings estimate.

### B12 — Put multi-project portfolio interactions into the capital contract

**Type / priority / confidence:** ambitious specification expansion; P2; high.

**Location:** §26 `CapitalCandidate`/`CapitalComparison`, §27 company allocations. The existing text explicitly binds liquidity and shared resources; it does not specify the portfolio search/validation problem.

Evaluating a list of individually coherent project NPVs is not enough when a new terminal depends on a rail agreement, two expansions cannibalize the same demand, or a quarry renewal and water project share a permit. The best set can contain a negative stand-alone project because it unlocks a larger complementary project, or exclude a positive one because it consumes the only funding/permit/rail window needed by a better combination.

**Proposed revision:** Extend capital candidates to an explicit project-dependency/hyperedge graph and multistage portfolio policy over dated resources. Represent prerequisites, mutual exclusion, joint fixed costs, shared upside caps, construction crews, bridge supply, financing covenants and abandonment. Decompose the large problem while independently checking the combined feasible schedule and cash. Price the option to defer individual projects while preserving evidence and rights expiration.

**Acceptance:** A fixture where ranking individual NPVs chooses the wrong pair must be solved correctly. Include complementarity, cannibalization, mutually exclusive land reuse, renewal deadline, correlated demand/fuel/water shocks and financing-date constraints. Output a bound or an explicit unresolved portfolio comparison rather than an unsupported optimum. Full valuation uses one external cash ledger so intra-portfolio synergies are not counted in both projects.

### B13 — Qualify domain accounting separately from agreement with FA

**Type / priority / confidence:** verification-completeness improvement; P1; high.

**Location:** §39.3 ADR-ACCT-21, §39.7 sampled parity; §25.4 policy classification. The plan correctly admits that FA does not infer GAAP/tax policy and that a balanced journal does not prove coverage. It should turn that limitation into an explicit gate.

The pure-Rust fold and FA worker consume already-classified economic effects and reviewed amounts. Exact parity can therefore share a common wrong classification. Both can agree perfectly after a transaction is assigned to the wrong legal entity, costs are included in inventory twice, an inward freight expense is misclassified, or a royalty is recognized under the wrong trigger. A robust bridge proves transfer and posting, not the original economic interpretation.

**Proposed revision:** Add an independently prepared `AccountingPolicyOracle` corpus at the domain boundary. The oracle starts from original contracts, tickets, custody, invoices and instrument facts, not from the producer's `EconomicEvent` classification. It states expected recognition/cutoff/amount/dimensions or an explicit unresolved policy. Keep separate result fields for source completeness, business classification, arithmetic, bridge identity, actual booking and consolidation. The known-answer arithmetic cases already in §25 are the start, not the whole oracle.

**Acceptance:** Inject a wrong but balanced revenue/expense classification and demonstrate that FA parity still passes while the independent domain gate fails. Apply a correct journal to the wrong entity/period and fail scope. A policy uncertainty should preserve the underlying raw financial event and a scoped blocker rather than being mistaken for a posting failure.

### B14 — Evaluate FA’s existing population-manifest capability under a qualified pin

**Type / priority / confidence:** integration opportunity; P1; high for inspected source, no runtime proof claimed.

**Location:** §39.4 and §39.8 UA-FA-2/7; §25 expected-effect close manifest.

The historical-pin retrieval issue is consolidated in A03.

At reachable commit `f32c64a610fc1a3ab19f950d4f98057927ee29f9`, the source still has the bounded 128-row, 32-summary-leg, 8192-byte child detail limits. It also contains `external_subledger/manifest.rs`, which describes a separately reviewed expected feed population: child batch commitments, gross debit/credit totals, effective window and detail-row total. The source caps manifests at 4096 children/total cells and 1 MiB. This is useful for the outer population check; it deliberately does not claim source-system truth or relax child-batch limits.

**Proposed revision:** Supply a reachable full old commit/source bundle or qualify an explicitly chosen current commit. Before creating a parallel outer-manifest protocol, evaluate FA's native manifest as a candidate under the existing source-roster and receipt contract. Keep the source-side independent coverage proof local/domain-owned and map it to FA's declared population verification. Update upstream asks to distinguish source observed, API reachable, runtime witnessed, and still missing capability.

**Acceptance:** Missing and unexpected balanced child batches are found even when net totals agree. An empty roster requires a supported zero-population declaration. Changed child bytes fail the expected commitment. Source truth/coverage remains a separate result from FA manifest equality. No headline adoption claim is made from README or source alone.

**Pinned source URLs inspected:**

- [GitHub source](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa-journal/src/external_subledger.rs) (blob `2ece9f4bcad358cd56f2afecd881840d909fdeaf`).
- [GitHub source](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa-journal/src/external_subledger/manifest.rs) (blob `d0238c36a1d0821083c8f425e0051c9ff8ebb189`).


### B15 — Make the distinction between observational Shadow, operator intervention and simulated contrast executable

**Type / priority / confidence:** unresolved evaluation-contract boundary; P1; high.

**Location:** §2.3 physical-lever measurability and power horizons; §20.8 GATE-DISP-02 lines 3243–3263; §24.8 lines 4316–4325; §38.8 MVC-2 at line 8373; §40.7 block conventions.

The plan already contains the crucial sentence in §24.8 that selected operator adoption supports scoped concordance, without a causal uplift claim. Preserve it. The remaining problem is that the field pathway and the advertised 13/49-shipping-day blocked-dispatch pilot do not define an executable assignment/intervention contract. A source-data grant and read-only collector cannot themselves produce the counterfactual dispatch day. More observations or a smaller standard error cannot repair that missing design.

**Proposed revision:** Every evaluation binds `EvaluationDesign::{SimulatorPairedContrast, ObservationalConcordance, OperatorRandomizedTrial, QualifiedQuasiExperiment}`. Observational validation estimates prediction/reconciliation on its actual support. Simulated candidate and comparator arms estimate the conditional model contrast. An operator-run trial requires separate explicit authorization, randomized assignment or a specified identification strategy, assignment unit, implementation/adherence record, eligible roster and pre-treatment covariates, independent measurement, spillover model, carryover and analysis rules. The platform can remain read-only with respect to dispatch hardware: a qualified operator implements the assigned policy and the collector records what happened. Unknown adherence does not become treatment compliance.

At a shared quarry queue, individual trucks ordinarily interfere through loader and gate congestion. A proposed day or shift block must account for inherited backlog, inventory and schedule state; “pair the same loads” cannot make the unrealized real-world arm observable. A crossover may require a specified carryover model or washout; a parallel or stepped design requires its own assumptions. The report should state which estimand is identified under which design, rather than borrowing the paired simulator's variance formula.

**Acceptance:** Feeding the exact same observational export to all four design labels must not grant four kinds of evidence. A retrospective replay cannot produce a field-causal receipt. An authorized randomized trial with recorded assignment and adherence can qualify only its covered operational effect. Non-adherence, cross-day carryover and shared-capacity interference each produce the predeclared analysis/eligibility consequence. The 13/49-day figures remain planning sensitivities until the actual design, effective independent units and service-tail requirements are qualified.

**Why this is the right revision:** It reconciles the plan's own good no-causal-uplift sentence with its operational pilot language. It expands the path to real evidence without quietly adding actuators or making unsupported causal claims.

**Further study details:** distinguish intention-to-treat from the effect of actual adoption; predeclare override handling, opened opportunities and service outcomes; qualify logged-policy evaluation only where action support and sequential assumptions hold. A sophisticated estimator cannot identify actions never tried or repair unmeasured confounding by declaration. Store a `CausalStudySpec` and `CausalEvidenceCard`, and use the resulting scoped evidence to correct the private simulator. Primary method precedents: [Primary source](https://arxiv.org/abs/2009.00148) and [Primary source](https://proceedings.mlr.press/v70/wang17a.html) . Flagship 2 develops the product path.

## IV. Architecture, reproducibility and delivery

### A01 — The M1 completion bead depends on itself

**Classification:** definite document/DAG error. **Priority:** immediate. **Location:** §45.3 lines 9432–9433; §47 BD-044, around line 9629.

The M1 stage table assigns both GATE-SCOPE-01 and GATE-VERIFY-01 to BD-044. BD-044 in turn depends on BD-025 and **every bead on an M1 exit row**. Expanding that rule includes BD-044 itself. A literal implementation of the stated `br dep add` handoff therefore creates a cycle or is rejected by a sound dependency manager. The problem is not merely an ambiguous timeline: the graph is not a DAG under its own rules.

**Revision:** distinguish `produces_stage_receipt` from `aggregates_stage_receipts`. Move M1 scope measurement and independent release verification to concrete predecessor beads, with BD-044 only assembling their already-issued receipts; or expressly exclude the milestone aggregator from dependency expansion and model its final verification as a distinct external transition. Generate the bead graph and stage-owner table from one representation. Do not let the aggregator certify its own completed status.

**Acceptance:** expand symbolic dependencies, detect self-edges and strongly connected components, then topologically order the complete M0–M1 graph. Include this document's BD-044 self-edge as a negative fixture. Also validate that native root-last intake BD-010 has a path to the actual ledger implementation (BD-008), rather than relying only on its current wire-type dependency BD-003.

### A02 — The promised registry completeness check is not satisfied by the supplied document

**Classification:** definite internal inconsistency. **Priority:** immediate. **Location:** §0.5 lines 219–221; §38 lines 8248 and 8347; Appendix H.1.

The plan says assembly fails for a cited registry path without an Appendix H row. `registries/m0_week1_mirror.toml` occurs twice, but H.1 lists only six registries and omits it. A mechanical extraction finds seven distinct fully qualified registry paths and six registered paths. Several additional governing registries are referenced by basename only, including `refusals.toml`, `action_classes.toml`, `forecast_lanes.toml`, `witness_policy.toml`, `power_register.toml`, and `distribution_targets.toml`.

**Revision:** define one registry inventory with canonical repository-relative paths, schemas, owners, direct consumers, and generated views. Generate H.1 and validate both fully qualified and context-relative references against it. Make the assembly report a released artifact with the input manifest digest; do not treat a narrative statement that a checker exists as evidence that this attachment passed it.

**Acceptance:** this exact attachment fails on the omitted mirror registry. After revision, every operative registry resolves, and adding a basename-only unknown registry also fails. No additional architecture framework is needed: this is a small completeness check on a finite inventory.

### A03 — Make every historical source pin reachable and package the evidence needed to reproduce the plan

**Classification:** observed reproducibility gap, not proof of an incorrect historical claim. **Priority:** immediate. **Location:** §§0.1–0.2, 35, 37, 39–40.

Read-only GitHub checks successfully retrieved `asupersync@v0.7.0` and `franken_mining@f3134cb2`. The asupersync manifest supports the plan's separation of the slim runtime profile from default features, and its determinism helper does instantiate `LabConfig::new(seed)` for each seed. Mining's authz contract explicitly admits its in-memory nonce gap. Those are real, useful checks.

In contrast, the cited FrankenSim `1db0c11699` and franken_accounting `455fd0fd` were not resolvable through the connected GitHub repositories: the responses specifically reported no commit at the supplied ref. Current repositories are accessible. This could reflect unpushed commits, rewritten history, a different remote, or access limitations. It does not establish that the source claims are false. It does establish that these checks cannot currently be reproduced from the public locators provided. The attachment also lacks its cited MOR_CASE, verification ledger, source receipts, hypothesis scripts, registry files, and plan assembler. I cannot independently audit the claimed 959-row case file or 145-row verification exercise from this file alone.

**Revision:** release a `PlanEvidenceBundle` with the source plan digest, immutable full commit IDs, reachable source archives where necessary, blob digests, Cargo locks, feature unions, toolchains, and the exact research/verification records needed by load-bearing claims. Every premise should separately record `CheckedAtPinnedSource`, `ObservedWorkingTree`, `ReportedInCompanion`, or `NotReproducedHere`. This preserves the plan's own correct distinction between the unpinned FA experiment and a future pinned gate.

**Acceptance:** on a clean host, an automated read-only reproduction resolves all pins and source locators and reruns the named known answers. A missing source is an explicit unresolved premise. Current HEAD is never silently substituted for historical evidence.

**Inspected references:**

- [GitHub source](https://github.com/Dicklesworthstone/asupersync/blob/v0.7.0/Cargo.toml) (blob `5734e7d230d56740105c767f431aacdee9a6b46c`).
- [GitHub source](https://github.com/Dicklesworthstone/asupersync/blob/v0.7.0/src/lab/oracle/determinism.rs) (blob `9c7f20878dd8f671f92374c382a1c3f1b287fffc`).
- [GitHub source](https://github.com/Dicklesworthstone/franken_mining/blob/f3134cb2/crates/fmine-authz/CONTRACT.md) (blob `c670e8df1f43f4070e928eb5f53e3e77af3d2472`).
- [GitHub source](https://github.com/Dicklesworthstone/franken_mining/blob/f3134cb2/crates/fmine-ledger/src/verify.rs) (blob `78aeb1728e2f80c16b19f8bc82cc8601c96ac01f`).

**Additional reuse opportunity:** at reachable FrankenSim revision `986403454878a41ae315d4b88664c863264c00d8`, the mineral-processing and nonideal-residence guides describe retained inventories, bypass, stagnant/active compartments, stops and restarts. These are candidates for scoped transient-material reuse, not a drop-in pond clarification model; the guide excludes settling, changing fill levels and chemistry. Requalification must preserve those exclusions. Sources: [GitHub source](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/data/matdb/seed-v1/MINERAL_PROCESSING.md) and [GitHub source](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/data/matdb/seed-v1/MINING_NONIDEAL_RESIDENCE.md) .

### A04 — Exact internal money needs an exact external codec

**Classification:** missing interoperability contract with a concrete failure mode. **Priority:** before wire schemas freeze. **Location:** §9.4 lines 814–835; §§12, 34–35, 39.

`i128` minor units and `ExactRatio { num: i128, den: u128 }` are sound internal choices, but the common JSON envelope does not specify a canonical cross-language representation for these integers. The FA boundary's exact-money requirement does not automatically protect CLI/MCP projections, JavaScript clients, manifests, or signed artifacts. JSON parsed through binary64 loses integer precision above 2^53: 9007199254740993 becomes 9007199254740992. Large sequence IDs, nanosecond timestamps, exact rational denominators, and aggregated money may reach this issue well before a single invoice does. Arbitrary-precision support in one Rust serializer does not repair an incompatible receiver.

**Revision:** require canonical base-10 strings for all 128-bit integers and integer components of rational values. Pin sign, leading-zero, canonical zero, denominator positivity, range, and normalization rules. Keep ordinary bounded counters as JSON numbers only where the schema proves their interoperable range. Specify signed canonical bytes independently of human display formatting, including Unicode handling, object order, unknown fields, negative zero, and version tags. RFC 8785 explicitly recommends strings for higher-precision integers; adopting JCS itself is optional, but a named interoperable encoding is not.

**Acceptance:** round-trip boundary values through Rust, a JavaScript MCP client, and the independent verifier; hash and signature outputs remain identical. Test 2^53±1, i128 limits, reducible fractions, denominator zero, duplicate keys, large timestamp values, and noncanonical numeric strings. JSON `Value` intermediates must not silently alter exactness.

**Source:** [Primary source](https://www.rfc-editor.org/rfc/rfc8785.html) §3.1 and Appendix D; [Primary source](https://docs.rs/serde_json/latest/serde_json/struct.Number.html).

### A05 — Complete the durable storage contract beyond process-crash retry

**Classification:** material specification gap. **Priority:** M0 foundation. **Location:** §13.3–13.7 and §35.7.

Root-last publication, syncing durable content, fenced writers, exact business-effect identity, lost-ack recovery and `WitnessCheckpoint` are good design choices. Section 13.4 also pins reachable bytes under the applicable retention policy. They do not specify everything needed for the stated durable guarantee across both macOS and Linux. The remaining gap is the operational semantics: exact file/directory durability barriers, storage backend failure model, power-loss contract, backup restoration procedure, checkpoint construction/compaction/garbage collection, and retention-driven deletion behavior. Killing a process after `write` is not equivalent to losing volatile disk caches after a reported commit. A correct journal can also become operationally unusable if replay is unbounded or a pinned CAS object is collected.

**Revision:** add a narrow `StorageDurabilityProfile` for admitted filesystem/device/backend combinations. Name the linearization point, acknowledge only after the required content and namespace durability barriers, and distinguish process crash, kernel crash, power loss, ENOSPC, I/O error, corruption, and complete disk loss. Implement verified checkpoint snapshots that preserve event identities and source reachability, pinned-root-aware garbage collection, versioned readers, and an authenticated backup/restore workflow. Set measured restore-time and replay-lag targets per actual workload instead of inventing a universal number.

The immutable-ledger rule and tenant data-grant retention must also coexist: allow deletion of authorized encrypted payloads or a lawful retention transition while retaining only permitted tombstone/proof metadata. Define what remains reproducible after such deletion; do not promise full replay and complete erasure simultaneously.

**Acceptance:** inject failures between every publication barrier, including failed flushes and disk-full states; restore a backup on a clean host, replay to an independently witnessed head, then retry an already committed business effect and observe no duplicate. Run long-lived checkpoint/GC trials with active old cuts. Separately qualify the macOS and Linux backends.

**Sources:** SQLite's atomic-commit engineering describes storage assumptions and failure injection, [Primary source](https://www.sqlite.org/atomiccommit.html). Apple's fsync manual distinguishes flushing to the drive from flushing its cache, [Primary source](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/fsync.2.html). These support the need for an explicit contract, not a guarantee that every device honors it.

### A06 — Public truth commitments must hide low-entropy worlds

**Classification:** security design gap; exploit is conditional on an unsalted public truth digest. **Priority:** before confirmation. **Location:** §§13 and 31–32, especially `WorldCommitment`, `holdout_commitment`, `transcript_commitment`.

The new plan correctly rejects mining's exposed seed and places truth behind a separate principal. But an ordinary content hash is binding, not necessarily hiding. The inspected mining code computes `truth_commitment = sha256(canonical_truth_bytes)` without a randomizer. If a public commitment refers to one of two observationally equivalent worlds whose complete canonical payloads are enumerable, a candidate can hash the candidates and identify the held truth without reading the sealer's files. Signed digests do not stop this offline equality attack. Public deterministic CAS identifiers can create the same issue if they fingerprint sensitive low-entropy payloads. Unknown high-entropy fields could defeat this particular dictionary attack, but they are not a specified hiding construction. No implemented aggregates leak is alleged.

**Revision:** keep unsalted content digests internal where appropriate, but publish domain-separated randomized commitments for hidden truth, assignment, and sensitive transcript data. The high-entropy randomizer stays under sealer custody until an authorized opening, is fresh per commitment, and is independent of disclosed simulation seeds. Bind the schema, purpose, context, length, and artifact bytes. Do not publicly expose the internal digest alongside the hiding commitment. Keep algorithm agility and authoritative opening receipts.

**Acceptance:** an adversarial fixture enumerates two observationally equivalent canonical worlds from a public menu. Its unsalted negative control is distinguishable, while the revised protocol exposes neither the matching digest nor the hidden randomizer. Verify valid openings and rejection of wrong salts, contexts, bodies, and cross-run replay. A finite attack test is regression evidence; the construction must have a documented hiding/binding argument.

**Sources:** inspected mining source [GitHub source](https://github.com/Dicklesworthstone/franken_mining/blob/f3134cb2/crates/fmine-gen/src/seal.rs) (blob `2172978c22d0c7e88d43b0f354bfdddfcf1bdf4c`); RFC 9901 discusses entropy and computational hiding for salted hash disclosures, [Primary source](https://www.rfc-editor.org/rfc/rfc9901.html) §§9.3–9.4. Applying that principle to this gym is this review's design inference.

### A07 — Start clean, pinned verification at M0 and define actual independence

**Classification:** implementation risk. **Priority:** before calling the first foundation gate passed. **Location:** §40.3 says clean checkouts start at M2, while M0/M1 require pinned conformance.

A different OS user separates permissions. It does not by itself create an independent implementation, a clean build, or an independent scientific observation. The plan already recognizes oracle and source independence elsewhere; the release contract should say which independence is being claimed. Pinned conformance is already mandatory at M0/M1. The revision closes its enforcement gap by making clean immutable source/build inputs explicit from M0; a freshly created checkout is not itself essential when an equivalent immutable snapshot is proven.

**Revision:** build admission artifacts from a clean immutable source tree from M0, with all compile-time inputs, generated code, environment values, proc macros/build scripts, toolchain, dependency checksums, and feature unions in the manifest. Define independent custody, independent recomputation, independent implementation, and independent empirical measurement as separate properties. An offline verifier should have a small, documented trusted code base and independently specified critical arithmetic/encoding tests. Do not force hand-written cryptography or a second ad hoc JSON parser merely to satisfy the phrase `std-only`; either use audited admitted Rust primitives or include their owned implementations and test evidence explicitly.

**Acceptance:** alter an untracked generated source or environment-dependent build input and show the build is rejected or produces a new manifest. A shared intentionally defective domain helper must be caught by an independently derived oracle at its boundary. A mere UID change cannot satisfy an independent-measurement claim.

### A08 — Admit deterministic parallel kernels when measurement justifies them

**Classification:** optional performance extension, not an existing correctness defect. **Priority:** P2. **Location:** §13.4 lines 1433–1435 and §16.1 compute budget.

`max_threads = 1` is scoped to the pure-kernel `KernelCtl`. The plan already runs independent worlds across 12 performance cores and discusses eight shared workers. A serial kernel is a defensible M0/M1 reference. It should not become a permanent prohibition on useful deterministic intra-kernel parallelism when measured workloads justify a qualified implementation.

**Revision:** retain the serial reference and existing cross-world concurrency. Add an optional parallel admission with fixed logical partitions and reduction trees, deterministic tie handling, explicit overflow/refusal semantics and a reproducible operation contract. Exact integer arithmetic can still overflow differently under reassociation; prove the accumulator range or use sufficiently wide admitted arithmetic. Floating-point bitwise portability needs a separate qualified implementation. Compare cost and throughput before making the extra complexity mandatory.

**Acceptance:** admitted kernels produce identical canonical outputs and refusal behavior at 1, 4 and 16 threads on both target ISAs, including adversarial ordering and cancellation cases. Event identities and keyed exogenous draws remain unchanged. Report actual speedup on a representative bottleneck; if there is none, retain the serial path without treating it as a failed architecture.


### A09 — Add version migration, bounded decoding, and event-progress contracts

**Classification:** missing lifecycle details. **Priority:** before persistent formats become difficult to change. **Location:** §§9, 12–13, 32, 34–36.

The plan versions every major object but does not say how an old event stream remains readable after a schema or economic-rule change. Immutable hashes prevent silent rewriting; they do not supply migration semantics. The existing `ExactRatio` already uses bounded i128/u128 components, gcd reduction, canonical zero and checked-overflow refusal. That is sound. The remaining work concerns aggregate parse, traversal, pivot/iteration and event-progress budgets, including recursive provenance, decompression and zero-time event cascades.

**Revision:** separate immutable source events, versioned interpretation, and materialized projections. An upcast must be pure and explicit, preserve source identity, and never backdate new knowledge. Preserve old readers or reproducible old builds for archival replay. Set maximum encoded/decompressed size, nesting, reference fan-out, checked-arithmetic work and pivot/iteration count, and same-timestamp transition count. A Zeno-like cascade returns a typed study/model fault without advancing the simulated clock, silently dropping events, or fabricating a terminal state.

**Acceptance:** replay a pre-migration signed bundle under both its original semantics and an explicitly named revised interpretation. They cannot share an unlabeled result digest. Exercise a decompression bomb, recursive reference cycle, a bounded-rational overflow/work-budget case, and same-timestamp event loop; each stops within its budget and preserves the committed head.

### A10 — Add an explicit path from compiled policies to actual model-in-the-loop agents

**Classification:** high-value ambition addition. **Priority:** architecture now, gated later. **Location:** §§32.3–32.5; §34; RISK-08.

M1 confirmation deliberately accepts only data programs interpreted by a trusted, metered interpreter. Those policies can be stateful and adaptive, so this is not a criticism that the gym evaluates only static rules. It is a distinction about what has been measured: performance of a compiled policy artifact is not the same estimand as an online language-model agent that reads evidence, reasons, calls solvers, revises a plan, and negotiates a multi-desk workflow. Live agents currently appear in discovery; BL-A8 is a reference diagnostic. No later admission path is specified for their confirmation.

**Revision:** keep the M1 trusted interpreter and add a later `InferencePolicyArtifact` protocol. Bind the requested model/deployment identity and observed service fingerprint, available tokenizer/version information, system and task prompts, context construction, memory rules, tools, randomness, and token/call/cost/latency budgets. For hosted services, do not pretend that a deployment label proves immutable weights or internal routing when those are not observable. A separate inference broker receives only the authorized observation projection and can contact only an approved endpoint. The sealer never grants the model general network/file access or hidden truth. Record model responses for exact trace replay; qualify repeated fresh executions statistically rather than claiming that replaying a recorded response proves a stochastic endpoint deterministic. Treat endpoint drift and inaccessible historical model versions explicitly.

**Acceptance:** confirm a real reasoning agent and a compiled policy on common offered opportunities and matched budgets, with separate labels. Plant hidden-world canaries and prove they are never included in prompts/tool results. Verify frozen context and costs, reject undocumented model changes, and report performance both before and after inference costs. Local model workers can use the same broker protocol without a remote endpoint.

### A11 — Allow carefully separated fictional multi-firm research

**Classification:** ambitious optional research lane. **Priority:** after single-firm benchmark integrity. **Location:** §21 competition wall; §32 one-controlled-firm restriction.

One controlled real firm is an understandable deployment boundary. It need not prohibit a wholly fictional research gym with multiple independent policies, synthetic private states, entry, bargaining, capacity competition, and regulated auction mechanisms. Frozen rivals omit endogenous adaptation precisely where a strategic policy can fail. The existing world families partly compensate, but they do not measure mutual learning or strategic stability.

**Revision:** define an isolated `SyntheticMultiFirmResearch` world with no real rival identities, tenant data, live commercial outputs, or route into production decisions. Evaluate firm value, buyer outcomes, resource efficiency, strategic stability, and undesirable coordination separately. Use it to discover adversarial response models that later challenge the ordinary single-firm gym, not to issue live coordinated prices. Record that its scientific claim and authority are different from operator decision support.

**Acceptance:** show a policy that wins against frozen rivals but fails against independently adapting rivals, and a robust policy that survives both. No research output can enter a tenant commercial training/decision lane without an explicit, separately reviewed transfer rule.

### A12 — Turn performance and observability into product contracts

**Classification:** missing operational service-level detail. **Priority:** M1/M2. **Location:** §§13, 24, 34–36, 43.

The plan has careful statistical compute caps and gate counts, but little specification of user-visible latency, data freshness, ingestion lag, storage growth, restore time, and degraded operation. A correct state model with a twenty-minute dispatcher query is unusable. A stale cache that remains technically valid at an old cut can quietly leave a manager making yesterday's decision.

**Revision:** define workload-specific service objectives: scale-ticket ingestion to usable cut, dispatch comparison p95, campaign replan time, maximum evidence staleness by decision, study worlds per core-hour, storage per site-year, and restore/replay time. Derive thresholds from the user's actual decision deadline and representative data, not arbitrary round figures. Expose both observation freshness and processing lag, plus the committed head used by every query. Add offline/disconnected collection, resumable imports, and visible conflict handling for field deployments.

**Acceptance:** stress realistic burst arrivals and long historical ledgers, terminate the collector during an export, and reconcile sequence gaps after reconnection without double posting. A client must never mistake a successfully served stale cut for current evidence. No added telemetry may bypass the tenant visibility rules.

### A13 — Keep the full ambition, but bring useful vertical slices and data acquisition forward

**Classification:** delivery design improvement. **Priority:** roadmap revision. **Location:** §§6, 35–36, 45–47.

The existing wedge is a good choice. Yet the first formal product milestone takes three months for seven foundational crates and dozens of gates while expressly claiming no deployed quarry simulation; the full six-link trace arrives at month six, and tenant evidence remains conditional until M2/M3. Package counts and procedural artifacts are not direct measures of useful capability. The plan's own mining lessons warn that infrastructure can grow while the first domain loop remains open.

**Revision:** preserve the end-state and evidence gates, but organize work around progressively executable vertical slices: one actual source record to typed claim; one parcel through production and sale; one corrected ticket through custody and cash; one decision with a counterexample and an evidence request; one sealed paired policy trial. Keep them running throughout M0/M1 rather than waiting for every package to mature. Start the operator data-access program in parallel at M0: specified export examples, join-key map, source-quality checklist, grant template, and a partner commitment milestone. A real partner is not needed to run the synthetic gym, but the team should learn early whether its proposed workflow solves a real adoption problem.

Treat package caps as revisable architectural budgets. Preserve the existing requirement for real consumers and measured integration cost; keep the cap's role distinct from whether a scientific or operational result is correct. Every new feature should add either a decision, an observation that can change a decision, or a verified capability. Human-facing graphical views should arrive with the first useful site workflow, using the same query layer, rather than leaving the manager waiting until the M3 TUI.

**Acceptance:** at regular short intervals a fresh agent and a human operator can complete a progressively richer domain job from the shipped surface. Report demonstrated capability, measured effort, and unresolved empirical dependence separately. A milestone can be administratively complete without every optional capability, but the product name must state which flagship was actually accepted.

### A14 — Make the build runner explicit and consistent with the owner's no-GitHub-Actions rule

**Classification:** implementation requirement. **Priority:** before adding CI configuration. **Location:** every generic `CI` reference, especially §§35, 40 and 45.

The plan repeatedly says CI without identifying the runner. It should explicitly use the owner's `dsr` project and approved build workers, with no GitHub Actions workflows introduced by implementing agents. The source repositories and pinned checks can still be on GitHub; runner identity and execution provenance belong in the verification receipts.

**Acceptance:** the build instructions and AGENTS rules name the approved runner, workflow generation cannot introduce `.github/workflows`, and receipt manifests identify the actual runner/host/toolchain. This is a preference/consistency requirement, not a scientific flaw in the aggregates model.

## V. Eight flagship extensions that raise the ambition

These are proposed product and research programs, not claims of already-demonstrated returns. Each integrates several existing strengths and has a concrete acceptance task. They should become named capabilities with accountable demonstrations, rather than another catalogue of optional nouns.

### Flagship 1 — A private twin that improves with the operator's own evidence

Make `TwinCalibration` a separately admitted purpose inside one tenant. Connect tickets, plant measurements, actual work windows, assays, maintenance, contract terms and collections to the relevant physical and economic parameters. Keep observation support, biases, changed equipment, missingness and source revisions visible. A fitted coefficient is a restricted derivative of its training data and does not become public merely because it is small or appears inside a simulator.

The important product behavior is selective improvement. A new moisture campaign might tighten payload estimates while leaving demand elasticity unidentified. A belt-scale correction might improve mass reconciliation without proving a crusher-yield law. The system should show exactly which decisions become better supported after each evidence update and which do not.

Maintain distinct calibration, model-selection and prospective evaluation roles. Withhold whole operating periods or mechanism regimes where dependence requires it. A good fit to a customer's history earns only its supported prediction/model claim. Actual operational improvement requires the separate causal lane below.

**Flagship acceptance:** two otherwise identical private twins receive different authorized measurement histories. The richer twin supports a narrower, correct decision on a held operating period. It remains uncertain on an unmeasured mechanism, and none of its fitted state can appear in another tenant, the public twin or a public benchmark. A grant expiry produces a defined model/artifact lifecycle. This operationalizes I14, I02, I10 and A05.

### Flagship 2 — An operator-run experimental science platform

Complete the loop from a proposed change to a measured effect. The platform constructs an eligible opportunity roster, proposes a study, freezes its assignment and analysis, records what authorized people actually do, and evaluates the resulting outcomes. The software retains its no-actuator boundary. Human implementation is part of the recorded study, not an assumed consequence of displaying a recommendation.

Start with a narrow operational estimand: the effect of an appointment policy on a declared mix of offered loads; the effect of an approved campaign sequence on qualified production and service; or the effect of a measurement protocol on inventory-estimation error and decision loss. Choose the experimental unit to match interference and carryover. A treatment applied to a loader can affect every truck in the queue. A campaign can leave stock and wear that affect the following week.

Record assignment probabilities, opening state, eligible units, treatment offer, adherence, overrides, service limits, outcome lag, spillovers and analysis population. Distinguish intention-to-treat from the effect of adoption. Preserve null and adverse findings. Qualify quasi-experiments and off-policy analyses under their own assumptions rather than giving them randomized-study status.

**Flagship acceptance:** recover a known simulated intervention effect, expose confounding in a selected-adoption example, handle noncompliance and carryover according to the frozen design, then complete one prospective operator study at its actual support. The payoff is cumulative empirical credibility and a disciplined way to correct the private simulator. B15 is the contract-level revision; this is its product program. Method precedents include [switchback designs with carryover](https://arxiv.org/abs/2009.00148) and [off-policy evaluation under explicit support assumptions](https://proceedings.mlr.press/v70/wang17a.html).

### Flagship 3 — Design aggregate products around downstream functional performance

Extend use-specific pass/fail qualification into joint quarry/customer product development. With authorized local mix and test data, evaluate how aggregate grading, shape, texture, fines character and absorption affect the receiving mixture's supported performance and cost. Candidate decisions include a new intermediate fraction, a manufactured-sand blend, a changed shaping stage or a revised customer blend recipe.

The relevant output is the cost of an accepted functional result: for example, a declared concrete volume meeting its required fresh and hardened properties, or a placed asphalt quantity meeting its supported performance criteria. Aggregate price per ton is one input. Binder, water, admixture, transport, handling, rejection and performance requirements may change the ordering. No general source rating should be allowed to stand in for local performance evidence.

Keep three outcomes explicit: customer value created, producer cash captured, and measured resource/service consequences. The producer may create value it cannot capture, or win a price increase without any physical efficiency gain. Appendix C already recognizes that distinction; promote it into the score and the product-development workpaper. Avoid assuming a universal willingness-to-pay model.

**Flagship acceptance:** a held panel includes a cheaper-per-ton aggregate that loses on supported functional cost; a fines-rich option that creates value under the right qualified formulation; and a packing improvement that fails because workability or durability deteriorates. The accepted recommendation must survive actual blend/performance evidence and company cash accounting. This joins P03, P10 and B11. [FHWA's aggregate-gradation work](https://www.fhwa.dot.gov/pavement/concrete/trailer/resources/hif17038.pdf) motivates the mechanism, not a universal savings percentage.

### Flagship 4 — Buy and design evidence as a constrained operating activity

The plan already includes flip margins and information value. The next step is to make the measurement operation itself executable: where a sample is taken, which material it represents, preparation loss, lab queue, method precision, repeated-lab effects, staff availability, turnaround time, cost and the possibility that the result is inconclusive.

Optimize portfolios of measurements against the decisions they can still change. A precise sample from the wrong pile face can be less valuable than a noisier representative sample. A survey, check weight and moisture campaign may jointly distinguish scale bias from density and water error when no single observation can. A perfect result arriving after the last feasible dispatch change has little value for that decision.

Support Bayesian expected value when the prior is admitted, minimax expected-regret reduction when only a diagnostic model and ambiguity set are admitted, and worst-realization analysis when that is the intended robustness criterion. These criteria require different expectation/adversary orderings. Do not manufacture prior probabilities merely to make a dashboard display an EVSI dollar figure.

**Flagship acceptance:** the planner chooses among sampling support, assay type and timing under a fixed budget; it selects the right joint campaign in a shared-bias case and declines an expensive test that cannot change a feasible action. Reproduce I08's prior-free test example and a case in which no world is eliminated but expected decision regret still falls. This is a testable experiment-design capability, not merely an “uncertain—collect more data” message.

### Flagship 5 — Synthesize the process, operating schedule and capital portfolio together

The current process and capital components make a strong foundation for a more ambitious search over plant topology. Candidate changes can include prescalping, screen recirculation, shaping, surge storage, dry classification, washing, filters, stockpile access, conveyor layout and pump redundancy. The capital problem should also include terminal commitments, rail access, source renewal, permits and construction resources.

For each configuration, generate a realizable mode sequence, qualified product vector, water/energy/wear/labor requirements, commissioning disruption, procurement commitments and cash trajectory. Preserve complements and exclusions: one project can be unattractive alone but essential to another; two attractive standalone expansions can consume the same demand; a delay can preserve an option or lose a permit window.

Use small enumerated topology and sequence families first, with exact feasibility checking and a retained feasible incumbent. Later solvers can use decomposition or mixed-integer methods behind the same witness. An optimization timeout should yield a feasible recommendation and a stated bound or unresolved comparison, never a fictitious global optimum.

**Flagship acceptance:** a larger crusher is dominated by a cheaper screening/storage change; a water treatment investment unlocks a qualified slate; a terminal and source investment are valuable only jointly; and independent NPV ranking selects the wrong portfolio. Evaluate all projects on one coherent external-cash ledger and shared persistent scenario paths. This joins P05–P08, P12, I09, I13, B10 and B12.

### Flagship 6 — Confirm real reasoning agents under sealed observations and economic budgets

Retain the trusted interpreted-policy path as an efficient, inspectable baseline. Add a later confirmation protocol for agents that perform online inference, inspect evidence, invoke solvers and revise a plan during the episode. The estimand becomes the performance of the complete inference policy under its recorded tool, context, compute and cost rules.

A restricted broker should deliver only admitted observations and allowed tool results. Bind the requested model/deployment identity, observable service fingerprint, prompts, context-building policy, memory rules, action schema, sampling controls and budget. Do not pretend an external service exposes its actual weights, tokenizer or routing when it does not. Record responses so the complete trace can be replayed; repeated fresh executions assess the stochastic agent separately.

Charge inference latency and cost to the actual decision context. A more expensive reasoning policy can be excellent for a quarterly capital decision and unsuitable for a truck release. A policy that misses the decision deadline cannot claim the same service outcome as one that acts in time.

**Flagship acceptance:** compare an online reasoning agent, the compiled policy and strong specialist baselines on the same offered opportunities and matched budgets. Preserve lifetime family spending, independent held evaluations and all existing exploit controls. Hidden-world canaries must stay out of every prompt and tool result. An endpoint change creates a new recorded policy version and consumes the appropriate new inferential request. This is A10's research program.

### Flagship 7 — Operate a circular materials business from incoming feed to qualified use

Recycled aggregate deserves a full lifecycle rather than only a substitution parameter. Model source/project history, incoming custody, accepted composition, contamination testing, sorting and metal recovery, rejects, disposal, processing, water, retained inventory, requalification and outbound demand. Gate fees, material purchases, disposal charges and product sales are separate economic events.

This creates new coupled choices: accept an inbound lot or decline it; process it now or store it; exploit a qualified backhaul; sell a recovered fraction into one use or blend it into another; choose cleaning and separation equipment; and respond when a later test changes the status of a previously accepted population. Uncertainty in incoming material must propagate through product and liability outcomes.

**Flagship acceptance:** a seemingly attractive inbound load loses money after supported contamination, reject and disposal consequences; a cleaner stream earns gate revenue and qualified product margin; and a downstream incident traces back through mixed recovered lots without deleting the original custody record. Report producer cash and physical resource consequences separately. This joins P03, P06, B06, B10 and the incident/insurance extension.

### Flagship 8 — A decision cockpit and shared industrial interfaces

The first useful site workflow should have a human-facing view built on the same admitted query surface as the agent. Show the process flows, reclaimable piles, qualification holds, offered demand, operating calendar, binding bottleneck, cash exposures and decision alternatives. For each recommendation, show the exact assumption or observation that could change it, together with the time and cost to acquire that evidence.

Views should preserve useful distinctions: positive direction with unresolved materiality; physically feasible but missing release evidence; operationally feasible but credit constrained; statistically qualified for one cohort but unsupported for another. A single green/red score loses the value of the plan's careful semantics.

Use versioned exchange contracts to connect this enterprise to relevant mining, materials, logistics and accounting projects. Share identities, units, custody, time support, rights and uncertainty through narrow interfaces. A cross-project demonstration should pass a material parcel and its consequences across models without pretending that all repositories share one runtime or that two models' calibration scopes are interchangeable.

**Flagship acceptance:** a manager and a fresh agent independently complete the same operational job, inspect its evidence, revise one supported assumption, and identify the resulting change in feasible actions and cash. The views remain responsive at the actual decision deadline and make stale cuts visible. A cross-project parcel transfer conserves physical quantities and preserves lineage and economic-effect identity. This connects I07, A04, A12 and A13.

## VI. One integrated acceptance season

The detailed findings each propose a small adversarial fixture. Add a single synthetic season that forces the interfaces to work together. Its purpose is to expose failures that separate component tests cannot detect.

| Episode | Deliberate complication | Required behavior |
|---|---|---|
| Opening state | Qualified stock is partly buried; two inventories have the same nominal mass but different accessible faces | Immediate availability follows the reclaim schedule and rehandle constraints. |
| Production | Coarse/fines demand requires a mode change; water storage is close to its dynamic limit | The plant emits a realizable sequence and qualified parcels; relaxed LP output is labeled separately. |
| Weather | A common storm affects inflows, feed moisture, roads and customers | One coherent weather realization drives the affected systems; independent favorable draws cannot be selected desk by desk. |
| Promise | A future manufactured lot awaits an assay, while another order already reserves the same capacity | The system exposes conditional supply, assay lag and fallback; it cannot double-spend future capacity or release an untested lot. |
| Dispatch | A queue consumes the driver's remaining duty window | Delivery and return legality use the actual driver state and applicable rule. |
| Measurement | Belt bias and moisture bias produce a plausible apparent inventory loss | The system buys or requests distinguishing evidence; no automatic sink or write-off appears. |
| Commercial | A coupled product package has one line below its standalone cost | The admitted action is evaluated on its actual complete incremental cash and obligations. |
| Cash | A customer short-pays and related debtor entities share exposure | Receivables, disputes, cash, approved recovery estimates and continuation stay distinct. |
| Quality | A revised upstream test affects already shipped blended lots | The affected population is traced; returns, replacement, installed-material obligations and claims become new events. |
| Capital | A water project and expansion are complementary; two sites share a constrained demand pool | The joint portfolio and reserve projection use the same feasible schedule and common market. |
| Evaluation | A rare null regime defeats a well-behaved average, and a policy changes its digest | Null scope remains honest; lifetime spending remains under the same claim family. |
| Failure/recovery | A commit acknowledgment is lost, storage fills, and the service restarts from backup | No duplicate business effect occurs; durable head, retained evidence and permitted replay are explicit. |

The season should include at least one positive example for every key refusal path: a representative sample resolves a hold; a proper future-capacity promise is feasible; a qualified bundle creates value; an approved estimate revision is supported; and a lawful evidence grant improves a private twin. Measure useful decision completion alongside invalid-action and unsupported-claim rates. A system that avoids mistakes by refusing every profitable feasible action has not completed the flagship.

## VII. Proposed replacement clauses for the plan

These clauses are intended as editorial starting points. The detailed findings supply the reasoning and acceptance evidence; the clauses should be wired into the existing types and registries rather than introduced as a parallel framework.

### Clause 1 — Size ordering and breakage

`SizeGridSpec` uses ascending aperture order for external representation. For a column-vector breakage law, daughters may occupy only classes no larger than their parent. The resulting matrix is upper triangular in the external order. A solver either performs upper-triangular back substitution or applies an explicitly recorded decreasing-diameter permutation, solves in that order and maps the result back. The feed bypass remains explicit. An independent dense-system oracle and exact two-class fixture verify bin values, circulating load and external mass closure.

### Clause 2 — Property-specific blend laws

Each property key declares an admitted mixture law and its support. Measured component mass can be extensive on a compatible denominator. A matching test method does not establish additivity of a test index. Sand Equivalent, plasticity, abrasion, reactivity and other response properties remain non-additive unless a specific, independently supported blend model or blend test admits the proposed use. A category label such as “clay indicator” cannot select a linear mixture law.

### Clause 3 — Lifetime inference accounting

The confirmation index counts inferential requests in the registered claim family's lifetime. Policy revisions, checkpoints, users, aliases, comparator changes and analysis changes within that selection scope do not reset it. An exact retry retains its request identity; a new inferential request consumes the next allocated amount. The externally rooted roster allows the verifier to reconstruct the family definition, admissions, abandoned requests and cumulative spend.

### Clause 4 — Two levels of bound certification

A numerical bound receipt states the target contrast, full declared set, paired feasibility, information policy and enclosure/proof method. A separate coverage receipt states whether and under what assumptions the data-derived set covers its target state, parameter, path or distribution. An exact proof over a declared set is conditional until the stronger coverage contract is admitted. Direction, materiality, feasibility, set coverage and numerical convergence are represented separately. Any composition of statistical claims records its combined failure guarantee.

### Clause 5 — Compositional uncertainty and confidentiality

Every decision claim has one required uncertainty-root reference. The root may contain several components, shared latent variables, joint constraints, diagnostic models and structural alternatives. Derived flip boundaries preserve those dependencies. Full provenance, active numerical influence, access restrictions and execution authority are separate relations. Applicable confidentiality restrictions compose by conjunction; satisfying one restriction never silently discharges another.

### Clause 6 — Future production and release

Future manufactured supply has a capability certificate and a capacity-backed conditional promise. The promise records operating sequence, assay and acceptance lead time, expiry and feasible fallback. It does not imply that a nonexistent lot has passed a release test. Actual inventory receives a physical reservation and shipment authority only when the required dated lot evidence is present. Capacity consumption and the later conversion into a physical reservation share one business-effect identity.

### Clause 7 — Complete tour and activity feasibility

A tour certificate binds vehicle and load legality, route and return feasibility, driver qualification and duty state, carrier applicability, dated exceptions and actual schedule. A workplace obligation certificate binds the activity, location, operator, phase and applicable jurisdiction. Mechanical availability, worker eligibility and legal applicability are distinct conditions. Missing contractor evidence creates a conditional result rather than an assumed fresh clock.

### Clause 8 — Survey estimation and accounting

A statistically unresolved residual cannot automatically create a named physical loss, fraud attribution or financial plug. Separately supported corrections and controller-approved estimate revisions follow their own evidence and accounting policies. Quantity estimation, physical attribution, valuation, recognition and posting have separate dispositions. Changing a detection threshold alone cannot change the financial books. All original observations and prior estimates remain traceable.

### Clause 9 — Tenant learning and field evaluation

An admitted tenant-private calibration purpose may use that tenant's authorized evidence in a restricted simulator. Public generators remain public-only, and no cross-tenant reuse is implied. Each evaluation declares whether it is a simulator contrast, observational concordance, operator-run randomized study or qualified quasi-experiment. A read-only collector can record an operator-executed intervention but cannot manufacture its counterfactual. Causal receipts bind assignment, adherence, interference, carryover, outcomes and analysis scope.

### Clause 10 — Exact transport and durable publication

All 128-bit integer quantities and rational components cross JSON boundaries as canonical decimal strings, with explicit range, normalization and rejection rules. Signed bytes are independent of presentation. Publication follows a qualified storage durability profile that names its barriers, acknowledgment point and failure assumptions. Restore, retained checkpoints, old cuts and payload deletion have explicit semantics. Hidden-world public commitments use an admitted hiding construction; internal content hashes do not automatically qualify as public hidden-truth commitments.

## VIII. Implementation sequence without reducing the end-state

### Immediate document repair

Correct the matrix convention, property law, claim-family wording, royalty inference, registry inventory and dependency graph. Make blast measurement/timing semantics lossless. Replace the confidentiality scalar with a conjunction and resolve the tenant-Sim wording. Package the source evidence and repair unresolvable pins. These edits should happen before implementers encode contradictory contracts.

### Foundation work in parallel with the first useful vertical slices

From M0, maintain an executable path from a source record to a claim, from a parcel to custody and cash, and from a decision to a witnessed alternative. Add exact wire vectors, a qualified persistence profile, clean immutable build inputs and the independent accounting-domain oracle. Build these through the approved `dsr` runner and workers, with no GitHub Actions workflows.

At the same time, start the operator-data partnership work: examples of the exports needed, actual join keys, timing and coverage checks, the authorized-use contract, the proposed user workflow and the first measurable decision. A partner is not required for synthetic progress. Early contact is needed to learn whether the private lane's inputs, workflow and value proposition are realistic.

### Close the operational loop at the wedge

Join reclaimability, realizable campaign sequences, pending assays, future promises, driver state, collections and quality incidents. Use small explicit models and the integrated acceptance season. Expand physical detail only where it can change a supported decision or an acceptance result. A deliberately coarse but bounded model is preferable to unsupported precision; that is a fidelity choice, not a reduction in capability ambition.

### Add the learning and product-development loops

Qualify one private calibration workflow, one actual operator study and one downstream mix-performance experiment. Build the measurement portfolio and record the resulting changes in decision support. The cockpit should make these changes visible. Continue the public twin and its national evidence spine with its own honest support, rather than making public completeness a prerequisite for every private site benefit.

### Expand strategic and agent capability

Add process-topology/capital portfolio search, persistent regime paths, circular-materials archetypes and online model-in-the-loop confirmation. Keep wholly fictional multi-firm research separately scoped. Admit deterministic intra-kernel parallelism only where benchmarks justify it; preserve existing cross-world concurrency and serial reference implementations. Requalify any stronger scientific claim under its own evidence, selection and authority contract.

### Track delivered capability rather than only administrative completion

For every milestone, report the domain job a human and a fresh agent can actually complete; supported decision coverage; material unresolved inputs; runtime and inference costs; and the specific physical/economic/empirical guarantee earned. Retain the plan's gate receipts and falsification disciplines. Make them evidence for a demonstrated capability rather than the only visible deliverable.

## IX. Verification record and boundaries of this review

The following review calculations were independently recomputed: the Whiten two-bin recurrence and its incorrect-direction result; 100-policy error-budget reset probability; 100-dimensional marginal-to-joint coverage; the rare-null mixture and exact binomial pass probability; the matched company-wide royalty diagnostic; prior-free measurement-regret examples; storm-volume arithmetic; and the registry inventory omission. These are mathematical and document checks, not executions of future aggregates code.

The GitHub observations are source-level. Accessible asupersync and mining files supported several of the plan's historical diagnoses. Accessible current FA source contains the useful population-manifest interface described in B14, and accessible current FrankenSim source demonstrates the decreasing-size solve convention and scoped retained-inventory primitives. Those observations warrant candidate reuse and qualification; they do not certify the repositories' runtime behavior or silently replace historical pins.

The review intentionally does not certify every public anchor, every legal instrument or the absent 959-row case corpus. It identifies where those facts are load-bearing and how they should be bundled and qualified. It also separates errors demonstrated by the supplied text from extensions requiring new empirical work. No claimed dollar return for a proposed feature has been invented.

The recommended end-state is larger than the current plan: an enterprise that can reason jointly about material and cash, make conditional commitments, learn from its own operations, design better products and processes, and evaluate capable reasoning agents under honest evidence. The corrections make that ambition more executable; the flagship programs define how to demonstrate it.
