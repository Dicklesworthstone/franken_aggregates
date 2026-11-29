# B2 — Deposit, plant and product state

| Field | Value |
|---|---|
| Pass | B2, wave 1, session `RS-20261128-how-should-frankenaggregates-b` |
| Pane | `cod_1` |
| Pivotal question | PU-1 — What state survives the journey from rock to saleable product, and how much fidelity does each decision need? |
| Inputs read | Marching order and question of record, MOR_CASE decision contract and relevant Parts A–I, R1 Claim/gym, R2 deposit/plant/reconciliation/slate, R3 material/circuit, R4 inventory, R5 solver/survey, R6a federal proxies, R6b DOT data, R7 methods, R8 calibration, DRP and DR1/DR2 domain sections, and primary evidence below |
| Commits checked | `franken_mining@f3134cb2`, `frankensim@1db0c11699`, `frankenscipy@f16c708bc`. Code evidence comes from the pins. |
| Beads filed | H-B2-A `bb-xbr`, H-B2-B `bb-qje`, H-B2-C `bb-44w`, H-B2-D `bb-lh8`, H-B2-E `bb-jhh` |
| Label legend | **FACT** verified primary evidence or reproducible fixture arithmetic; **DESIGN** proposed interface or rule; **HYPOTHESIS** empirical bet; **TARGET** measurable acceptance criterion; **OPEN** unresolved with a fail-closed default; **[U]** unverified literature/detail |
| Evidence check | Local pins and linked primary pages checked in this pass on 2026-11-28. Benchmarks and site qualification remain prospective. Fixture means, costs and capacities carry synthetic support. |

## 0 Verdict

- **DESIGN** The durable state is a material parcel on a typed support, linked to conserved flows and versioned Claim evidence. Start with bench/face or sand-and-gravel facies supports. Attach block grids when a phase decision justifies them.
- **DESIGN** A setting produces a joint vector of products, rejects and resource use conditional on feed, moisture, plant configuration and wear. Keep the slate intact when pricing an order, reserving pond headroom or blending lots.
- **DESIGN** Use observed slate envelopes and a campaign LP first. Admit a size-class steady model for calibrated topology and intervals. Use time-resolved bins, stockpiles and ponds when timing can cross a hard limit or reverse the economically preferred action.
- **FACT** Synthetic refuters reverse the preferred setting with feed, distinguish zero from 80 dry st shipped under identical daily totals, and exhibit non-identifiable flows. R2's LP gives plant-hour values of $0/h, $1,763.592233/h and $2,850/h across its three cases. [Exact fixture](../deliverables/scripts/B2_refuters.py)
- **DESIGN** Reconcile dry solids and water with explicit measurement covariance, power and rank receipts. Model qualification and non-additive tests as a separate evidence gate on physical lots.
- **OPEN** Public source tests and research cards support scoped priors, validators and archetypes. Site-specific joint yields, pond state, energy and wear coefficients require matched operating observations. Missing evidence produces a bound, quarantine or refusal.
- **HYPOTHESIS** The hybrid survives the exclusion tests as a candidate. The live question is whether a promotion rule can catch consequential reversals at a cost the gym can afford.

## 1 The paradox in your terms

A quarry chooses an extraction parcel, plant campaign or sale, and the unsold siblings of the sale still take space, water, haulage or disposal capacity. Even two piles with the same dry mass and percent passing can differ in approved use, segregation, chemistry and release status. Improving nominal throughput can yield no economic throughput.

A public twin typically observes a source rating or a coarse total. Neither observation identifies a shift's joint slate. Plant telemetry can improve that picture, yet it can still leave recycle, bypass, local moisture and liner condition confounded. A very precise plant-day computation can therefore be physically balanced and wrong at the decision margin.

**◊ Paradox-Hunt.** Optimize an entire saleable slate under hard resource and qualification limits, while most of the data observe isolated material attributes or aggregates over coarser supports.

**⊘ Level-Split.** Distinguish the deposit prior and extraction support, the material moved, the plant transformation, the lot eligible for a use, and the evidence needed to commit that lot. One can use a block model with an empirical plant, or a bench model with an explicitly dynamic circuit. Fidelity is a per-decision choice along both axes.

**𝓛 Recode.** Store amounts on common supports and carry conditionals and claims beside them. Compile yield matrices from assessed campaigns. A PSD (particle-size distribution) is an extensive mass histogram with a derived normalized curve. A SKU is a market label applied to qualified stock, and the same physical mass may qualify for several labels without being sold twice.

**Ordinary unit convention.** The U.S. examples use dry short tons (`dry st`) unless wet basis is explicit. One st equals exactly 907.18474 kg. A metric tonne (`t`) equals 1,000 kg. Water is kg in mass balance, m³ where a metered volume or capacity is reported. All dollars are USD. Plant-hour means elapsed hours of the named bottleneck resource under a stated schedule.

## 2 Hypotheses

| Hypothesis | Claim and mechanism | Sharp falsifier | Expected evidence | Cheapest discriminating test |
|---|---|---|---|---|
| H-B2-A, baseline, origin: proposed | A site-wide dry-yield vector per setting preserves the campaign choice. Optimize its joint slate with demand caps and plant hours. | Identical setting and commercial constraints, two feasible feed/moisture conditions, opposite setting rank. | Opposite ranks in sealed paired conditions, then observations on paired shifts. | Two feeds × two settings, one 100 dry st/h mass-closure fixture. |
| H-B2-B, origin: proposed | Block geology plus daily steady PBM suffices for all first-site campaigns. Project blocks and average feed through a circuit. | Identical daily feed, demand and opening state yield different shipment or overflow feasibility solely from arrival order. | A stockout or a capacity cut disappears under daily averaging. | Permute two arrival windows around a nondeferrable order. |
| H-B2-C, origin: proposed | Timestamped measurements identify required dynamic states, making unit-by-unit dynamics the default for every gym day. | An uninstrumented split admits identical observed streams with different counterfactual yields, or the default exceeds the sealed budget. | A rank-deficient recycle/bypass balance or excessive per-day cost. | Exact mass-balance null space and a transparent Fermi bound. |
| H-B2-D, origin: third_alternative | Manage commitments on empirical, intervention-scoped feasible sets. Buy a targeted measurement when the feasible action set fails to identify a decision. | Same logged cells and same known bounds, different optimal choices in an unseen regime. A method that commits based on the observed envelope alone picks an invalid action in one world. | Lack of overlap or out-of-sample coverage, and a specific measurement that can separate the worlds. | Two exact response surfaces matching both logged cells, then add one missing cross-cell test. |
| H-B2-E, origin: proposed | Conserved parcels plus conditioned slates handle routine periods. Promote or refuse when timing, feedback or limited support can change the decision. | A frozen escalation rule misses an independently measured feasible/qualification reversal or consumes more than the decision value and budget. | A stable common balance, few justified promotions, and remaining refusals with useful next evidence. | Time-order and quality-boundary fixtures, then blinded FA-1/FA-3 paired episodes. |

Pre-test confidence in A–E was respectively low, low, low, medium and medium. The hypotheses test sufficiency claims. Reusable pieces of a failed whole-system design remain eligible for the narrower role they actually pass.

## 3 Tests, refuter-first

### 3.1 ✂ A — Same equipment, changed feed, reversed rank

**FACT (fixture).** Both settings process 100 dry st/h. Values are $12/dry st premium and $8/dry st sand, with zero fixture value on 10 dry st/h of reject and a common hourly cost. Dry-feed slate A gives 60 premium and 30 sand dry st/h, B gives 50 and 40. Under wet-feed conditions, A gives 30 and 60, B gives 45 and 45. Contribution moves from A $960/h versus B $920/h to A $840/h versus B $900/h. Each stream vector sums to 100 dry st/h. A model with only one row per setting returns one ranking and fails in at least one world. [Fixture, exclusion](../deliverables/scripts/B2_refuters.py)

