| Field | B4 record |
|---|---|
| Pass | B4 · Markets, pricing, logistics and customers |
| Pane | `cod_3` · `RS-20261128-how-should-frankenaggregates-b` |
| Pivotal question | PU-4. Which commercial and logistics model couples qualified demand and price to production, inventory and dispatch, and which claims and features can the evidence support? |
| Inputs read | B4 marching order, question of record, MOR_CASE decision contract, B4 evidence in Parts A, B, D–I, and relevant ranges of R1, R2, R4, R5, R6a, R6b, R7, R8 and DR1/DR2. Digests and generated reports supply leads. Primary re-checks appear in §3. |
| Commits checked | `franken_networkx@16d42659c`, `frankenscipy@f16c708bc`, `franken_mining@f3134cb2`, pinned source reads. |
| Beads filed | `H-B4-A bb-fg5`, `H-B4-B bb-93z`, `H-B4-C bb-3mt`, `H-B4-D bb-ubk`. |
| Label legend | **FACT** verified source or reproducible calculation, with support stated. **DESIGN** proposed choice. **HYPOTHESIS** falsifiable expectation. **TARGET** admission threshold. **OPEN** unresolved with default. **[U]** unverified. **Synthetic** fixtures and assumptions have no field standing. |
| Units and vintage | Currency is USD. st = short ton (2,000 lb), t = metric tonne (1,000 kg), Mst and Mt = millions of their respective units. Distances in road mi unless stated. Public-source access 2026-11-28 UTC. |

## 0 Verdict

**DESIGN.** Adopt qualified reachability, constrained fulfillment and evidence-gated own-site decisions as three interfaces.
The public twin estimates which suppliers could serve a use and how a metro could balance under stated scenarios.
A single operator can compare actions using its own product, ticket, cost, quote and haul evidence, plus bounded unknowns.
In the gym, vary anonymous outside supply and buyer behavior across sealed worlds.

Keep nearest qualified delivered cost and fixed prices as a baseline. Use integer min-cost flow for pure networks,
a small LP for shared plant and terminal constraints, and sparse PDLP as a bound candidate with independent primal verification.
Treat an LP marginal as the value of relaxing its modeled constraint. Carry shipment prices from contracts and quotes.

**FACT (synthetic).** A 20-mi limited route costs $6.61/st, while a legal 25-mi route costs $5.70/st under the same truck model.
Two public-history-equivalent demand curves turn the same +$0.50/st into +$36.57 or −$133.92 per modeled 100 st of opportunities.
In FA-1 the annual gross ceilings are $240,000 for a 1-percentage-point saleable-yield gain, $600,000 for a $0.50/st price
increase and $360,000 for removing 10 minutes of queue per relevant trip. Actual demand, retention and saved-cost incidence
reverse the ordering. All figures come from the declared scenario and executable checks in §§3 and 6.

**OPEN.** Live own-site lane terms, compliance approval, quote elasticity, appointment performance and rail/water contracts.
Until independently validated, publish scenarios and floors, use read-only shadow receipts, and abstain on unresolved rankings.

## 1 The paradox in your terms

One constrained plant produces several grades in fixed or linked proportions. A quote commits some combination of grade,
source, dollars, dates and service. It can sell the residual product of a useful campaign or pull a loader, st of stock and
a shipping slot away from a better commitment. A distant approved quarry via a nearby yard can beat a closer road quarry.
A nearby source with an invalid use approval or a weight-restricted gate route may be infeasible despite a low list price.

A spatial model with the wrong eligibility, capacity or fuel basis can fit net tons and average prices. Shipment averages
also hide mix and freight. The black-box fit can consequently advise a price rise when its own contribution falls.
The same data gap matters to dispatch. Shorter on-site time may reflect moving detention to the carrier or the gate queue.

**⊘ Level-Split.** Keep project/use eligibility, road reach, scarce capacity and actual customer choice as distinct observables.
Distinguish the supplier's offer, customer delivered outlay, supplier net realization and physical economic cost.
Preserve four timestamps on observations (event valid time, receipt time, decision cut and public release or revision).
Forecast labels carry the release vintage so hindsight updates can be replayed without contaminating the initial decision.

**𝓛 Recode.** Define a good decision as an authorized, feasible change whose contribution differential survives plausible
unknowns or whose downside fits a predeclared limit. Evaluate that difference before estimating a market-wide price surface.
Capacity and quality bind in all scenario draws. Quote response can be Indeterminate and still permit a dispatch decision.

**⊞ Scale-Check.** Gate travel and detention are minute-level, campaign and inventory decisions are daily or weekly,
quotes and awards resolve over weeks and months, annual letters and contract escalators have effective dates,
and available sources change with years of permitting or terminal investment. County and state totals belong to the
public forecasting lane. Each tier stores the coarsest justified support and aggregates with explicit origin-to-use bridges.

## 2 Hypotheses

| Hypothesis | Claim and mechanism | Sharp falsifier | Expected evidence | Cheapest discriminating test |
|---|---|---|---|---|
| **H-B4-A** · `origin: proposed` · simplest baseline | A fixed own price schedule and the cheapest qualified delivered source give useful operational and commercial decisions. Use a static road-cost catchment. | A feasible second source serves demand the first cannot, or a route's legal payload reverses its rank. | Correct rankings and enough deliverable supply in route and dispatch fixtures. | Enumerate two source capacities and compare two routes with distinct posted weights. |
| **H-B4-B** · `origin: proposed` | A capacity-constrained delivered-cost min-cost flow can stand in for local clearing. Use directed, product/time-specific supply and demand nodes. | Shared rows or order/batch effects change the feasible set, or identical feasible menus produce different realized purchases. | Exact flow optima, balanced terminal states and out-of-sample aggregates with predicted volume bands. | Add a fines disposal row to a coarse capacity fixture and inspect whether per-product flow still respects it. |
| **H-B4-C** · `origin: proposed` | Public levels and averages recover local price response and rival reaction sufficiently for strategic equilibrium. Estimate spatial discrete choice and seller response. | Same public observables, opposite signs of the marginal price action. | Independently observed buyer alternatives, price variation, share changes and stable fitted slopes. | Construct two logistic slopes with the same historical level and compare +$0.50/st. Check what public series actually measure. |
| **H-B4-D** · `origin: third_alternative` | Evidence-gated own decisions can earn their keep without a fitted market price. Compute an action-difference interval from qualified, fulfillable scenarios and measure which input can change the recommendation. | Intervals usually fail to resolve decisions, or supported proposals lose against the strongest admissible own baseline. | Tightened, auditable intervals from tickets, load-out times, terms and own quote outcomes and predictable abstention when evidence is weak. | Solve a small decision flip and a widened sensitivity case, then freeze and score independent own episodes. |

## 3 Tests, refuter-first

### 3.1 Try to kill A and B with physical constraints

**✂ A, route and supply.** Use the synthetic truck and prices in §6.7. The posted 66,000-lb route permits 18 st with a
30,000-lb tare. Its 20 mi cost $119/trip or $6.6111/st. The route that permits 25 st costs $142.50/trip over a 25-mi
one-way distance or $5.70/st. Cheapest-source assignment also fails independently of routing. For an 80-st order,
A offers $20/st but can release 50 st. B offers $23/st and can release the 30 st backfill. Enumeration gives 50 st
and 30 st for $1,690, versus an infeasible constrained-A-only assignment of 80 st at a paper cost of $1,600.