**FACT (independent mechanism check).** Karra's primary abstract describes a size-dependent oversize partition linked to feed rate, near-mesh content and screening conditions. Metso's OEM manual §4 has a moisture correction to screen capacity, and §6 attributes fractions of a 4–16 mm granite product to different stages with different estimated flakiness. The handbook establishes mechanisms and an illustrative calculation. Its moisture factors and example flakiness are insufficient to qualify a different plant or lot. E624, E626–E627, MOR_CASE Part F. [Karra 1979](https://www.onemine.org/documents/development-of-a-model-for-predicting-the-screening-performance-of-a-vibrating-screen) · [Metso handbook, pp. 4-14 and 6-14 onward](https://www.ausimm.com/globalassets/insights-and-resources/minerals-processing-toolbox/metso_handbook_fifth_ed.pdf)

**Result.** A fixed matrix is an auditable within-regime control baseline. It fails as a site-wide state or unrestricted campaign card.

### 3.2 ✂ B — Daily totals lose shipment and overflow feasibility

**FACT (fixture).** Start with 0 dry st and a 60 dry st pile capacity. An 80 dry st load is due in window 1 and can be served directly at inflow or from the pile. Production of 80 dry st in window 1 yields 80 shipped, 0 overflow, 0 ending dry st. Production of the same 80 dry st in window 2 yields 0 shipped, 20 overflow, 60 ending dry st under the fixture's explicit diversion path. Daily feed and demand totals agree. Without permitted diversion, the late run instead has to curtail. The detailed block grid has no bearing on the timing distinction. [Fixture, timing](../deliverables/scripts/B2_refuters.py)

**FACT (independent refuter).** Whiten's original plant experiments distinguish their steady-state sampling regime from extended transients enabled by surge bins. Asbjörnsson's primary thesis describes a dynamic model for production and event variation. These sources support timing as a possible state variable without supplying local parameters. E638, E642. [Whiten, data collection, PDF pp. 1–2](https://www.saimm.co.za/Conferences/Apcom72/317-Whiten.pdf) · [Asbjörnsson 2015](https://research.chalmers.se/publication/224408)

**Result.** Reject daily steady sufficiency. Keep steady flowsheets within proved windows and make the block grid optional.

### 3.3 ✂ C — Hidden internal state defeats timestamped plant totals

**FACT (fixture).** At a boundary, 100 dry st enter and 80 dry st of saleable product leaves. Suppose the remaining 20 dry st report only as one combined quantity. The pair of unobserved flows can be 20 and 0 or 5 and 15 dry st. The split observation has rank one in two unknowns. With an internal return, a steady circuit can also hide different internal rates: 100 dry st/h fresh feed can balance 80 product and 20 rejects with either 0 or 40 dry st/h circulating independently, so the screen sees 100 or 140 dry st/h. If a candidate action consumes some return, these cases predict different capacity and yield effects. Higher time resolution at the same uninformative boundary preserves the ambiguity.

**FACT (code).** Mining's plant reference has five abstract unit kinds and a chemical-element channel parser. Its contract lists process prediction and error-model calibration among outstanding capabilities (E235–E236, E256). FrankenSim provides a bounded triangular solve for fixed-card grinding/classification, including an explicit purge and no finite steady solution for a fed trapped class (E349). The ball-mill work-index resolver binds a specific measurand and mass basis (E340–E341). These are integration evidence, with a separate crusher-card equivalence test required. `franken_mining/crates/fmine-plant/src/flowsheet.rs:61–69,787–796`, `crates/fmine-plant/CONTRACT.md:158–166` at `f3134cb2`; `frankensim/crates/fs-material/src/comminution/circuit.rs:1–20,193–205` and `source.rs:28–35,143` at `1db0c11699`.

**Result.** Kill the identification and universal-default claims. Use time-resolved event state for observed or sealed transitions. Unidentified internal splits stay uncertain and section 6 budgets dynamics.

### 3.4 ✂ D — Observed envelopes need intervention coverage

**FACT (fixture).** Logged A-dry = $960/h and B-wet = $900/h. World one extends those logs with B-dry = $920/h and A-wet = $840/h. World two extends them with B-dry = $1,000/h and A-wet = $940/h. All four slates per world are physically balanced, and optimal choices reverse in both regimes. A survey of total output provides zero discrimination in this fixture. A matched cross-cell sample with decision-adequate measurement error can identify the choice in that regime. It cannot identify the other regime by itself. [Fixture, exclusion](../deliverables/scripts/B2_refuters.py)

**Result.** Downgrade D to the commitment rule when supported envelopes suffice and to the evidence-purchase path otherwise. Build bounds from joint realizations and mark unsupported interventions explicitly. A partial observation can lower the cost of a decision even if it leaves the full plant unidentifiable.

### 3.5 ✂ E — Conservation and a cheap objective can agree while the decision fails

**FACT (fixture).** Two 100 dry st slates close, one with 40 dry st premium, 45 dry st other and 15 dry st reject, the other with 28, 57 and 15 dry st. A commitment of 35 dry st premium is feasible in only one. A promotion rule driven solely by mass closure omits this failure, and daily averaging separately misses the timing fixture. The amended rule has to consume method-specific release bounds and intermediate-time stock bounds, even if the expected objective gap is large.

**Test limitation.** The fixture exercises the exclusion logic and confirms that mass-only promotion is insufficient. It does not execute a production escalation policy or estimate how often a real plant reverses. The acceptance suite in §6 runs the eventual policy against held-out outcomes.

### 3.6 ⌂ WLS and gross error — R2 arithmetic with an injected alternative

**FACT (fixture).** Replay R2 lines 594–606 with measurements 100,000 dry st produced, 92,000 dry st shipped and 6,000 dry st change in pile. Assumed independent standard deviations are 1,500, 92 and 3,000 dry st. Closure is 2,000 dry st and residual variance is 11,258,464 st². Reconciled values are 99,600.3007, 92,001.5036 and 7,598.7971 dry st. The global statistic is 0.355288 with 1 degree of freedom and p = 0.551135. An injected 12,000 dry st closure residual yields 12.790377 and p = 0.000348.

**Interpretation.** The first closure is compatible with the assumed errors. It supplies weak evidence for a small bias. With this one residual, a two-sided `α = 0.01` test has 2.46% power at 2,000 dry st bias and about 80% power at 11,467 dry st. Twelve repeated rows proportional to `[1, −1]` still give rank one for two scale/density bias terms. One independent reference row `[1, 0]` lifts rank to two in the fixture. Real reference observations must span the decision support. [Reconciliation and power fixture](../deliverables/scripts/B2_refuters.py)

**FACT (code and plan).** The pinned plan reconciles extensive quantities, uses gross-error refusals and prohibits a plug (E224–E225; MP lines 3975–4004 and 4081–4087). `fmine-numerics/src/reconciliation.rs:28–29,294–306` enforces a 128-observation and 64-constraint limit (E238). `fmine-recon/src/stockpile.rs:17–47` uses a fixed dry-tonne and contained-metal state, troy-ounce conversion, a 48-period cap and a two-state survey operator (E239–E242). The gross-error call has global, normalized-adjustment and power interfaces; zero residual degrees of freedom refuses (lines 270–297 and 418–438). All at `franken_mining@f3134cb2`.

### 3.7 ⌂ FA-1 R2 LP — Recompute the primal and the local price of a bottleneck

**FACT (fixture).** Take R2 §2.17 inputs. Setting coarse processes 500 dry st feed/h and outputs fractions 0.40 premium, 0.20 intermediate, 0.15 sand, 0.20 base and 0.05 reject. VSI-on processes 420 dry st feed/h and outputs 0.28, 0.22, 0.30, 0.15 and 0.05. Prices net of the fixture's product-side costs are `(12, 8, 10, 4)` USD/dry st. Feed is $3/dry st; unsold-product overflow charges are `(0.5, 0.5, 2, 1)` USD/dry st. Hold the 5% dry reject on an explicit sink with zero additional fixture charge, consistent with R2's simplified arithmetic. Each case has 2,000 available plant h, with extraction and pond rows nonbinding.

| Case | Demand caps, 1,000 dry st, premium/intermediate/sand/base | Settings coarse / VSI, h | Objective, USD | Plant hour πH, USD/h | Premium cap κp, USD/dry st | Sand cap κs, USD/dry st |
|---|---|---:|---:|---:|---:|---:|
| A | 300 / 250 / 150 / 300 | 1,230.7692 / 457.8755 | 4,607,692.31 | 0.000000 | 10.923077 | 8.871795 |
| B | 300 / 250 / 300 / 300 | 786.4078 / 1,213.5922 | 5,156,796.12 | 1,763.592233 | 5.432039 | 0.000000 |
| C | unconstrained over relevant region | 2,000.0000 / 0 | 5,700,000.00 | 2,850.000000 | 0.000000 | 0.000000 |

The script enumerated exact rational vertices including excess-product breakpoints and certified each optimum with an exact feasible dual of the same objective value. Differences at ±1 h and ±1 dry st matched the displayed sensitivities. Example for B: `κp = (2,850 − 2,402.40) USD/h ÷ (200 − 117.6) dry st/h = $5.432039/dry st`; `πH = $2,850/h − 200 dry st/h × κp = $1,763.592233/h`. Case A leaves 311.3553 h unused. Its zero value is for more available hours with the same rates and capacities; equipment changes can also alter rates or yields.

**R2 qualification.** The numeric table at R2 lines 856–880 reproduces at its printed precision. The B case's $5.432039/dry st is the derivative on the premium **market-cap row**. The premium product-balance dual is `μp = c_p − κp = $6.567961/dry st` in this fixture, which prices a marginal supply increment at that balance row while the basis remains valid. The $12/dry st sale contribution is a third quantity. The VSI's $2,402.40/h rounds to the reported $2,402/h. [R2 worked example](../../research/R2_mining_subsystems_to_aggregates_analogues.md) · [Exact proof and perturbations](../deliverables/scripts/B2_refuters.py)

### 3.8 ⌂ FA-3 wash day — Fines and water compete with hours

**DESIGN fixture.** At 100 dry st feed/h, a selective recipe yields 48 sand, 37 stone and 15 dry st/h fines with 45 m³/h make-up water. A recovery-biased recipe yields 58, 32 and 10 dry st/h with 70 m³/h. This is an invented whole-circuit trade-off, including the effects of recovery and dewatering. The site has 8 h and 400 m³ available. Contribution is $12/dry st sand and $8/dry st stone net of product handling, with $3/dry st feed cost. Pond headroom is stated in equivalent dry fines under the fixture's fixed conversion; a real pond also needs a water balance, volume and density evidence.

| Headroom | Selective / recovery, h | Feed, dry st | Sand / stone / fines, dry st | Make-up water, m³ | Contribution, USD |
|---|---:|---:|---:|---:|---:|
| 115 dry st | 6.400 / 1.600 | 800.00 | 400.00 / 288.00 / 112.00 | 400 | 4,704.00 |
| 85 dry st | 3.250 / 3.625 | 687.50 | 366.25 / 236.25 / 85.00 | 400 | 4,222.50 |

**FACT (fixture).** After the headroom reduction, 1.125 h are idle with both water and pond binding. The exact vertex test closes feed to saleable outputs plus fines. A larger feasible-hours limit alone leaves this optimum unchanged. This tests a wash archetype and supports a dedicated pond state. [FA-3 calculation](../deliverables/scripts/B2_refuters.py)

## 4 Self-attack

- **Hidden-regime failure.** E can fit perfectly on dry campaigns and confidently choose the wrong setting on a wet, worn, fines-rich face because the cheap trigger sees no uncertainty in those columns. Require out-of-domain detection on the combination of feed, moisture, configuration and wear; keep alternatives with correlated tails and an explicit unknown flip margin. Higher fidelity can propagate those alternatives but cannot identify the missing response.
- **Invisible regime shift.** Lagged telemetry can hide the exact moment the plant needs dynamic treatment. Apply freshness and support checks before trigger evaluation. When admissible observations allow both a safe and an unsafe material path, limit the action to their intersection or refuse and name the next distinguishing sample.
- **Cost and scoring failure.** A policy could force expensive promotions, predict which fidelity generated an episode, re-label rejects into inventory, or exploit a coarse terminal mark. Lock evaluator policy and truth family before sealing, record paired costs and promotion reasons, and score all terminal stock, water, wear and disposal consistently. End an unresolvable budget branch with a typed indeterminate outcome.
- **Portability failure.** A strong local pilot can rely on dense instrumentation and still fail at a sparse plant. Hold out entire benches, weather blocks or liner cycles, and keep field permission and data availability independent of synthetic success.
- **Abandon E as default** if one held-out, decision-material reversal goes undetected in its preregistered acceptance suite, or if measured CPU and regret exceed their budgets while a simpler feasible-envelope policy passes. Return to D and a declared regime matrix baseline for that lane. Re-admit E only against a new untouched suite after a documented mechanism change.

## 5 Verdicts and bead updates

| Hypothesis | Verdict / confidence | Bead | Role in plan |
|---|---|---|---|
| H-B2-A | KILL / low | `bb-xbr` | Fixed-regime benchmark. Condition joint yield cards before admission. |
| H-B2-B | KILL / low | `bb-qje` | Optional block overlay and steady oracle on time windows proved immaterial to constraints. |
| H-B2-C | KILL / low | `bb-44w` | Dynamic oracle for targeted episodes, instrumented shadow replay, and sealed stress families. |
| H-B2-D | DOWNGRADE / medium | `bb-lh8` | Robust empirical commitment and evidence acquisition under thin data. |
| H-B2-E | SURVIVE (amended) / medium | `bb-jhh` | Common parcel ledger, bounded promotion and typed refusal. Pilot and fleet performance remain unverified. |

The five Beads descriptions record the verdicts above. Field `state` refers to the hypothesis disposition.
The bead issue status remains available for the session's own workflow.

## 6 Recommended design

### 6.1 State contract and boundaries

**DESIGN.** Use five logical modules. B1 owns the public crate prefix and final split.
Start with these boundaries in the smallest number of crates that can enforce the dependency direction.

| Module | Owns | Interface |
|---|---|---|
| `contract` / `material` | Typed units, support and basis, Claim, parcel IDs, sieve and quality registries | `project_support`, `split_parcel`, `blend_preview`, `evaluate_use` |
| `deposit` | Horizon, bench and face/facies supports, optional blocks, extraction and ROM histories | `project_feed`, `preview_extraction`, `apply_extraction_event` |
| `plant` | Port graph, regime/card definitions, process state, candidate/realized co-product slate | `evaluate_slate`, `run_window`, `compare_tiers` |
| `inventory` / `recon` | Immutable movement events, piles and bins, observations, covariance, revisions and receipts | `replay_movements`, `reconcile_window`, `inspect_conflict` |
| `campaign` | Hard-constrained plan, prices from caller, demand sinks, economic terminal marks and duals | `plan_campaign`, `explain_constraint`, `rank_measurements` |

`contract` owns shared semantics. `deposit`, `plant` and `inventory` may use material and contract;
`campaign` consumes their snapshots and available actions. Plant evaluation is deterministic for the
same typed inputs, versions and realization, subject to the declared floating-point error class.
Seal ownership, policy evaluation, booking and market pricing remain in their respective passes.

```text
SourceSupport = BenchFace | PitFacies | BlockSet | InferredSourceDomain
MaterialParcel = (immutable ID, support, occupied interval, parents, account state,
                  dry solids by size and origin, water mass, bounded attributes, release state)
ProcessRegime = (feed-domain capsule, flow/power envelope, topology and setting versions,
                 moisture class, liner/media state, validity interval, demonstrated support)
Slate = (regime, feed ref, joint output flows, power/fuel/water use, wear,
         actual constraints and validity, balance witness, claim refs)
SiteState = (unextracted support inventories, ROM queues, machine modes,
             surge bins/in-transit, pile layers, pond water and settled solids,
             dispatch reservations, current evidence cut)
```

- **DESIGN** Partition mapped deposit shapes into benches/faces or pit facies with effective dates,
  coordinate reference, map provenance, lithology, weathering/clay, fractures or sieve observations,
  density basis and sampled method/quality. Track permit, access and extraction depletion independently.
  Start with polygons and vertical intervals, with a mapping to blocks that preserves extensive quantities.
  A sparse chemical sample stays on its sample support. A whole bench projection carries sampling and
  change-of-support error. Site/overburden, lost access, extraction loss and unsaleable routing remain explicit.
- **DESIGN** Model ROM as drawn or measured relative to the depositional support and operation history.
  Each event consumes the parent reserve/ROM account once, records extraction dilution, and creates a lot
  with lineage to the source support. A stock transfer preserves that lineage and pairs outflow and receipt.
  The event references its input state and content hash, supports idempotent replay, and supersedes via new
  events. Export explicitly separated geological, permitted, accessible, feed, qualified and marketable
  balances to B8. DR1 lines 81–93 (E279) motivate the distinction. Legal mineability is input evidence.
- **DESIGN** Declare 24 size bins as the P0 sizing assumption, with a 75 µm cut, a pan (<75 µm),
  a top overflow and every required contract sieve represented. Site grids may differ with explicit
  remap uncertainty and retire on a version boundary. Mass by size and origin tracks dry mass with
  sparse channels and joint uncertainty. Origins distinguish unchanged feed and last size-changing stage,
  with parent lineage retained. Carry measured shape indices by relevant size fraction, and fines classes
  such as rock dust versus clay only where the methods discriminate. Prevent double counting when two
  analytical tags describe the same particles.
- **DESIGN** Preserve three layers of masses: parcel truth in sealed simulation, observations from instruments
  or laboratories, and estimated balances derived from those observations. A decision snapshot has a clock,
  an evidence cut, and one consistent realization or a joint ensemble with shared realization IDs. A field
  snapshot reports uncertainty on actuals separately from a modeled counterfactual.

### 6.2 From ROM to a coupled slate

- **DESIGN — Fragmentation.** Take a post-fragmentation ROM histogram or fit a bounded Swebrec curve to
  independently observed size fractions. Represent the Kuz–Ram rock factor as unobserved and deposit-dependent.
  Preserve coarse-image censoring, independently sampled fines, oversize rehandling and the representativeness of
  the sample window. In sealed cases, draw ROM distributions and cost observations by facies and fragmentation
  regime. Include challenge pairs with the same median and different fines. Value fragmentation through primary throughput,
  oversize rehandling and joint product/pond consequences. The interface starts from the resulting ROM parcel
  and a cost/observation record. It requires a fines sample before relying on an image-derived tail.
- **FACT.** Ouchterlony's primary abstract identifies the limited fines prediction of Kuz–Ram and describes
  Swebrec's intended improvement. Tosun et al.'s primary paper compares local limestone observations and
  shows the role of site calibration and limits of image-derived fragmentation. These sources establish a
  model family and a warning on portability. The digest's exact error and coefficient values are excluded
  from the design inputs. E612–E617. [Ouchterlony 2005](https://journals.sagepub.com/doi/abs/10.1179/037178405X44539) · [Tosun et al. 2014](https://journals.pan.pl/Content/93552?format_id=1)
- **DESIGN — Crushing.** FA-1 uses primary jaw, secondary and tertiary cone/VSI card slots, explicit feeders,
  scalping, screens, surge bins and oversize returns. A measured setting vector includes closed-side setting
  (CSS, mm), wear/configuration version and the feed support, with reduction ratio `F80/P80` from the
  named equipment's inlet/outlet size curves. Validate demonstrated rate, power and class distribution on
  matched windows. Metered feed and energy plus paired before/after samples separate a throughput change
  from a redistribution. Give the jaw its own measured card first. A cone card is a candidate transfer.
- **DESIGN — Whiten PBM.** Under fixed conditions use dry input vector `f`, nonnegative column-stochastic
  daughter-mass matrix `B`, and diagonal probabilities `C` for breakage selection. Local chamber
  `x = f + BCx`, exit `p = (I−C)x`. Check column closure and nonnegative exit. For a **plant** recycle loop
  compose equipment transfer, screen routing and return, then solve its own balance.
  Report circulating load and check admissibility at that load. Refuse a fed closed component with no
  admissible exit, unbounded recycle, out-of-domain flow, a failed solve or unspecified purge.
  A fixed-coefficient linear solution is conditional on those coefficients. Rate- and moisture-dependent cards
  need an outer convergence/certification check or bounded time evolution. Whiten's experiments and the
  industrial calibration paper support a steady plant model family and concrete calibration tests (E638).
  [Whiten 1972](https://www.saimm.co.za/Conferences/Apcom72/317-Whiten.pdf) · [Industrial cone calibration](https://www.mdpi.com/2075-163X/11/11/1256)
- **DESIGN — Shape.** Propagate mass by size and last origin and apply calibrated conditional shape outcomes
  for newly broken material. Forward unchanged shape through bypass. For target fractions, sample method-specific
  shape separately when a different crusher or routing makes equal PSDs produce different shape. E624's OEM
  illustration supports a stage-conditional shape model.
- **DESIGN — Screening.** Use a Karra-type partition by size and separate capacity curve in T1. Each deck
  makes complementary output fractions. Aperture, near-size fraction, feed rate and loading, measured moisture
  and media wear govern cut and efficiency. Use a VSMA-style/OEM capacity check as a sizing prior. Capacity
  derating and partition performance are different quantities. Sticky feed/blinding gets a regime shift with its
  own evidence. **[U]** A specific VSMA table/version and interchangeability with Karra remain unverified.
  [Karra 1979](https://www.onemine.org/documents/development-of-a-model-for-predicting-the-screening-performance-of-a-vibrating-screen) · [Metso screening guide](https://www.metso.com/globalassets/insights/ebooks/screening-media-handbook.pdf)
- **DESIGN — Washing.** Connect wet screen, hydrocyclone/classifier, sand dewatering and pond/thickener/filter
  routes as applicable. Plitt provides empirical cut size, water/slurry split, throughput and sharpness (E646,
  primary abstract checked). Apply a complementary partition to classified dry solids. Carry water independently:
  make-up, recycle, retained product moisture, evaporation, seepage or permitted discharge as observations or
  bounded flows. Carry settled fines, cake removal, reclaim volume, working capacity and hold limits. Expose
  solids loading and tank/pond state to the campaign LP. Unknown headroom limits usable wash actions. FA-3's
  feed takes its PSD from variable pit facies. [Plitt 1976](https://onemine.org/documents/a-mathematical-model-of-the-hydrocyclone-classifier)
- **DESIGN — Energy and wear.** Integrate metered motor/auxiliary kW across runtime to kWh and record both
  energy per dry st of fresh feed and per dry st saleable output. Include idle draw and pump load by window.
  Record fuel in L or explicitly US gal, with haul and loader duty on their own support. Count liners and
  screen media by part and consumed service interval, with service events, labour, stock and downtime.
  Carry wear exposure by dry mass, abrasive domain and setting. Fit a bounded wear increment or time-to-event
  card using hours, throughput, setting, inspections and replacement histories. Update CSS/capacity and
  unplanned outage risk as wear advances. Meter and maintenance receipts support cost fields. Life and fuel
  rates without local evidence remain ranges. FrankenSim's Archard law needs the caller's coefficient
  (E265, E362, `fs-tribo/src/lib.rs:1978–1991` at `1db0c11699`). A ball-mill calibration has an explicitly
  different measurand (E340). Integration of an upstream crushing kernel and card data is contingent on the
  B1 admission test, with no inherited field-validity claim.

### 6.3 Product claims and blend rules

**DESIGN.** A `ProductSpec` identifies authority/jurisdiction, intended application, method editions,
limits, reporting basis, lot/sampling rules and effective dates. A source authorization record and
a lot assay record are independent gates. A physically acceptable lot may lack evidence for a particular
customer use. An approved source may produce a held lot. Claims propagate through the following rules.

| Property | Valid aggregation | Qualification default |
|---|---|---|
| Dry solids, water and matching-bin dry sieve mass | Extensive addition after compatible support conversion. Derive cumulative passing as matching cumulative dry mass divided by total dry mass. | Undeclared sieve alignment or unresolved split blocks exact passing at the cut. |
| Washed fines <75 µm (No. 200), clay indicators | Add measured or estimated dry fines mass classified under a common method. A cumulative curve stays monotone. C136/C136M and C117 play different roles. | Unknown clay cleanliness or evidence on another fraction leaves that spec unresolved. ASTM scope supports washing for this cut (see below). |
| Moisture | Add water and dry solids. Derive wet-basis `water/(water+dry)`, or dry-basis `water/dry`. | Carry the basis and sample time. Free surface water, absorbed water and slurry water have distinct meanings. |
| Flakiness, flat/elongated | Add eligible flagged mass or count with its matching eligible denominator under the same method, shape threshold and size grouping, for a physically representative blend. | A new shape transform or method requires a witnessed transfer or lot test. A bulk whole-pile mean can hide a failing tested fraction. |
| Specific gravity and absorption | For a compatible particle gravity basis sum implied displacements, then divide dry mass by compatible displacement; equivalently harmonic weighting when numerator basis matches. For eligible aggregates with the same absorption protocol, sum paired SSD-minus-oven-dry water and oven-dry solids as a modeled blend. | Bulk stockpile density needs packing/compaction evidence; particle density and SSD gravity cannot supply it. Hold definitive acceptance to required sampling scope and method. |
| LA abrasion, soundness, Micro-Deval | Method-specific specimen response with test grading, media, cycles and preparation. Keep per-origin flags and allow a calibrated blend response only inside its validation envelope. | No general weighted average for acceptance. Test representative proposed blend or leave unresolved under the use's evidence policy. |
| ASR and categorical approval | ASR is a tested expansion/time response of a specified mix or protocol, or an authorized mitigation determination. Approval is effective-dated and categorical. | Require applicable mix/source evidence, including when blending reactive and inert materials. A mass-weighted expansion or zero fill supplies no approval. |

**FACT (fixture arithmetic).** Blending 60 dry st at 20% washed fines and 40 dry st at 5% under
the same method produces 14 dry st of fines in 100 dry st of blend. For shape, if the eligible
size fractions weigh 40 and 20 dry st, at 25% and 5% flagged mass, their valid blended fraction
is 11/60 = 18.33% flagged mass. The two properties use different denominators.

**FACT.** ASTM's C136/C136M scope points to C117 for washed fines. FHWA identifies separate
method families for particle shape, absorption and ASR and documents testing on constituent combinations.
TxDOT's catalog gives rated values by source and producer/material code with project-scope caveats.
A WSDOT report (PS-B-344) displays distinct approvals, test dates and expirations by use, including
the expired riprap entry, and a separate ASR table. E384–E388, E700–E701, E870, E889.
[ASTM C136/C136M](https://store.astm.org/standards/c136_c136m) · [FHWA aggregate tests](https://www.fhwa.dot.gov/engineering/geotech/pubs/05037/05a.cfm) · [FHWA ASR](https://www.fhwa.dot.gov/publications/research/infrastructure/pavements/concrete/06133/003.cfm) · [TxDOT concrete rated catalog](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf) · [WSDOT ASA report](https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344)

**DESIGN.** Map every decision quantity onto the common Claim. Use a real support instance, units,
additivity tag, evidence class, representation, provenance and validity. The plan's spatial ×
temporal support, temporal stamps, cold/known-unknown states and shared sample index matter here.
The pinned mining code has `SpatialSupport`, `AdditivityClass` and evidence fields, a string metric
key and no QuadTemporalStamp field on the actual struct (E116, E202, E204–E205 family).
Use the MP §8 interface semantics as the blueprint, and implement narrower aggregate support
variants and typed quantities under the B1/B7 cross-cutting contract.
`franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:673–726,1507,1714,1768`
and `crates/fmine-claim/src/lib.rs:45–69,236–272`, at `f3134cb2`.

| Claim example | Support / additivity | Evidence policy |
|---|---|---|
| Sieve mass | One sampled lot, sieve interval and collection window / extensive on disjoint parcels | Observed result and sampling receipt. Whole-pile inference is derived with support error. |
| Loose pile dry mass | Pile footprint + baseline revision + survey instant / extensive across disjoint piles | Derived from measured volume and uncertain independently sampled dry bulk density. |
| Demonstrated slate or model yield | Site/circuit revision × feed domain × setting × window / ratio of dry stream to fresh dry feed | Observed or derived on logged runs. Inferred counterfactual is model-conditional on held-out adequacy; catalog values alone supply priors. |
| Approval for use | Source × product/use × authority × effective interval or lot / categorical | Cite the primary record and scoped act. Stale, incompatible or missing approval leads to a held route. |
| Predicted blend ASR | Specified mix, protocol, duration and represented lots / non-additive | Empirical prediction carries validity and calibration status. A source datasheet or inferred lithology cannot supply an attestation. |

**DESIGN invariant.** A derived claim inherits its most limiting support and evidence and stores
each parent and transformation revision. Retain physical validity, collection, availability and
record times so point-in-time replays cannot see a future assay. Keep sealed truth unattainable from
operator-facing calls. Set field and simulated evidence classes at ingestion and maintain distinct
claim lanes. Store global uncertainty shared across lots for errors such as common device calibration.
Report price and physical support alongside any economic shadow value.

### 6.4 Reconciliation and stockpile operations

1. **DESIGN — Audit raw data before numerical reconciliation.** Verify ticket identity and direction,
   gross/tare/net, adjustment/void lineage, clock alignment, units and product codes. A wrong SKU, duplicate
   or internal transfer filed as an external sale is a categorical conflict, resolved from source evidence.
   Belt totalizer resets, downtime and calibration changes are versioned observations. Device type and
   applicable certification inform priors, with realized precision calibrated from evidence.
   NIST's Handbook 44 has separate scales and belt-conveyor scale sections.
   [NIST Handbook 44](https://www.nist.gov/pml/owm/nist-handbook-44-current-edition)
2. **DESIGN — Model volumes on their actual support.** Store survey footprint, base surface, CRS, date,
   tie points, uncertainty, code/system and evidence hash. Difference surveyed surface and same datum base;
   keep survey acquisition error, masked faces, separation and compaction. Estimate dry mass as `V × ρ_bulk,dry`.
   If only wet bulk density is measured, convert with a same-support moisture observation and joint error.
   Opening and closing surveys can share base bias. Example with independent relative SD of 1.5% for volume
   and 5% for dry bulk density gives approximately 5.22% relative mass SD. Density is the useful new
   measurement in that fixture. A truck or belt measure converted using the same moisture sample shares
   the corresponding error. For coarse public geometry, 3DEP is a useful data source.
   [USGS 3DEP](https://www.usgs.gov/3d-elevation-program/about-3dep-products-services)
3. **DESIGN — Conserve extensive accounts.** Per node and time window, net inflow equals change in stock
   for dry solids and water, with explicit losses, runoff or sinks. Size-bin and shape amounts may transform
   in a crusher. Those quantities close on the registered conversion, with no loss of tracked total dry
   mass or fabricated precision. Production reconciles to feed, transfers, shipments, uses, dry rejects and
   levels. Intra-period stock and external discharge are time-stamped. Run transport/lag alignment before
   imposing a shared boundary. Quarantine irreconcilable net changes as unknown with incident ID.
4. **DESIGN — Estimate and test.** For fully observed linear `Az=b` with covariance `Σ`, evaluate raw
   residual `r=Az−b` and `S=AΣAᵀ`. Use factorization and rank-revealing solves on the supported row space.
   Inconsistent exact constraints or a residual outside that space yield a conflict before fitting.
   Global statistic is `rᵀS⁺r`, with rank-based degrees of freedom and validated covariance. If admitted,
   `z_hat=z−ΣAᵀS⁺r` and covariance `Σ−ΣAᵀS⁺AΣ`. Record standardized adjustments,
   leverage/redundancy and an MDB by bias mode, and use a preregistered multiplicity procedure
   (Holm for the diagnostic family). For this pilot use global per-window `α = 0.01`. Over a fleet or
   quarter, report repeated-look and joint detection power. For partial observations rank the augmented
   model, project only identifiable quantities and retain feasible bounds for those left unresolved.
   If unconstrained closure produces negative stocks or flows, flag an active-bound investigation.
   A later constrained fit needs its own calibrated residual test for the fit and active bounds.
5. **DESIGN — Localize only identifiable errors.** Gross failure or informative disagreement yields a
   `ReconciliationConflict` with ranked suspects and original evidence. Band estimates may be kept
   provisional when redundancy is absent. Detect covariance estimated from the same residuals or duplicated
   streams, and qualify a variance model on held-out references. Distinguish common scale drift from survey
   density error with reference weighing and paired volume/density observations. Treat a low χ² with
   poor power as inconclusive evidence about bias.
6. **DESIGN — Scale and reclaim.** Start with identifiable named WLS windows inside the
   128/64 mining kernel admission. At 30 products × 3 observations = 90 observations per period,
   two periods imply 180. Adding opening/closing measurements or water channels can exceed the cap
   in one period. Count full dimensions before solve. Independent local groups require a valid graph
   separation or covariance-aware shared-boundary messages that preserve cross-pile transfers and
   common bias. Later admit sparse rank-revealing solves and a reversible state-space
   extension with moisture/density and stock layers. Reclaim by surveyed zone/layer or a declared
   FIFO, weighted or bounded segregation rule. Evidence should support actual reclaims where
   segregation would flip a grade. Mining's contained-metal smoother supplies known answers and
   structural ideas (E238–E243), with an upstream generic numerical lift or local adapter pending.

**DESIGN.** The receipt contains evidence hashes, basis conversions, covariance revision, observation and
constraint counts, rank and test power, adjustments and candidate incidents. Retain original and fitted
quantities, closure residual, solver version and active limitations. Field receipts feed the B8 bridge
after physical admission. Accounting policy operates on quantities from the physical ledger and has no
input path to change quality or cost-driven capacity.

### 6.5 Campaign constraints and the value of a constrained hour

**DESIGN.** For each admissible window `k` and setting `s`, use variable `t_sk` in h. Column coefficients
include rate `r_sk` in dry st/h, product yield `y_sjk` in dry st/dry st feed, utilities per h, and candidate
use-eligibility. Sales `x_jk`, approved disposal `d_jk`, transfer and ending stock all use dry st with a
shared physical capacity pool per lot. Water and volumetric occupancy use declared conversions.
Maximize sale margin less incremental feed, energy, fuel, wear, treatment, transfers, holding and
disposal, plus a defensible terminal mark. Count cash costs once. Allocation of overhead is for the ledger,
with pack ownership in B8.

```text
  Sum_s(t_sk) <= H_k                      [πH in USD / h, named shared resource]
  Sum_s(r_sk * t_sk) <= M_k               [πM in USD / dry st feed]
  I_j,k = I_j,k−1 + Sum_s(r_sk*y_sjk*t_sk) + inbound − sales − use − transfers − disposal
  0 <= I_j,k <= certified capacity; eligible allocations share the same physical lot
  sales_j,k <= K_j,k                     [κ_j in USD / dry st of demand cap]
  make-up, load-out, equipment, fines and pond constraints consume their named budgets
```

Use `πH = ∂V*/∂H` for the value of one more available constrained hour within the local LP basis.
It equals the highest reduced contribution of a marginal feasible setting after accounting for other
binding resources. For an active setting the equality is
`πH = r_s(Σ_j μ_j y_sj − c_feed − πM) − c_s,hr − Σ_l π_l a_ls`, where
`μ_j` is the product-balance dual, `a_ls` is other resource use per hour, and signs follow
the displayed balance convention. Include reject as a product-balance account or in named setting costs.
A product margin alone cannot allocate a joint hour. Report active rows, dual residual, valid
perturbation range and a directional range when the LP is degenerate. The solver may show a hard
constraint's sensitivity in a certificate, with that constraint enforced in every feasible recommendation.
Quality, legal release and permit limits enter as hard admissibility predicates.
For integer campaign starts, switching downtime, minimum runtimes or discrete choices, report a
feasible integer outcome and finite counterfactual value with a relaxation bound. R2 known answers
in §3.7 become solver gates. Begin with a solver interface and a capped dense LP candidate.
FrankenSciPy's pinned `linprog` accepts dense inequality and equality arrays (E568,
`frankenscipy/crates/fsci-opt/src/linprog.rs:208–216` at `f16c708bc`). Admit a solver on certificate,
accuracy and observed workload. A large fleet-wide sparse solve needs a separate admission test.


**DESIGN cost fixture.** An 8 h FA-1 day with 4,000 dry st feed and 3,800 dry st saleable output
may meter 9,600 kWh, 600 L diesel and 0.04 liner-set equivalents. This gives 2.40 kWh/dry st feed,
2.53 kWh/dry st saleable, 0.150 L/dry st feed and 0.00001 set equivalents/dry st feed.
At assumed $0.10/kWh, $1.00/L and $20,000/set, these components total $2,360/day, or $0.59/dry st feed.
Track incremental downtime and other costs separately. The example uses synthetic rates and prices.
Dry bins and rejects still consume capacity and can constrain year-end value.

### 6.6 Fidelity promotion and gym operating budget

| Tier | Unit of work | Admission | Outputs |
|---|---|---|---|
| T0, empirical | One versioned plant-day or ordered campaign windows with feasible recipe/slate rows. Approximate deposit by face/facies domains or archetype priors. | In-domain feed, available state and supported settings, robust feasibility and adequately separated decisions. | Joint yield/use intervals, campaign LP, priced constraint receipts; explicit secondary sinks and held product. |
| T1, steady | One validated quasi-steady circuit window per regime. Component PSDs, fixed or certified state-dependent splits and recycle. | Circulating load converges in scope, closures verified, and bounds on within-window stock/deadline impacts and quality stay away from active limits. | In-domain counterfactual slate and demonstrated operating envelope. |
| T2, dynamic | Ordered events and optional fixed substeps for surge/condition changes, rinse/recirculation, wash system, downtime, blend and qualified dispatch. | Temporal resolution actually required and observable in sealed state or bounded by available records. | Time-to-stockout and curtailment, release timing, path-specific resource and quality outcomes. |

- **DESIGN** At every decision, evaluate cheaper candidates and check lower/upper feasible bounds at
  intermediate event times. Bounds couple uncertainty in supply, yield, release, pond headroom, costs and
  prices. Promote T0→T1 for supported process-response changes that could reverse a decision. Promote
  to T2 for arrival, outage, surge, wear or residence-time effects that could flip a decision.
  A boundary comparison must include rating, sampling support and the runtime uncertainty.
- **DESIGN** Prove all hard constraints in the relevant uncertainty envelope before committing. If admissible
  models disagree on an action, use a robust feasible action within budget or acquire the next distinguishing
  observation. Otherwise return `DECISION_INDETERMINATE`. Unknown quality disposition may still permit a
  safe lower use if independently supported. A sealed evaluator can resolve the true outcome at higher
  fidelity without exposing truth to the agent.
- **DESIGN** Promotion keys include regime support, topology, evidence cut, time grid and realized
  configuration. A deterministic per-plant-day compute budget, metered separately from agent tool budget,
  prevents repeated promotion requests from changing the scorer. Cache pure card evaluations by full key;
  preserve paired seeds and locks on alternative sealed truth families. Model resource use and terminal
  stock identically across agents. A solver exhaustion or inconsistent observation produces a censored
  receipt with cause, counted in the performance denominator.
- **TARGET** Record work counts, wall and CPU time including reconciliation, campaign solve and receipts.
  Measure throughput by tier and promotion frequency on identical frozen workloads for FA-1 and FA-3,
  including medium and large coarse worlds. Record tail latency and solver failures in addition to mean
  CPU-seconds. Compare two T2 step sizes (30 s and 15 s for the test below), and demonstrate convergence
  of all material release and service conclusions under aligned events before allocating finer resolution.

**⊞ Fermi estimate.** These are CPU cost envelopes per simulated plant-day, separate from physical
production costs. Assume approximately 50 million effective scalar updates/s of one effective worker,
20–30 SKU or sinks, 24 size classes, 12 active links, 4 ordered windows when needed and one world draw
per rollout. That rate is an assumption for a compiled in-memory implementation. Data-dependent solvers,
multiple channels, serialization and heterogeneous workers can dominate. Estimate whole-plant states
with bounded relative work on core arithmetic.

| Tier | Approximate work and overhead | Planning CPU allowance |
|---|---|---:|
| T0 | 4 windows × 6 settings × 24 streams × about 20 updates = 11,520 updates, about 0.23 ms. Reserve 0.8–2.8 ms for a small cached LP, evidence lookup and receipts. | 1–3 ms/day |
| T1 | 4 windows × 6 passes × (12 links × 24² bin updates + about 1,500 updates) ≈ 0.20 million updates, about 4 ms. Allow 1–26 ms for solver setup, cards, rebalances, reconciliation and certification. | 5–30 ms/day |
| T2 | 8 h × 3,600 s/h ÷ 30 s = 960 steps. About 8,400 effective updates/step gives ≈ 8.1 million updates or 0.16 s before overhead. Allow 0.04–0.84 s for events, coupling, ledger, selective linear solves and accounting. | 0.20–1.00 CPU s/day |

For 4,096 sealed worlds × 60 plant-days/world = 245,760 plant-days per policy, reserve 25% of a
30 min envelope for other work at an assumed 32 effective workers. The B2 ceiling is
`32 × 1,800 × 0.75 / 245,760 = 0.17578 CPU s/plant-day` for one policy, or 0.08789 CPU s/plant-day
per policy for a paired evaluation in the same budget. A mix of 80% T0 at 3 ms, 15% T1 at 30 ms and
5% T2 at 1.00 s averages 0.0569 CPU s/day, or about 7.3 min/one policy and 14.6 min/paired under ideal
utilization. All-T2 requires about 25.6–128 min/one policy under those same assumptions.
Planning searches, independently evaluated sites and extra truth draws multiply these costs unless
amortized with a valid cache. For example four uncached evaluations per day at 0.0569 s average
would require 0.2276 CPU s/day and exceed the per-policy allocation. Production budgets use observed
effective workers and paired cost, including tail retries. Gate throughput by a fixed cohort.
Reduce promotion scope or run a smaller targeted panel if the projection fails.

### 6.7 Milestones, registered targets and kill criteria

| Milestone and bet | TARGET and up-front arithmetic | Failure and fallback |
|---|---|---|
| M0, months 0–3. Parcel, product and measurement semantics survive hostile fixtures. | Exact output for the finite fixtures in §§3.1–3.8, including R2 objective + three dual families. For floating-point LP, certify primal/dual residual ≤ 10⁻⁷ at declared scales and matches local perturbations within $0.01/h and $0.01/dry st. Final dry/water closure ≤ max(0.001 kg, 10⁻⁸ × largest matching kg balance term) for the deterministic synthetic kernel. | Any created or double-sold mass, mismatched support accepted, invalid quality release, wrong B premium-dual labeling, or missed planted counterexample blocks admission. Repair the mechanism and rerun known answers. |
| M1, months 3–6. Limited WLS and T0 support decisions in independent regimes. | Replay the R2 residual and injected gross error. Set residual α = 0.01 and require ≥80% power for the smallest predeclared decision-material injected bias, per measurement family with a witness for affected decisions. R2's inputs imply roughly 11,467 dry st minimum detectable bias for one window, so 2,000 dry st materiality requires added independent information. Test covariance, structural outliers and at least one rank-one and rank-two sensor topology. | Conflicted periods are quarantined. A rank or power failure disables attribution or decision precision. Report what a reference weighing or paired volume/density sample would resolve. |
| M1–M2, months 3–12. Quantified slate uncertainty lands on held-out truth. | On each sealed archetype, freeze a 90% joint predictive region for the contracted slate and count 170–190 covered episodes in 200 independent episodes. `P(pass)=Σ_{k=170}^{190} Binomial(200,p)[k]` = 0.986963 at p=0.90 and 0.043022 at p=0.80. Declare per-regime denominators. Later shadow validation holds out whole phase/liner/weather clusters and publishes interval coverage and sharpness at their effective resolution. | Over- or undercoverage outside the band, narrow ranges acquired using target leakage, or no eligible field cohort defers site qualification. Keep the calibrated simulation lane distinct. |
| M2, months 6–12. Decision promotion catches consequential divergence. | Fix one policy, costs and truth suite before revealing labels. Zero unflagged reversals in 72 independent stress episodes in each of FA-1 and FA-3. A 2.5% one-sided allowance per archetype gives simultaneous at least 95% coverage, `1−0.025^(1/72)=4.9944%` upper bound per archetype if there are zero misses. A true 5% miss rate passes an individual gate with probability 2.4894%, and a true 1% rate passes with 48.4991%. This gate favours avoiding unsafe promotion misses. On routine episodes require ≥80% actionable T0/T1 feasible decisions with no hidden-constraint breach, and report denominators including holds. | One unflagged reversal blocks E as default in that operation lane. A policy refusing routine episodes can fail coverage even with zero misses on stress cases. Fall back to D, request the missing observations and pre-register a new suite if the mechanism changes. |
| M2–M3, months 6–18. Added model detail earns its cost. | On the paired cohort, count any missed firm shipment, misrelease, hard limit breach or choice with true opportunity loss above the predeclared site decision margin. P0 synthetic margin $100/day (e.g. $0.10/dry st × 1,000 dry st/day). Require no hard feasibility regressions and lower paired regret than the T0/empirical alternative after observation and compute costs, at median and 90th percentile. Apply the §6.6 paired CPU ceiling and publish 95th-percentile time and refusal rates. | If dynamics fail the regret, hard-limits or compute gates, use them only as a test oracle or where a separate scoped case earns admission. No scale-up on synthetic evidence alone. |
| M3, months 12–18. Optional block model changes a phase decision. | Compare face-only with a candidate spatial realization on untouched bench/facies data and through the same extraction planner. Require a registered change in robustness or value after drill and model costs, or material separation/timing benefit on a decision fixed before training. | Keep face/facies support and abstain from unsupported selective extraction and site-specific grade/reserve claims. |

**OPEN items and defaults.**

| Open question | Default pending evidence |
|---|---|
| Within-domain transfer of crusher, screen and cyclone cards to actual aggregate plants | Use empirical slates on observed windows. Treat archetype priors as model-conditional. Start shadow admission with sample streams and blinded methods. |
| Scale/density bias and reclaim segregation | Publish aggregate observables or supported bounds. Refuse point pile mass/grade or pinpoint error attribution if rank/power fails. |
| Regional sieve series, test-edition bridges and non-additive blend transfer | Require an explicit registered conversion or representative approved test. Leave unresolved use blocked. |
| Current wash pond operation and legal release | Use recorded limits only for their support. Unknown, expired or conflicted headroom excludes affected actions pending evidence. |
| Cost terms, weather/availability and wear behavior | Model ranges on qualified family support. Request plant metering, run hours and lifecycle costs before making a site-specific optimum claim. |
| Actual worker costs, approved upstream APIs and release-data licence | Use bounded local interfaces and reproducible fixtures. Hold higher tiers, public redistribution and field-qualified labels pending admission. |

## 7 Flagship check and falsifier (b)

| Flagship | What the physical state delivers | Decisive observable test or boundary |
|---|---|---|
| FA-1 | Bench limestone → ROM → three-stage crusher/screens/recycle → manufactured-sand wash → individual piles and loads. Keep the co-product slate under market and circuit constraints. | Run R2 A/B/C and arrival-order/quality refuters. Real stage requires feed and product samples by setting/regime, independent weights and sufficient data to value a change at the actual bottleneck. |
| FA-2 | Rail terminal is an inventory node with origins, transfers in transit, moisture changes, verified acceptance on receipt and finite dispatch capacity. | One train transfer consumes one originating lot and creates a receipt once. Reclaim and internal vs external shipments share stock and obey destination uses. No assumed geology at the yard. |
| FA-3 | Facies-based extraction, variable sand/stone PSD, wet screen and classification, dewatering, returns and seasonal pond capacity. | Run the two wash resource frontiers plus frozen/limited-water and high-clay cases; check fines and usable pond volume after settling, product gradation and released shipments. |
| FA-4 | Conserve extraction and qualified lots through local changes, internal movements and owner-effective time. Export mass and evidence for commercial reserves, terminal inventory and cost accounting. | Audit disjoint units, periods, transfer pairs and price decks. The plant LP uses incremental margins; regional aggregation retains quarry/source and use validity. |
| FA-5 | Public source ratings on their original supports and wide archetypal joint slate alternatives for posterior draws. | Publish qualified source/use only when supported. Individual settings, shift production, real-time stock, marginal plant hour and reserves are refused without local evidence. |

**FACT and OPEN — Model/data re-check.** Falsifier (b) does not fire for this domain. There are
published quantitative test/qualification models plus free U.S. test inputs at real source/use support.
That is a narrower claim than knowing any site's hidden plant response. Use the following evidence table
as an admission rule.

**FACT (primary spot check).** WSDOT's 2026 specification §9-03.8(1) sets the HMA wear ceiling at
30% loss after 500 revolutions and the wearing-course degradation factor floor at 30 index units.
The dated PS-B-344 mineral aggregate report lists 12% LA wear and a degradation factor of 81,
both within those criteria, and lists HMA wearing course as an approved source use. The report
also calls for acceptance tests as necessary. This is a public known answer for two quantitative
checks plus a source/use label. A complete product-release fixture would also require the
remaining criteria and lot evidence. [WSDOT specifications](https://www.wsdot.wa.gov/publications/manuals/fulltext/m41-10/ss.pdf) · [WSDOT PS-B-344](https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344)

| Quantity | Published quantitative model and free U.S. calibration/validation data | Scope of claim |
|---|---|---|
| Source/use quality and approval | **FACT** Method-defined indices and quantitative decision rules have publicly accessible source ratings and test results. TxDOT CRSQC lists LA, soundness, Micro-Deval, acid-insoluble and other rated fields, with qualifiers. SCDOT QPL 2 exposes abrasion, absorption, specific gravities, soundness fractions and sand equivalent. WSDOT includes dated test/use records and ASR results. E384–E388, E870, E889, E919, rechecked at primary sources. | Admission benchmark for source/use/month with actual method and missingness. Use later reports as independent tests of rule-derived predictions where records and thresholds match. No assumption that source ratings identify lot values or independent training examples across DOTs. [TxDOT concrete catalog](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf) · [SCDOT QPL 2](https://info2.scdot.org/Materials/QualProd/2%20QPL.pdf) · [WSDOT PS-B-344](https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344) |
| Bench geometry and loose volumes | **FACT** Difference of aligned top and base surfaces is quantitative, and free U.S. 3DEP point clouds/DEMs can condition broad geometry and exercise volume kernels. **OPEN** Neither a suitable survey pair at the required dates nor pile density exists by default. | Public proxy for geometry only on checked support. Prove loose dry mass through site-specific bulk density and independent observations. [USGS 3DEP](https://www.usgs.gov/3d-elevation-program/about-3dep-products-services) |
| ROM fragmentation, crusher PSD, wet screening and cyclone partition | **FACT** Quantitative models exist (Kuz–Ram/Swebrec, Whiten, Karra, Plitt), and linked primary case studies can challenge model forms. **OPEN** This pass found no free matched U.S. panel with targeted plant, face, setting, stream PSDs, wetness, wear state and outputs across interventions. | Priors and synthetic oracles support development. Site transfer needs independently held-out operating data. |
| Joint yielded slate, true saleable tons, pond state, costs, wear and marginal plant hour | **FACT** Mass balances and LP supply a quantitative model conditional on input. Wear and power cards describe forward mechanisms. **OPEN** This pass found no free matched site-day observations of the decisive plant coefficients, demand caps and pond headroom. The active row and true LP sensitivity are unidentified by public ratings, coarse production totals or energy prices alone. | Compare proposals on sealed inputs. Withheld shift/site records are necessary for a field-qualified decision. |
| Unobserved grade/shape by stage, segregation and nonlinear blend response | **OPEN** Method tests and published examples exist, yet the pass verified no generally transferable quantitative model plus free matched U.S. validation corpus linking these latent states to acceptance after intervention. | Stage shape is a calibrated local model. Require representative tests for decisive nonlinear or method-specific blend gates. |

Public catalog observations need dated source and method provenance. Use shared survey/producer evidence
as a single information source if copied across reports. Leave unknown licence status as source-linked
observations pending actual redistribution terms. E612/E613 precise numeric transfer, E648's tertiary
reduction-ratio rule and vendor-claimed inventory/automation performance (E698/E706) are **[U]** as
general site inputs. These values were unnecessary to the decision.

## 8 Plan-ready summary

- **Adopt** H-B2-E, conditionally, with H-B2-D for decisions from thin data. The durable unit is the
  support-typed material parcel with append-only movements, conserved dry solids/water and method claims.
  Fixed per-setting yield vectors survive only as within-regime baselines.
- **Modules** `contract/material`, `deposit`, `plant`, `inventory/recon`, `campaign`.
  B1 sets final crate and binary names. No direct dependency on mining's domain schemas.
- **Types** `SourceSupport`, `MaterialParcel`, `ProcessRegime`, `Slate`, `SiteState`,
  `PileLayer`, `Observation`, `MeasurementModel`, `Qualification`, `ReconciliationConflict`,
  `Claim<T>`, `ConstraintPrice`.
- **Registries** Unit and basis, sieve series, method/edition, use/specification/approval, blend rule,
  observation covariance, regime/card, model-validity envelope, exposure and solver budgets.
- **Verbs** `deposit project-feed`, `plant evaluate-slate`, `plant compare-tiers`,
  `quality evaluate-use`, `inventory reconcile`, `inventory inspect-conflict`,
  `campaign plan`, `campaign explain-constraint`, `evidence rank-measurements`.
- **Inventory** Reconcile on dry mass and water, audit categorical tickets before WLS, carry correlated
  measurement error, enforce rank and gross-error power, and persist conflicts without a plug.
  Mining's 128/64 and 48-period constraints govern its admission as an oracle. Lift generic numerical
  interfaces after an actual graph/covariance test.
- **Fidelity** T0 regime-conditioned joint slate and planning LP. T1 is calibrated steady
  crushing/screening/classification with a recycle witness. T2 evolves bins, outages, ponds and
  release at validated action clocks. Promote only in response to supported constraint or value flips.
- **Qualification** Grade, moisture and mass use their declared denominator and method support. LA,
  soundness, Micro-Deval, ASR and approval require representative governed evidence under their own mechanisms.
  Additive conservation never supplies permission to ship a lot.
- **Economics** Carry named physical constraints and separate product-balance, market-cap and plant-hour duals.
  R2 plant-hour known answers are $0, $1,763.592233 and $2,850 per hour. Verify exact closure and
  local sensitivity before solver admission. Inventory age and reject costs persist to terminal scoring.
- **Gates** M0 exact synthetic balances/refuters and three R2 cases. M1 detect a preregistered material bias
  with ≥80% power and refuse unidentified splits. M1–M2 held-out 90% joint coverage test. M2 zero misses
  on 72 independent stress episodes per archetype and ≥80% actionable routine coverage. M2–M3 measured
  paired B2 ceiling 0.08789 CPU s/day per policy under the stated 32-worker envelope, plus regret and
  time/constraint checks.
- **Kill criteria** Any manufactured mass or false use qualification blocks admission. A consequential
  missed promotion or a failed regret/CPU gate retires that higher-fidelity default in its lane.
  A block model requires a phase decision gain on held-out data. Refuse extrapolation where there
  is no admissible field support.
- **OPEN** Actual joint response surfaces and latent states, admissible upstream crusher-card integration,
  local assay/degree-of-segregation evidence, audit-grade loose dry mass, wash capacity, wear cost and
  measured compute. Start FA-1 and FA-3 with scoped priors and synthetic known answers. Require real
  observations before site qualification. B8 receives conserved physical quantities and provenance.