**✂ A, source identity. FACT.** WSDOT's `PS-B-344` is listed for concrete and certain HMA uses with separate use records.
The same report lists an expired riprap test and explicitly withholds riprap approval. It also points to a co-located RCA
identifier and a separate quarry identifier. A site boolean, a coordinate join and substitution by name each fail that case.
TxDOT separates concrete and bituminous catalogs. Tex-499-A describes the monitoring program and Surface Aggregate
Classification. Tex-499-A §1.3 explicitly exempts matching published tests when ratings meet the job spec.
Verify rated values against the job and apply remaining project acceptance requirements. E889, E869–E871 and E701
re-checked with that qualification.
[WSDOT source report](https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344),
[TxDOT catalog index](https://www.txdot.gov/business/resources/materials/material-producer-list.html),
[Tex-499-A](https://ftp.txdot.gov/pub/txdot-info/cst/TMS/400-A_series/pdfs/cnn499.pdf).

**✂ B, co-products and time.** A run of at most 10 feed st yields 0.6 coarse st and 0.4 fines st per feed st.
Independent coarse flow says 6 st are available. Two st of lawful fines headroom cap feed at 5 st and coarse at 3 st.
A fixed-cost scheduled 8,000-st train likewise cannot be represented as any independently available quantity of
fractional train service at a linear per-st charge. Schedule it as a fixed arrival for a flow relaxation, or model the
batch and its acceptance explicitly. The small 80-st allocation above still establishes a valid role for the solver.

**FACT, rail evidence.** The Dallas merger record describes economically available TxDOT-qualified truck and rail sources,
rail-fed yards typically supplied from 100–200 mi away and able to handle 75–100-car unit trains. The remedy package paired
an Oklahoma quarry with Dallas-area yards. It supplies a topology and qualification test fixture. E785–E786, E1030–E1031
re-checked against the filing. [DOJ competitive impact statement](https://www.federalregister.gov/d/2014-15959).

**FACT, pinned solver inspection.** Ran `git -C ../<repo> show <pin>:<path> | nl -ba` from the project root on these blobs.

| Evidence | Result and consequence |
|---|---|
| E557, E560, E562 · `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs:779–811,824–836` and `src/lib.rs:1883–1935` @ `16d42659c` | The Nov. 22 overflow-safety commit 23519093f is ancestral to the pin. Integer simplex takes signed i64 demands, i64 caps and costs and returns status, total and arc flows. The smallest documented transport test routes 4 units for cost 10 with the cheaper path capped at 2. The nearest-source Dijkstra entry point initializes all sources to zero and missing, negative or non-finite weights become 1.0. A bad edge can create a plausible false route. Validate before use and build a typed directed routing adapter. |
| E568–E569 · `frankenscipy/crates/fsci-opt/src/linprog.rs:27–43,208–218` @ `f16c708bc` | Dense `&[Vec<f64>]` equality and inequality matrices, no presolve, row marginals from the final basis. A dense 10,000-row by 100,000-column matrix would alone be ~8 GB at 8 bytes per entry. Reserve for small site and oracle cases. |
| E543, E244 · `franken_mining/crates/fmine-lp/CONTRACT.md:15–54,265–275` @ `f3134cb2` | Sparse CSR restarted PDHG (PDLP) with outward-certified lower bound for minimization when available. `Optimal` denotes a stopping rule. The returned `x` may violate rows and the crate lacks feasibility polishing, unboundedness detection and MILP/QP. Dispatch requires a separately checked feasible primal. |
| E245 · `franken_mining/crates/fmine-econ/src/price_deck.rs:13–40,78–88` @ `f3134cb2` | Commodity deck keys Au, Cu, Ag and Sn and has no aggregate customer/use lane. Reuse versions, effective dates and uncertainty pattern and build a local quote and fulfillment model. |

These source checks cover call signatures and documented failure states. The only behavioral runs in this pass are the
independent stdlib Python known-answer fixtures.

### 3.2 Try to kill C with a price-action reversal

**† Constructive refuter.** Synthetic history has 100 st of opportunities, 80 st sold, $18/st price and $10/st avoidable
cost. In each world set logit purchase probability to `σ(log(4) − β × (P − $18/st))`. For β = 0.05 and β = 2 per
(USD/st), historical volume, ASP and contribution are identical at $18/st. At $18.50/st, expected sales are 79.597 st
and 59.539 st. Incremental contribution is +$36.57 and −$133.92 respectively. Repeating the same price/terms history
does not distinguish them. Aggregating over products, unobserved choice sets and changing mix adds more free dimensions.
This establishes a missing identification condition, regardless of which logit solver is used.
[Train, Discrete Choice Methods with Simulation, chs. 3 and 13](https://emlab.berkeley.edu/books/choice2.html).

**FACT, public observation limits.** USGS MIS Tables 1, 3 and 5 estimate tons sold or used by producers. Its dollar totals
use 2024 Minerals Yearbook estimates. USGS describes MSHA-hour-based nonrespondent imputation in its time series.
The Vulcan FY2025 report gives $21.98/st freight-adjusted segment ASP on 226.8 Mst shipped, with a separate freight
line in the reconciliation. Those supports cannot resolve quote elasticity or an individual quarry's FOB. E735,
E945–E947, E959, E1000 and E1002 re-checked. [USGS MIS Q2 2026](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf),
[USGS time-series methodology](https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use),
[Vulcan FY2025 10-K, freight reconciliation](https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm).

**FACT, transaction mechanism.** Martin Marietta's FY2025 10-K describes local pricing, possible multiple increases during
the year, and ordinary customer POs without firm volume commitments. DR2's annual/periodic letter is a plausible workflow
to support. Its prevalence, realized timing and terms remain [U]. TxDOT's letting pages expose public bid items, upcoming
quantities and tabulations. These are project procurement observations with item scope, including installed work where
specified. They identify neither a subcontract material invoice nor private lost quotes. E773 and E872–E873, with DR2:92–115 as the workflow lead.
[Martin Marietta FY2025 10-K](https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-20251231.htm),
[TxDOT bid items](https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html),
[TxDOT bid tabulations](https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-tabulations-dashboard.html).

### 3.3 Try to kill D with wide ranges and a queue artifact

**⌂ D, decision test.** Use §6.7's inputs. If incremental qualified sales are at most 10,000 st/yr with $12/st net
value, yield contributes at most $120,000/yr before intervention cost and any unsold-stock penalty. If 50%–100%
of the queue saving accrues to the producer, it contributes $180,000–$360,000/yr before intervention cost. Queue
beats yield by at least $60,000/yr on these assumptions. It remains ahead if the queue intervention's incremental
annual equivalent cost relative to yield is below $60,000/yr. At 0%–10% price-related volume loss, the price change
spans −$420,000 to +$600,000/yr. Its rank is unresolved.

Now loosen the yield sales cap to 20,000 st/yr and queue capture to 25%–100%. The $90,000–$360,000/yr queue
interval overlaps the $0–$240,000/yr yield interval before intervention costs. D gives a useful refusal: the ranking
can turn on haul terms, incremental demand or implementation cost. These scenarios demonstrate behavior of a proposed
decision rule. Their bounds have no asserted field coverage.

**FACT, queue model.** With 18 arrivals/h and two independent servers of 10 trucks/h each, the Erlang-C mean queue wait
is 25.5789 min at utilization 90%. A stated service-variability approximation with Poisson arrivals and service-time
SCV 2 gives 38.3684 min. This is an approximation to M/G/2. Appointment waves, shift closures, blocked lanes and coupled
scales invalidate the stationary calculation as a dispatch forecast. At or above unit load it has no finite stationary
mean. E713 re-checked by formula plus rationals in the test. [Whitt, GI/G/m approximations](https://www.columbia.edu/~ww2040/ApproxGIGm1993.pdf).

**Receipt.** From `planning/brenner`, `python3 -I deliverables/scripts/b4_known_answers.py` exited 0. It enumerated
51 integral flow assignments and 11 possible feed settings, checked two observationally equivalent logits and compared
the FA-1 thresholds, queue and gate arithmetic. Neither company telemetry nor a native solver was run.

## 4 Self-attack

**† Strongest objection to D.** Ranges can make any quote policy look prudent. A model that always abstains after seeing
its own uncertainty leaves the sales manager to do the hard part. The visible quote archive overrepresents offered
opportunities and won jobs. Customers who quietly split the next order, stop requesting quotes or wait for a revised
letter may leave no labeled loss. A selected holdout of shipped loads rewards a model that just learns the current
customer mix. Time-stamped coverage, action overlap, and observed follow-up are harder to obtain than ticket volume.

A cash benefit from faster load-out can also vanish under a flat haul contract. Appointment slots may remove the visible
queue by delaying staging or shifting it outside the site. If our claim of value relies on a carrier-time transfer or
deferred delivery, the margin ledger can be internally correct for one desk while total costs increase.

**Abandonment observation.** At the first authorized and properly resolved 30-block evaluation, retire D as the default
commercial recommendation if fewer than 24 blocks support an actionable comparison or fewer than 20 are material
wins vs the frozen strongest own baseline under the acceptance rules in §6.8. Also retire a site deployment immediately
for a false qualified/feasible certificate, a prohibited competitive feature reaching pricing, or a repeated increase
in total truck-cycle P90 despite shorter gate wait. Preserve descriptive reach, scenario intervals and transparent
baselines. When the comparison lacks causal support, report it as unresolved and leave the promotion unearned.

## 5 Verdicts and bead updates

| Hypothesis | Verdict | Final bead description | Role and deciding evidence |
|---|---|---|---|
| H-B4-A · `bb-fg5` | **DOWNGRADE** | `state: downgraded`, `confidence: high` | Static qualified catchment and fixed price baseline. Legal payload and source capacity break the claim of sufficiency. |
| H-B4-B · `bb-93z` | **DOWNGRADE** | `state: downgraded`, `confidence: high` | Exact routing primitive and conditional spatial clearing with shared rows where needed. The fines and train cases require stronger constraints. |
| H-B4-C · `bb-3mt` | **KILL** | `state: killed`, `confidence: high` | Reject identification of live strategic price response from public aggregates. Retain the anonymous buyer-choice functional form for sealed scenarios or narrowly verified own forecasts. |
| H-B4-D · `bb-ubk` | **SURVIVE (amended)** | `state: survived`, `confidence: medium` | Own scope, explicit value capture, robust intervals with abstention counted, and measured decision usefulness. Evidence is synthetic and source-checked at this stage. |

All four records were created and each description was updated using `br` from `planning/brenner`.

## 6 Recommended design

### 6.1 Typed contracts and module boundary

**DESIGN.** Use module names below pending B1's crate naming and build-graph decision. Keep ownership of product quality
and physical production in B2. Share a market snapshot across B3's frozen desks and B6's public twin. The accounting bridge
in B8 posts events and applies book policies. B4 supplies commercial and physical receipts.

| Module | Owns | Main interface |
|---|---|---|
| `market::qualification` | `ProductSpecId`, `UseId`, `MaterialSourceId`, `ApprovalRevision`, `ProjectAcceptance` | `eligibility(origin, lot, requirement, ship_window, as_of)` returns evidence-bearing Eligible, Ineligible or Unknown. |
| `logistics::routing` | `GateId`, `RoadEdge`, `ModeLeg`, `TruckConfig`, `WeightRuleRevision`, `HaulTariff`, `FeasibleLane` | `route(origin_gate, receiver_gate, equipment, ship_window, as_of)` returns route, allowable payload, duration and priced components. |
| `logistics::terminal` | `TerminalNode`, stock by origin/product lot, arrival batch, storage and handling calendars, shipment/reservation events | `transport_options` and `available_to_promise` with inventory, transfer, weather and batch provenance. |
| `dispatch` | `TripId`, `StageEvent`, `AppointmentWindow`, capacity and service-state versions | `replay_dispatch` and `compare_slots` produce paired service, cycle cost and detention outcomes. |
| `market::demand` | `DemandCell`, `DemandVintage`, `ProjectDemand`, `BuyerChoiceScenario`, scenario and outside-option IDs | `forecast_demand` emits time-spatial intervals with explicit coverage, release lag and missing support. |
| `market::allocation` | `AvailableSupply`, `SupplyBand`, `ShipmentPlan`, `FeasibilityReceipt`, `ConstraintValue` | `catchment` and `allocate` emit reachable sets, conditional allocations and unserved or unknown quantity. |
| `commercial` | `CustomerId`, `QuoteVersion`, `ContractVersion`, `CallOff`, `CreditRule`, `OutcomeEvent`, `DecisionCard` | `quote_evaluate`, `compare_actions`, `register_forecast`, `record_outcome`. Real input and output permissions per B7. |

Use distinct physical site, material source, producing lot, owned entity and sales/loading gate IDs. Version ownership and
all edge and evidence joins as of decision time. Qualifications bind jurisdiction/agency, source ID, product/use/spec
version, valid interval and tests or explicit test exemption. Lot segregation and project acceptance survive transload.
A yard may have its own authorization where rules require it. Unknown qualifications belong on maps with an Unknown flag
and stay outside certifiable fulfillment. Future expiries must cover promised delivery or the order is conditional.

Every mass carries `TonBasis` and moisture basis. Truck loading limits apply to as-weighed lb. The plant balance uses
its declared mass basis with water converted explicitly. Use currency minor units for settlement, checked scaled
coefficients for planning and finite explicit conversions for comparison. Forecast outputs use `Claim` support
(site/lot/market × product/use × period), source lineage, additivity, uncertainty and decision/release vintages.

### 6.2 Commercial events, terms and valuation

**DESIGN.** One `OpportunityId` per account × project × use × buying episode. Record request, no-bid decision, amendments,
dispatchable release and actual results with immutable version IDs. An annual letter changes a schedule on an effective
date. A project quote has valid-to, project/spec, location, freight payer and quantity bands. Contract terms distinguish
take-or-pay / minimum commitment, fixed blanket amount with releases, nonbinding estimate and open spot. A nonbinding PO
or letting award informs a demand distribution. Reserve hard capacity for accepted firm releases or the executed minimum.

Record status `open | won | partial | lost | expired | no_decision_observed | cancelled` with awarded and shipped
quantities separately. Deadline expiry with no observation stays censored. Log known reason and no-bid decisions, and
track unlogged opportunities using a registered denominator/missingness interval. For N known eligible opportunities,
W confirmed wins and M unresolved outcomes, bound win rate by W/N to (W + M)/N before any assumption on missingness.
With an unknown opportunity denominator, report the logged cohort only. One quote may produce many tickets.
Combine revisions into one outcome for scoring. Cohorts and chronology freeze before results or invoices arrive.

| Buyer / channel | Commercial decisions and dispatch commitments |
|---|---|
| Ready-mix plants | Approve source and spec for fine/coarse product, batch reliability, receiving rates, contracted prices and call-offs. Treat downstream ready-mix shelf time at the concrete node. |
| Asphalt producers | HMA mix/design and end-use approval, campaign volume, receiving windows, aggregate storage, moisture and contamination constraints. |
| Contractors / DOT jobs | Separate agency owner, general contractor, material purchaser and job receiver. Bind the actual buyer, spec item, quantity evidence, job calendar and amendment history. |
| Own plants / yards | Route under the same physical constraints. Attribute transfer price, external opportunity cost and legal entity independently. |

Before tax, customer outlay is material component + quoted freight + fuel and service charges − invoice/earned rebates,
plus any customer-procured haul. A quoted all-in delivered price has those components already bundled as disclosed.
Avoid double counting estimated rebates, included surcharges, or marginal haul twice. On export supply both invoice lines
and estimates with versioned pricing basis. Carrier charge is independent of freight billing. Use voyage or haul charge
basis (per load, st, mi or hour), index and reset dates, base, deadband, cap/floor, haul payer, minimum load, detention,
and return terms. For index-linked fuel charges, preserve the index region, edition and observation date.
For example, multiply the observed USD/gal change relative to a contract base by an agreed gal/st coefficient,
then apply the stated index deadband and cap. [EIA regional on-highway diesel series](https://www.eia.gov/petroleum/gasdiesel/).

Quarterly tiered rebates accrue across eligible volume and true up against the final ledger.
A change in contract tier or a minimum may make next-st contribution discontinuous.

Own incremental cash contribution = external net revenue − avoidable operating cost − incremental logistics and credits
not already netted from revenue. For a quote screen on a fixed plan, subtract the binding inventory and capacity
opportunity costs. To compare recomputed plans, use their direct difference in contribution. That difference already
captures displaced transactions and should carry no additional shadow charge. Use finite changes to check marginal
values at breakpoints. The contribution floor covers avoidable costs, committed terms and displaced contribution.
A separate full-cost/book scenario can inform capital and price policy. Transfer receipts carry physical lot and paired
counterparty IDs. Consolidated contribution counts outside sales once, retains actual incurred cost and applies B8
eliminations. Measured inbound material cost, ledger transfer price and forgone external netback stay as separate fields.

Register a DecisionCard with action and comparator IDs, support, deadline, frozen own inputs, common scenario IDs,
feasibility certificates, payer, contribution difference interval, component costs, flip margins and the cheapest
observation likely to resolve the comparison. For each paired draw calculate attributable cash and service effects,
including implementation cost. With two minimization cost intervals, the lower saving bound is the comparator's
lower cost minus the candidate's upper cost. If a hard rule fails in a scenario, check whether the action's registered
fallback remains feasible. If no feasible fallback exists, reject the candidate. Admit a robust
improvement when the lower bound exceeds the declared materiality threshold and guardrails hold. Otherwise give the
bounds and decisive input or apply the approved baseline. Declare probability weights and permissible downside
in policy and carry their evidentiary support.

### 6.3 Demand formation, seasonality and customer choice

**DESIGN.** Estimate desired tons by destination county × quarter × end use × product/spec. Downscale to job window
or gate only with evidence. Start with a transparent end-use bridge and independent clocks.

| Use | Features known at decision cut | Calibration / validation |
|---|---|---|
| Public highway/base/asphalt and DOT concrete | District/county letting item quantities, award and start lags, job geometry and pay-item definitions, and observed contract progress where available. Apply bill-of-material factors and plausible schedules by item. | Held-out item quantities and award milestones, and independent own shipment by project when authorized. A bundled bid is a label for the scope it buys. |
| Residential | BPS county/city permits by units and structure, regional starts where reported, and site/subdivision lag with cancellations and starts under scenarios. | Vintage-honest permits/starts and independent authorized tickets. Keep state and finer shares conditional. |
| Nonresidential | Deflated construction put-in-place by type/vintage at published geography, staged jobs and permitting as coverage allows. | Hold out quarter and geography at data support and infer intervals for missing county activity. |
| Private rehab, landscaping, industrial/rail and other | Disjoint residual and separate reference classes, preventing double-counted end use. Permit substitution only when spec and job allow. | Volume bounds against reported vintages and authorized use-coded jobs. |

A physically specified line item can use `lane-mi × 5280 ft/mi × width ft × depth ft ÷ 27 ft³/yd³ × density st/yd³`
plus separately supported waste, compaction and mix factors. The county model uses constrained nonnegative intensity
and partially pooled coefficients over different activity units. Convert spend in real USD with named index vintage and
an estimated st/real USD slope. Simulate release scheduling through constructive activity, season and weather lags.
Model buyer cancellation/staging and mine production calendars separately from customer workable day and gate hours.
Allow correlated rain/freeze/flood regimes, annual price cycles, inventory pre-build and pent-up rescheduling.
Never scale observed state shipments by the same seasonal multiplier a second time.

**FACT (production proxy).** 2025 MCS estimates 1,500 Mt crushed stone with 72% construction use and 870 Mt construction
S&G. The July 2025 population is 341,784,857 persons. The construction-use production intensity under that basis is
`(0.72 × 1,500 + 870) Mt / 341.784857 M people = 5.705 t/person/yr` (~6.29 st/person/yr).
Using MIS's 1,480 Mt crushed and 923 Mt S&G with the MCS share gives a mixed-vintage sensitivity of 5.818 t/person/yr
(~6.41 st/person/yr). Raw MIS total is 2,400 Mt ÷ 341.784857 M people = 7.02 t/person/yr and uses a broader stone basis.
These are production reference classes, and the model must bridge inbound/outbound trade, recycled supply and stock change
to estimate consumption. E017, E656, E733–E734, E945–E950 and E975–E977 re-checked against primary tables and recalculated.
[USGS crushed stone MCS](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf),
[USGS sand and gravel MCS](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf),
[USGS MIS Q2 2026](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf),
[Census 2025 population](https://www.census.gov/quickfacts/table/PST045215/3609118223%2C00).

**FACT (geography check).** E978's ~3.8–12.6 t/person/yr uses 206 Mt Pacific and 277 Mt West North Central in MIS Table 5.
The 3.83 value reproduces with Census Pacific's 53.800 M people. MIS Table 5 lists CA/OR/WA for Pacific, while the
Census denominator also includes AK and HI. Aligning to CA/OR/WA gives `206 Mt / 51.630 M people = 3.99 t/person/yr`.
West North Central gives `277 Mt / 22.069 M people = 12.55 t/person/yr`. Carry the survey coverage footnotes.
Minnesota's S&G Q1 share is `1.81 Mt / 49.1 Mt = 3.69%`, an output profile example for FA-3 (E971).
Production snapshots are a seasonality calibration lane. Daily precipitation and temperature are features for local
closure bands. Require gate/crew logs before claiming workable-day probabilities at a site.
[USGS MIS Q2 2026, Tables 4–5](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf),
[Census state population download](https://www2.census.gov/programs-surveys/popest/datasets/2020-2025/state/totals/NST-EST2025-ALLDATA.csv),
[Census permits](https://www.census.gov/construction/bps/index.html), [Census starts](https://www.census.gov/construction/nrc/index.html),
[Census construction spending geography](https://www.census.gov/construction/c30/historical_data.html),
[NOAA GHCN-Daily](https://www.ncei.noaa.gov/products/land-based-station/global-historical-climatology-network-daily).

**DESIGN.** At M0 use bounded conversion, churn and share bands with common frozen draws for action comparisons. In
sealed buyer-choice worlds build a multinomial logit or thresholds plus incumbency, lead time and credit, with
an outside option (wait, substitute if qualified, cancel). A utility form is `a_use + a_incumbent − β_p P_del − β_t T`,
where β terms make utility dimensionless and reliable service is a stated feature. Unqualified or unavailable options
are removed. When a source fills, re-offer capacity or defer with explicit buyer behavior. Test order dependence and
non-logit regimes. A future own-lane buy/no-buy forecast fits a monotone own-price term, cohort intercepts, quote
attributes and censoring, compares to an own historical rate baseline, and stays inside observed support.
Forecast skill alone does not establish a causal price slope. Site-level elasticities remain OPEN absent independent
own price variation, decision-time choice sets, outcome coverage and overlap.

### 6.4 Multimodal routing and spatial allocation

**FACT.** The ordinary federal Interstate gross/axle precedents are 80,000 lb gross, 20,000 lb single and 34,000 lb tandem,
with `W = 500 × (L N / (N − 1) + 12 N + 36)` lb for spacing `L` in ft and `N` axles, rounded to the nearest 500 lb.
Apply all relevant consecutive axle groups, caps and signed exceptions. Texas publishes legal weights, restrictions
and permit conditions and distinguishes equipment and cargo categories. E680–E681 and E811 re-checked. The federal rule is
a default regime for matching edges, and route-specific state/local rules and verified permits enter the rule registry.
[FHWA bridge formula table](https://ops.fhwa.dot.gov/freight/publications/brdg_frm_wghts/index.htm),
[TxDMV limits](https://www.txdmv.gov/motor-carriers/oversize-overweight-permits/texas-size-weight-limits).

**DESIGN.** Table key is jurisdiction × facility/road class × segment or bridge × valid dates × vehicle/axle layout ×
permit status. Measure tare, axle configuration, axle spacings, tire/equipment limits, and evaluate supported distributions
per load. Take the minimum admissible payload over applicable rules, load posting, equipment, volume density and axle
distribution, on each loaded leg. Separately check the empty return and routing rights. A legal 80,000 lb gross and
30,000 lb tare give 25 st. A five-axle family with 44-ft outer span has at most 75,500 lb under that group formula,
or 22.75 st at the same tare before inner groups and local postings. Load limits and permit routes are effective dated.

Cost per st = `[c_loaded × loaded mi + c_empty × return mi + c_hour × cycle h + tolls + fixed/load + incremental
fuel/charges] / payable payload st`. With bundled mileage rates add only excluded components such as explicit detention.
Backhaul credit requires a documented return load scenario and must carry time and weight implications. ATRI is a
benchmark for motor carrier expenses, with a published $2.336/vehicle-mi in 2025 and $1.854/vehicle-mi ex fuel. At
25 st with an empty equal-distance return, $2.336 × 2 ÷ 25 ≈ $0.187/st per one-way mi before lane-specific additions.
The benchmark anchors general expense scenarios. Quarry tariffs need lane evidence. E675–E676 and E1050–E1051 re-checked.
[ATRI 2026 cost analysis release](https://truckingresearch.org/2026/07/new-atri-report-details-accelerating-costs-and-low-profitability-despite-cuts/).

| Mode / node | Capability and cost state | Planning treatment |
|---|---|---|
| Road | Direction, loaded and empty cost/time, axle and gate access, tolls, weather and receiver hours. | Cache reach by effective-date, equipment, scenario and use. A positive theoretical margin with an Unknown route has no dispatchable plan. |
| Rail / yard | Train length and mass, car cycle, turn slots, interchange/access, unloading rate, dwell/demurrage, dray, minimums, segregation and on-hand. | Start with arrival schedule and actual uptake. Synthetic 80 cars × 100 st/car = 8,000 st per train. If compatible free storage plus synchronous permitted unload-throughput is 7,000 st, schedule/hold/refuse the batch. |
| Barge / inland port | Barge/tow batches, draft, lock/canal constraints, water stage, terminal handling and truck-out. | Use event arrivals, unload calendars and berth/storage capacity. Low-water or ice regimes alter payload/time jointly. |
| Ocean self-unloader / import terminal | Vessel/berth compatibility, draft, unload rate, scheduled parcel, charter/fuel, customs/duty where relevant, weather, receiving and delivery cost. | Enter as timed batches carrying provenance through stocks and inland legs. Terminal buffer and vessel availability constrain monthly supply. |
| Transload / inventory | Origin × product/spec × lot × time, capacity, contamination/quality retention, working stock and losses. | `end = begin + accepted arrivals − shipments − loss` by conserved mass basis. Preserve custody and qualification. Count movements once across time-expanded legs. |

**FACT.** Vulcan's FY2025 report describes direct trucks, rail and water via yards, barges and Panamax-class
self-unloaders. Its example capacities are 4–5 truckloads/railcar, about 65 truckloads/barge and 2,500 truckloads/vessel.
These are producer examples for prior scale. Public Waybill and URCS provide activity/cost strata, with masked waybill
revenue where applicable. WCSC supplies waterborne commodity flows at published support. These sources support mode and region assumptions. Site-level carrier quotes and terminal slots require private terms
and operating records. E996–E997, E684–E685 and E799–E803.
[Vulcan FY2025 10-K, Item 1](https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm),
[STB Waybill Sample](https://www.stb.gov/reports-data/waybill/), [STB URCS](https://www.stb.gov/reports-data/uniform-rail-costing-system/),
[USACE WCSC commodity report](https://ndc.ops.usace.army.mil/wcsc/webpub/data/year/2024/region/1/location/398/report/fiveYearCargoReport.json).

**DESIGN.** Build directed multi-source Dijkstra with a virtual origin that seeds eligible gates at their stated net FOB
offsets. Shift all offsets by the same constant if needed for nonnegative edges and restore it in reported totals.
Use it only within a regime of common additive nonnegative leg weights. Gate-specific trip/tare differences, minimum
loads, lane-dependent payloads, return paths and time-varying queue/closures require separate state graphs or evaluated
origin–destination alternatives. One label per road vertex can discard the true economical lane. Use a documented stable
tie key and return tied/near-tied alternatives. Refuse unknown weights, never impute an edge as 1.0. Pruning for scale
must preserve a lower bound and let the allocator expand candidate sets on shortage. Track unserved and data-missing
separately. Report a delivered-cost catchment as a conditional reach map.

**DESIGN.** With firm demand and qualified sparse lanes, solve time-expanded balance for flows `x[i,j,p,t]` (st), stock
`I[j,p,t]` (st), campaign activity `h[k,t]` (plant-h), and unserved `u[j,p,t]` (st) by product/use/period. Fulfilled st + outside st +
unserved st = requested st in each cell. Source withdrawals respect opening available lot, B2 joint
`q[p,t] = Σ_k y[k,p] × h[k,t]` with yields in st/plant-h, permits/capacity/loader-hour budgets and already committed releases.
Stock, batch and mode constraints share resource rows across products and destinations. Hold an origin/product quality
balance at all mixing nodes. For cost accounting, a freight-out movement consumes real capacity even when its charge
is passed through. Reserve service class priorities lexicographically or with physically justified shortage penalties
and emit shortages explicitly. Own allocation can maximize incremental external contribution using contract
and price scenarios. Public allocation minimizes stated cost over draws.

The public capacity-constrained spatial equilibrium is an optional **conditional competitive benchmark**. If demand
segments have declared willingness-to-pay intervals, maximize piecewise-linear buyer surplus minus cost with a
bounded, available outside source and the same shared physical constraints. With price-taking convex assumptions this
gives a welfare-clearing comparison and resource scarcity marginals. Such marginals depend on the model and dual
selection. Under batch/integer costs, compare feasible scenarios and finite differences. Never infer a transactional
price or competitor strategy from a dual, a shortage penalty or street allocation.

| Solver posture | Admission rule |
|---|---|
| franken_networkx integer simplex | Use for pure signed-node-balance problems, with validated parallel arcs and finite cap/scale bookkeeping. Verify objective in checked wide integer math and reconstruct each flow balance. No solver-returned dual API in checked interface. |
| frankenscipy dense LP | First choice for FA-1 shared constraints if differential gate passes. Reuse as tiny independent-path comparison against exact oracle, and check residual and finite-difference shadow prices. |
| Mining PDLP | Prototype a sparse bridge with B1's approved consumption posture. Certified minimization bound is one side only. Independently produce, quantize if needed and re-check a feasible primal, then calculate the gap. Fall back to admitted small LP, feasible scenario with certified limits, or Unknown. |
| B4-owned | Eligibility, road rules/offset routing, time-expanded LP formulation, integer load rounding and validation, event queues, choice and uncertainty. Unit trains and appointments enter first as fixed schedule or small enumerated batches. Add an integer backend only after a reversible solver evaluation. |

### 6.5 Scale house, load-out and dispatch

**DESIGN.** Model an event chain of approach/staging → check-in/scale → bin or loader → outbound scale → travel →
receiver/unload → return. Sites configure simultaneous stages and tare policy. Capture arrival, start, end, equipment,
product, rejected loads, no-shows and closure events. Pair trip IDs with tickets without replacing raw measurements.
Compute stage service time, yard/cycle queue, on-time-in-full tons, P50/P90/P95 turnaround, detention and payer.
For each near-stationary shift `a = λ/μ` and `ρ = a/c`, `Wq = ErlangC(a,c)/(c μ − λ)` h when λ and μ
are in trucks/h and ρ < 1. Start with M/M/c as a diagnostic, M/G/c approximations when service dispersion is available
and arrivals roughly Poisson. When appointment bursts, multiple stages, breaks or blocks matter, replay a
discrete-event model with shift-varying arrivals, empirical service times and downstream blocking.

Dispatch baseline is FIFO/nearest-ready. Candidate slots cap accepted arrivals by bottleneck capacity, stock readiness,
contract priority and customer window. Allow unscheduled service, controlled buffers, late arrivals, cancellations,
downtime, and operating calendars. Hard guard: no pre-work queue hiding, overload, stock double booking, missed
mandatory windows or movement into an unstaffed gate. Compare cycle-time and cost for both carrier and quarry. Monetize only hours actually paid, displaced hire, verified contractual savings or credited extra contribution.
Budget detention by explicit carrier/counterparty terms. Add throughput value only if loader/haul capacity was binding
and distinct incremental qualified demand is fulfilled.

### 6.6 Competition-law boundary and enforcement anchors

**FACT.** Federal competition enforcement recognizes horizontal price fixing, bid rigging and market allocation.
The evidence supports modeling narrowly defined relevant markets and preserving independent decisions. The real-world
cases below are case-specific allegations, analyses and remedies at the cited procedural stage.

| Evidence re-checked | Design inference |
|---|---|
| **DOJ, Dallas (E785–E786, E1030–E1031).** TxDOT-qualified aggregate, shipped by road or into Dallas-area rail yards. [2014 filing](https://www.federalregister.gov/d/2014-15959). | Product/use qualification and feasible mode jointly shape the supply set. |
| **DOJ and Maryland, Bluegrass (E794, E1033).** Alleged DOT-qualified markets in and around Forsyth/north Fulton County, GA, and Washington County, MD. [2018 filing](https://www.justice.gov/atr/case-document/file/1057631/dl?inline=). | Keep agency qualifications and locality independent of statewide county counts. |
| **FTC, CRH/Ash Grove (E1040).** Final consent order separated Omaha/Council Bluffs S&G and Johnson County-area crushed limestone remedies. [FTC final order release](https://www.ftc.gov/news-events/news/press-releases/2018/08/ftc-approves-final-order-imposing-conditions-construction-company-crh-plc). | Keep product and geographic support specific to each case. |
| **DOJ/Tennessee, CRH/Standard (E1036).** 2026 complaint and proposed remedy concern TDOT-approved HMA in Shelby County and divestitures of Tuggle Road and Millington. [2026 filing](https://www.justice.gov/atr/media/1456756/dl). | Input tons and downstream mix/plant qualifications both matter. |
| **DOJ/California, Taiheiyo/CalPortland (E790, E1037–E1038).** 2026 proposed relief in San Diego County ready-mix includes three facilities to Holliday Rock. The filer describes wet mix handling and commonly ~30 min driving. Viable bids may reach ~60 min. [2026 filing](https://www.justice.gov/atr/media/1453206/dl?inline=). | Downstream service constraints can change the market boundary. No blanket road-minutes constant for stone. |
| **NJ AG, CRH/Arcosa (E1039).** Complaint and proposed consent concern NJDOT-approved HMA across five counties and divestiture of five plants. [2026 NJ AG release](https://www.njoag.gov/ag-davenport-takes-action-to-move-to-protect-taxpayers-and-preserve-competition-in-proposed-crh-arcosa-merger/). | Maintain downstream product × qualification × locality cases in assurance fixtures. |

**DESIGN.** Pricing input admission is own authorized commercial/operating data, independent public aggregate cost or
demand indices and provenance-screened public eligibility. Historical enforcement exhibits can stress the public
market shape. Official award tabulations can inform published procurement quantities and benchmark the public buyer
lane. Strip rival identifiers and granular price schedules before any join to the pricing feature store. Refuse
nonpublic rival price, quote/bid, customer/territory, future pricing, utilization, cost, volumes or capacity data,
even relayed by a customer/consultant or labelled anonymous if reconstructable. Also refuse real-time or rival-specific
public list price monitoring as an input to individualized advice, price matching and retaliation rules, mirroring or
signaling via price letters, bid rotation, responses to rival communication, territory/customer allocation and joint
quote/benchmark APIs sharing sensitive fields across firms. A broker, shared embedding or aggregated model is still an
information flow. Own fact provenance, purpose, scope, access rights and timestamp must survive feature compilation,
training, inference, exports and diagnostics. Logs disclose reason codes and record hashes without leaking values.

In a multi-desk gym, all collaborating desks belong to one operator. Outside supply and buy-side actions come from
sealed independent exogenous policies and stress scenarios with no real rival identity or trainable shared signaling
channel. Refuse multi-firm co-learning with repeated feedback through bids, prices, market punishment, private exchange
or shared objectives. Use synthetic adversarial attempts as rejection fixtures and compare independent frozen policies
against cloned worlds for benchmarking. Public analytics cannot call the own commercial pricing service across tenants.
Public twin surfaces report conditional feasibility and demand bands. All real shadow lanes remain read-only.

Store a versioned allowlist and test negative cases at ingestion, feature access, request, response, export and receipt.
A human-approved review may govern a real shadow process. A person cannot override the feature wall or a scope
refusal in the system. Carry vertical affiliation and downstream barriers into counterfactual capacity stress and
historical case replay. Keep a case-conditioned competitive screen from asserting a legal definition of a current
market or prescribing rival-directed actions. See the [DOJ Sherman Act enforcement manual](https://www.justice.gov/archives/jm/antitrust-resource-manual-1-attorney-generals-policy-statement),
[2023 Merger Guidelines, Guideline 3](https://www.justice.gov/atr/merger-guidelines/applying-merger-guidelines/guideline-3),
and [DOJ RealPage proposed settlement release](https://www.justice.gov/opa/pr/justice-department-requires-realpage-end-sharing-competitively-sensitive-information-and).

### 6.7 FA-1 worked economics

**DESIGN assumptions for a synthetic year.** Comparable USD and short-ton delivery basis throughout. Costs exclude taxes
and intervention capex. The simplified corridor is flat and both suppliers are eligible in the modeled use.

| Input | Assumed value |
|---|---|
| Quarry A feed and shipment | 2.00 Mst dry feed/yr, 90% saleable yield → 1.80 Mst/yr saleable, all shipped at baseline. 4,000 plant h/yr and 250 shipping days/yr. For this fixture dry and payable saleable mass coincide. |
| Demand affected | 1.20 Mst/yr incumbent shipment base eligible for the proposed price change and 0.60 Mst/yr unaffected. 1.08 Mst/yr on seller-arranged haul whose wait costs can change. These sets may overlap. |
| Corridor and list basis | Source A at road mi 0, B at road mi 50. A FOB $18/st, B FOB $20/st for the same grade/use. Both available and qualified in the catchment calculation. |
| Haul economics | 25 st per trip, 40 mi/h on both legs and empty return. Use $1.10/vehicle-mi variable distance cost plus $50/truck-h, and 0.50 h fixed cycle stop time including queue. No tolls, credits or minimum extra. |
| Marginal product economics | $10/st baseline avoidable production/selling cost for the repriced stream, yielding $8/st baseline contribution. At fixed feed, extra saleable st have $6/st extra finishing/load-out cost and $18/st net FOB, yielding $12/st before any disposal credit/bottleneck change. |

**FACT (scenario arithmetic).** At road mi 25, each vehicle travels 50 mi total and spends 1.75 h (1.25 h driving and 0.50 h stopped)
per trip. Distance costs $55 and time costs $87.50, for $142.50 per trip, or $5.70/st. Delivered price with haul passed through is
A $23.70/st, B $25.70/st. In this corridor a source with one-way distance `d` mi has haul
`$1.00/st + $0.188/(st × mi) × d`. Example haul is $3.82/st at 15 mi, $5.70/st at 25 mi and $8.52/st at 40 mi.

Equating `18 + 1 + 0.188x = 20 + 1 + 0.188(50 − x)` in USD/st puts the boundary 30.3191 mi from A. A’s $0.50/st increase moves
the boundary to 28.9894 mi, a 1.3298-mi contraction. Passing the full reduction of $1/3 per st in A's haul charge
moves the initial boundary to 31.2057 mi. Retaining the savings as producer contribution at an unchanged delivered
offer leaves the boundary unchanged. An ineligible source drops out. A full source pushes overflow to feasible
backfill or unmet demand. No uniform catchment radius is assumed.

| Intervention | Incremental contribution before implementation | Breakpoint and coupling |
|---|---|---|
| Saleable yield +1 percentage point (90% → 91%) | 2.00 Mst feed/yr × 0.01 × $12/st = **$240,000/yr** if all 20,000 extra st/yr sell. At 4,000 plant h/yr that is +5 saleable st/h and +$60/plant-h. | Use B2's constrained per-product st value and hours. With 10,000 st/yr incremental sales, gain ≤ $120,000/yr before costs of stock carry or disposal. Substitute the actual co-product that shrinks and re-run the constraint set if its marginal value is nonzero. |
| Price +$0.50/st on 1.20 Mst/yr | **$600,000/yr** if retention is complete. With loss fraction `l`, `Δ = 1,200,000 st/yr × [$0.50/st − $8.50/st × l]`. At 3% loss, contribution rises by $294,000/yr. At 10% loss, it falls by $420,000/yr. | Assumes lost volume has no replacement and saves $10/st. Break-even loss is 5.8824%. Price outranks fully sold yield if loss <3.5294%, and fully captured queue savings if loss <2.3529%. Reprice only legally available volumes and honor prior commitments, increments and rebates. |
| Wait −10 min per relevant trip | 1.08 Mst/yr ÷ 25 st/trip = 43,200 trips/yr. Saves 7,200 truck-h/yr × $50/h = **$360,000/yr**, or $8.3333/trip and $0.3333/st. | Divide time freed among paid detention avoided, hires displaced, service benefit or added sales. Identical hours cannot support multiple credits. At 50% capture contribution is $180,000/yr. With fixed haul price and no displaced capacity benefit, direct producer saving is $0/yr. |

Rank the individual changes in the same scenario before interaction: the full-retention/full-capture ranking is price
> queue > yield. At 3% volume loss and full queue capture it is queue > price > yield. At 10% loss and zero capture,
sold yield wins before intervention costs. In joint scenarios, re-solve contributions and demand with the changed
schedule, payload, mix and charge basis. More shipments consume slots, fewer repriced tons reduce haul savings,
and a lower haul charge can affect buyer response. Section 3.3 shows when the available ranges can support a
positive and robust choice.

### 6.8 Milestone bets, gates and kill criteria

**TARGET.** Freeze denominators, eligible opportunity set, scenario vintages, shared random seeds, tolerances and
strongest baseline on development data. Keep fixture answers and real outcome observations independent of fitting.

| Milestone and bet | Falsifier and gate arithmetic | Failure disposition |
|---|---|---|
| M0, qualification/routing and arithmetic | One wrong oracle comparison falsifies M0 feasibility. Run 24 fixed labelled fixtures, covering approval expiry/missing use, co-located origin, load posting and route detour, one-way/return constraint, double-booked lot, full yard and unknown metadata. Require 24/24 expected results. Before any operational-grade route/approval claim, target 0 false approvals in 299 independent eligible-to-check audit cases. The one-sided 95% binomial upper bound is `1 − 0.05^(1/299)` = 0.997%. Block by independent rule/route/date families. Correlated checks reduce effective sample size. | A false eligible lane disables certified route output for that regime. If coverage or independence is missing, mark research-only. |
| M0, allocator and solver admission | 12/12 tiny predeclared known-answer families, e.g. capacity, ties, signed balances, bounded cash, grade/co-product row, storage, batch, lost demand, cost scale, infeasible route, overflow and unbounded input. Exact integer flow and objective within declared settlement tick. Quantize actionable mass and re-check hard feasibility in original units. For minimization report `g = (U − L) / max(1 USD, abs(U), abs(L))` for independently feasible cost `U` and valid lower bound `L`. Target `g ≤ 10⁻⁴` for optimality-tier scenario use. At $1M this is at most a $100 gap when $1M is the denominator. Action rank also requires a gap smaller than the flip margin. | Keep the smaller admitted backend or give feasible bounds/Unknown. Action validity depends on the independent checks. |
| M0, independence wall | Freeze 16 boundary fixtures across the code paths in §6.6, including joined rival signal, a cross-tenant model, public named price following, bid rotation and hidden real rival identity. Require 16/16 correctly blocked or redacted, plus held-out local legitimate own-only requests that remain admitted. | One competitive feature path reaching pricing blocks promotion, regardless of score. |
| M1, dispatch and own quote forecast | For dispatch, check minute timestamps and payment incidents on blocked peak and shoulder periods, preregister a 10-min cycle-wait advantage (including off-gate wait) for the FA-1 trial configuration and target P90 cycle time no worse, on-time-in-full no more than 1 percentage point below baseline and zero missed mandatory commitments. For quote prediction, freeze an own historical-rate comparator, report Brier score on mature episodes, count all unresolved/censored opportunities and require a gain remaining positive under predeclared coverage sensitivity before claim promotion. | If shortened queue trades off total cycle or service, keep the FIFO/nearest-ready baseline. Keep own price response as an interval if outcomes are selectively missing or forecast gain is unsupported. |
| M1+, D decision value | On 30 independent, pre-registered blocks in a single confirmatory comparison, target ≥24/30 actionable and ≥20/30 material wins vs the frozen strongest admissible baseline. Count ties, abstentions and failed proposals in all 30. Define a material win up front as >$0.05 per eligible st plus remaining solver/measurement uncertainty, net of incremental cost and subject to constraints. For a one-sided sign test, `P(Bin(30, 0.50) ≥ 20) = 0.04937`. At an unconditional win probability of 0.75, `P(Bin(30, 0.75) ≥ 20) = 0.89427`, before the separate coverage gate and any multiplicity spend. Cluster by market-shipping-day for dispatch and independent buying/letting block for quotes. Use prospective controlled own comparison or justified overlap. Ordinary read-only shadow reports observed forecasts and feasibility without counterfactual lift. Use B3's alpha-spending if repeated. | Fewer actionable comparisons or wins retires the commercial rule as default. No causal field qualification from unsupported counterfactuals. |
| M2, public allocations and terminals | A regional prior belongs in FA-5 if on ≥8 forward-held state/metro quarters it beats the frozen seasonal baseline's volume WAPE by ≥10% relative and 80% prediction intervals cover ≥6/8 at that same measurement support. Use `WAPE = Σ abs(forecast − actual) / Σ actual` when total actual is positive. These are pilot thresholds. An adjusted metro/county-tonnage lane requires independent actual quantities. For the historical Dallas replay require no lost feasible rail yard solely due to road distance, no unqualified lane and an explicit capacity explanation for deficits. | Fall back to an uncalibrated public interval and documented conditional map. Do not promote metro or route share claims from state totals. |

Gate arithmetic in `deliverables/scripts/b4_known_answers.py` ran only the synthetic known-answer calculations in §3.
The 24/12/16 fixture suites and operational denominators are implementation or field gates. For repeated or multiple
looks the shown binomial rate applies to a single fixed test at α=0.05. Schedule B3's test-specific thresholds in advance.

| OPEN input | Milestone evidence | Default |
|---|---|---|
| Use approval resolution, local road postings and carrier gross/axle distributions | M0 authoritative state/local rules, accepted gate/lot records and manually corroborated fixtures | `QUALIFICATION_UNKNOWN` or `ROUTE_WEIGHT_UNKNOWN`. Exclude from firm eligible supply. |
| Hold and transit cost, legal and effective contract/transport rights | M1 authorized lane agreement, dispatch receipts and route verification | Scenario bounds and `HAUL_TERMS_UNKNOWN` for actionable quote. |
| Workable-day/arrival distributions, queue capture and co-product response | M1 own calendars, arrival/service and invoiced haul evidence, B2 yield and alternate uses | No assured waiting-time saving or incremental volume. `QUEUE_CAPTURE_UNKNOWN` / `INCREMENTAL_DEMAND_UNKNOWN`. |
| Price elasticity, winning-lost denominator, displacement, account terms/rights | M1+ authorized own logged opportunities, outcomes and independent variation | Widen decision bands, use own approved cost/service baseline, or `QUOTE_RESPONSE_INDETERMINATE`. |
| Through route and batch capacity, cross-border and rail/barge/ocean tariff and rates | M2 verified shipment/handling records and public aggregate flow bounds | Treat lane as conditional or unavailable. Firm terms and named shipper rates require verified evidence. |
| Regional demand/use, output-to-consumption bridge, downstream substitution | M2 vintages and validation at exact support | Do not publish point market shares, county consumption or current competitor FOB. Keep residual and unknown imports explicit. |

## 7 Flagship check and domain falsifier (b)

| Flagship | B4 service and specific first test |
|---|---|
| FA-1 · metro-fringe quarry | Qualify lot/use, project window and haul route, then derive catchment, compare yield, pricing and appointment actions with receipts. First test is §6.7 plus one source expiry and one capacity spill. |
| FA-2 · regional and rail-yard network | Balance rail batch dates, empty return and terminal stock with last-mile trucks and captive loads. Replay Dallas topology and a scheduled train late into the yard with shared load-out bottleneck. |
| FA-3 · S&G wash plant | Resolve grade/use by lot, hold outside the qualified supply set on failed gradation, couple rain/freeze, seasonal inventories, wash limits and delivery commitments. Compare against Minnesota's 3.69% Q1 S&G output clock at published support. |
| FA-4 · group and downstream | Model legal entity, internal opportunity cost and transfers through ready-mix/asphalt, outside revenue and remedy-case questions. Test consolidated invariance to a transfer markup and combined product/use/day caps. |
| FA-5 · metro twin | Show conditional reach, scenario deficits, terminal/import additions and held-out published aggregate lanes. Dallas and county-scale qualified cases test topology, no inference of actual current seller shares or private quotes. |

**Falsifier (b) does not fire in B4.** At least two decisive quantities have both a published quantitative model and
free validation or calibration data at a declared support. Other quantities lack a free series or a transferable fitted
model. The design treats both limitations as product-level claim restrictions.

| Decisive quantity | Published model / free observation | What remains unavailable |
|---|---|---|
| Legal gross / payload and conditional accessibility | FHWA bridge formula and public state tables are exact rule examples. Posting maps, TxDOT and WSDOT public approvals and case routes can validate sampled rule and eligibility outputs. | Complete local restrictions, configuration and dispatch-day tire/axle split need local evidence. |
| Regional quarter seasonality and construction activity | Published seasonal-naïve model (forecast the prior year's same quarter) and free multi-quarter USGS MIS with use/series caveats. Estimate the distributed-lag demand design against that baseline with Census permits/starts/spending and TxDOT pay items. E740, E872–E873 and E971. [Hyndman and Athanasopoulos, §5.2](https://otexts.com/fpp3/toolbox.html). | County × product × use purchases remain latent. USGS is producer sales/use and partly imputed. Public letting scope does not give site sales or ASP. |
| Route cost and flow | Standard routing and min-cost flow models, with public bridge/network/qualification data plus carrier expense, Waybill/WCSC and historical case geography at coarser support. | Site-to-customer haul tariffs, duty/availability and current mode-share by qualified route remain OPEN. |
| Queue time and detention | Published Erlang-C and queue approximations with clear assumptions. Public traffic/weather proxies support regimes. | No usable free site-level time-stamp, contract-payer and detention sample verified for FA-1. Model alone cannot claim a dispatch saving. |
| Own and rival elasticity, retention and annual letters | Published choice and endogeneity methods. Public ASP, production and procurement data supply macro context and time stamps. | No verified free quarry-specific alternatives, lost quotes, contract terms or unilateral variation with which to estimate decisive local causal slopes. No transferable published calibrated quote model verified. |
| Exposure to rail/water arrivals and transfer margin | Published network/stock balance and free case geometry plus public flow summaries. | Current lane-specific carrier cost/rights and line-by-line internal transfers remain OPEN. |

## 8 Plan-ready summary

- Bind material source, physical site, lot, gate, legal entity and customer project as separate typed identities.
- Store `ApprovalRevision` by authority × source × product/use × spec × effective interval, with lot/acceptance proof.
- Implement `market::{qualification,demand,allocation}`, `logistics::{routing,terminal}`, `dispatch` and `commercial`.
  B1 owns crate prefix and dependency graph. B2 owns yields. B3 owns sealing. B6 owns public entity/series joins.
  B7 owns real authority. B8 owns accounting.
- Register `WeightRuleRevision`, route and rate vintages, forecast series supports, contract/charge policies,
  product and approval crosswalks, source admissibility, baselines and decision evaluation cohorts.
- Use versioned `QuoteVersion`, `ContractVersion`, `CallOff`, `OutcomeEvent`, `TerminalNode`, `FeasibleLane`,
  `ShipmentPlan`, `FeasibilityReceipt` and `DecisionCard`. Represent missing and expired quote outcomes explicitly.
- Verbs: `eligibility`, `route`, `catchment`, `allocate`, `forecast_demand`, `replay_dispatch`,
  `compare_slots`, `quote_evaluate`, `compare_actions`, `register_forecast`.
- Own typed FOB-offset routing and validations. Consume integer simplex for pure networks, dense LP for small coupled
  cases, and consider sparse PDLP through the admitted bridge when independent feasible primal + certified bound close.
- Use end-use demand with vintage-correct letting, permits/starts/spending and workable-day scenarios.
  Keep production/shipments, consumption, installed bid and realized price claims separate by basis and support.
- Feed B2 lot-level stock and campaigns into capacity and marginal contribution. Model freight billing and carrier cost
  separately, plus rebate true-up, release quantities, transfer origin and carried costs.
- Public mode emits conditional price/capacity/catchment bands. Own mode works on authorized inputs and outputs with
  explicit flip margins. Estimate buyer response only within evidence support and use anonymous outside options in sealed worlds.
- Reject rival-sensitive inputs, tracking, sharing and multi-firm learning or coordination. Pricing is independently
  scoped per firm. No live dispatch or quote writes.
- M0: require 24/24 qualification/routing, 12/12 solver and 16/16 competitive-boundary fixtures. One false certification
  or prohibited data path blocks promotion. Sparse optimality requires a feasible checked primal and gap ≤ 10⁻⁴.
- M1: hold carrier time and total-cycle outcomes to the same clock. Qualify site advice only after the authority and
  coverage gates. Test D on frozen cohorts: ≥24/30 actionable and ≥20/30 material wins, with independent blocks.
- OPEN defaults: unknown qualification or weight → refuse certified fulfillment. Unknown terms/response → bounds
  or abstain. Unknown batch/rights → conditional lane. Unobserved local demand or shares → interval or Unknown.
- FA-1 known-answer ceilings: +1 pp saleable yield $240k/yr, +$0.50/st price $600k/yr, −10 min wait $360k/yr,
  in the synthetic fixture before respective sales, retention, capture and implementation adjustment.
