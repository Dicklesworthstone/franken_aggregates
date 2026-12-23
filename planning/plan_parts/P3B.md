## 19. Maintenance, wear, energy and mobile fleet

### 19.1 What it owns and decisions served

**DESIGN** The maintenance lead picks a liner-change window, the plant manager assigns a crew and spare set,
and the fleet lead decides whether to use a reserve loader, add a truck or change a pit-haul assignment.
Shift decisions use inspections, work orders, part lead times, equipment state, stock by qualified SKU and
firm shipments. Weekly scheduling uses forecast cover and outage scenarios. Capital replacement uses the
dated external cash comparison in §26. The site sees whether a failure would idle a line, strand already
qualified stock behind a failed loader, or cost little because the planned shipping window is covered.

**FACT** A Chalmers plant-dynamics thesis describes dynamic wear estimation, segmented conveyors and bins
with differing flow behavior (E642, 2015, Verification Ledger). FrankenSim's Archard kernel needs a
caller-supplied coefficient (E265, E362). These anchors support a model family and the need to measure its
inputs. **FACT** EIA's September 2026 U.S. industrial electricity average was 9.52¢/kWh (E827, E1047).
It supports a dated sensitivity. Site power planning uses the utility meter and tariff, including demand and
time-of-use charges where applicable. Mobile fuel uses the operator's off-road purchase and duty records,
with public on-highway diesel used as a named sensitivity (E1045–E1046, ADJ-X6-4).

**DESIGN** Evaluate maintenance in cash per service window and qualified dry st fulfilled. Relative to the
same baseline, distinguish parts and labor, equipment availability, shipped contribution, energy and any
external recovery cost. Avoid crediting a restored plant hour twice as both avoided downtime and added
sales. Separate loader and pit-truck duty from road carrier settlement (§20). P01 §2, R2 §6, IW-21.

### 19.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| T0 plant/fleet feasible sets (H-B2-D, ADJ-X5-1, ADJ-P-12) | SURVIVE | Bounded M1 schedules. |
| Wear and finer outage timing (H-B2-E, ADJ-X5-1/2/5) | DOWNGRADE | Targeted stress. |
| Outage value from a bottleneck dual (H-B2-D, B2 §6.5, ADJ-X5-4) | AMEND | Local screen, then replay. |
| Public hours or a transferable wear coefficient (H-B6-B, ADJ-X6-3/5, E362) | DOWNGRADE | Archetype stress only. |

### 19.3 Decisions

**ADR-MAINT-01 · Couple work windows to the joint slate.** Give work orders the same site/equipment/clock
support as §16's campaign. Cut unavailable equipment hours before choosing settings. Draw stock cover from
§17 by usable SKU, lot, expiration and release window. A maintenance action on a conveyor can remove
several recipes at once. Include mobile loader and internal truck availability when the stock is present
but cannot reach the crusher or the load-out slot. Schedule the remaining resources jointly. B2 §§6.1,
6.5, ADJ-P-12, ADJ-X5-1, IW-21.
*Why.* Decoupling maintenance from slates, stock cover and mobile loaders hides stranded stock and overstates
feasible plant runtime.

**ADR-MAINT-02 · Measure wear and bind it to settings.** A versioned condition card covers lithology,
abrasive exposure, feed size and moisture, CSS or aperture, speed and maintenance history. Begin with
bounded exposure increments and piecewise service windows. Fit a local survival or renewal response only
with matched events, censoring and documented inspections. Carry changed capacity, fines, shape bounds and
energy—including progressive CSS wear drift between hydraulic resets and screen-deck changeover downtime—
through a new slate revision and coupled `WorkWindow`. An Archard calculation can challenge a local fit in
the oracle lane, subject to §37 lift and rights checks. Physical consumption, condition and risk keep their
own units. B2 §6.2, X5 §3, E642, E362, IW-21.
*Why.* Unmeasured or generic wear rates miss CSS drift and deck-changeover downtime that shift yields, fines
and power draw.

**ADR-MAINT-03 · Meter a resource once at its boundary.** Match motor, auxiliary and pump integration windows
to fresh feed and saleable output. Mark inclusive submeter trees before aggregation. Track electrical energy
(kWh) separately from tariff peak-demand intervals (e.g. 15-min peak kW), time-of-use windows and ratchet
billing floors so staggered equipment starts and off-peak crushing are priceable on actual tariff rules.
Keep idle energy, loader and pit-truck fuel and service parts in the same operating cut with dedicated
subaccounts. Send observed usage and model cash deltas to §25 on separate bases. For recurring fleet
decisions, bind loaded and empty travel to pit, road grade and equipment duty, then expose queue, hands-on
workload, reliability and duty costs. An owned highway truck uses the §20 contract-cost branch after the
pit boundary. B2 §§6.2, 6.5, R2 fleet/reliability survey, ADJ-P-5.
*Why.* Boundary metering prevents double-counting inclusive submeters and keeps pit duty, tariff ratchets and
highway haulage on auditable cost bases.

**ADR-MAINT-04 · Schedule the chosen mode transitions.** Consume §16's mode automaton. Generate work windows
from the initial asset configuration and the transitions the solver chose, including a reset to a previous mode.
Bind permitted under-load changes, transition crew and equipment occupancy, startup disposition and minimum run
to the dated calendar in §22.4. Label each LP dual as relaxation or fixed admitted sequence.
ADJ-E1-06.
*Why:* Subtracting known outages leaves room for the optimizer to introduce unscheduled changeovers.

**ADR-PROC-01 · Carry procurement exposure through settlement.** Bind approved demand, supplier promises
and receipts to the same plan and cash horizon as customer commitments. Reuse the contract for spares, fuel,
purchased aggregate, hired crushing, transport capacity and services.
ADJ-E1-32.
*Why:* Supplier delays and deposits can constrain the operating plan and cash before the invoice arrives.

### 19.4 Types and interfaces

**DESIGN.** WP-14 houses bounded maintenance in `fquarry-plant::maint` at M1. WP-21 owns the M2 promotion
receipt. Persist asset and meter revisions, events, obligation references and work windows in the journal.
Computed views rank alternatives and derive exposure. Use the shared `Qty`, `TemporalStamp`,
`EvidenceCutId`, `Claim<T>` and `Money` contracts (§§8–9).

```rust
struct AssetConfiguration {
    asset: EquipmentId,
    site: SiteId,
    duty: EquipmentDuty,
    components: Vec<ComponentRevision>,
    meters: Vec<MeterBoundary>,
    crew_classes: Vec<CrewClass>,
    validity: TemporalStamp,
}

enum EquipmentDuty {
    Crusher, Conveyor, Screen, WashPump, PitTruck, PitLoader, LoadoutLoader,
}

struct ConditionRevision {
    asset: EquipmentId,
    configuration: RevisionId,
    observation_cut: EvidenceCutId,
    operating_hours: Claim<Hours>,
    fresh_dry_feed: Claim<DryShortTons>,
    abrasive_domain: Claim<MaterialDomain>,
    condition: Claim<ComponentCondition>,
    remaining_life: Claim<LifeInterval>,
    exposure_since_install: ExposureRef,
    supersedes: Option<RevisionId>,
}

enum AssetEvent {
    DutyStarted(DutyWindow),
    InspectionObserved(InspectionRef),
    Failed(OutageRef),
    PartFitted(PartIssueRef),
    WorkCompleted(WorkCompletionRef),
    ReturnedToService(ReleaseRef),
}

enum WorkKind { LinerChange, ScreenDeckChangeover, CssReset, PreventiveService, UnplannedRepair }
struct WorkWindow {
    work: WorkOrderId,
    asset: EquipmentId,
    kind: WorkKind,
    expected_condition_head: RevisionId,
    planned: TimeWindow,
    crew: CrewClass,
    parts: Vec<PartRequirement>,
    hard_holds: Vec<ObligationRef>,
    alternative_windows: Vec<TimeWindow>,
    transition: Option<ModeTransitionExecutionRef>, // §16 sequence and occupied resources
    activity: ObligationAssessmentRef,               // §23 dated activity and jurisdiction
    worker_eligibility: Vec<WorkerEligibilityRef>,
}

struct MeterWindow {
    meter: MeterId,
    asset: EquipmentId,
    window: TimeWindow,
    consumed: Claim<ResourceQty>,
    demand_intervals: Vec<DemandIntervalRef>,
    demand_statement_basis: Option<DemandChargeBasisRef>,
    denominator: MeterDenominator,
    tariff: Option<TariffRevisionId>,
    readings: Vec<ClaimId>,
}

enum MeterDenominator { Time, FreshDryFeed, DrySaleableOutput, EquipmentDuty }

struct MaintenanceImpact {
    common_cut: EvidenceCutId,
    campaign: CampaignPlanId,
    affected_slots: Vec<ResourceWindow>,
    lost_shipments: Vec<UseShortfall>,
    direct_cash: CashDelta,
    opportunity_cost: Claim<CashRange>,
    closing_condition: Vec<Claim<ComponentCondition>>,
    deferred_work: Vec<WorkOrderId>,
    evidence_needed: Vec<EvidenceRequest>,
}
```

The equipment clock keeps planned, available, operating, idle, queued, down and held time distinguishable.
Publish availability as available h / scheduled h, and utilization as operating h / available h on the same
window. A duty cycle records dig/load, travel loaded, dump, return empty, wait and refuel time. A fleet
constraint needs matching bucket/payload basis, loader service and operator/crew pool, shift breaks, road
status and buffer. A committed truck-hour belongs to one assignment at a time. Meter gaps, zero denominators
and changes in instrumentation are explicit evidence states. ADJ-X6-1/3, R2 fleet and reliability survey.

**DESIGN.** Work completion may consume parts and revise condition while the asset remains unavailable.
For repairs governed by 30 CFR §56.14105, resolve work and any narrowly scoped motion-required test
against the applicable §23 obligation case. Bind the return-to-service evidence to asset, work order
and condition revision. Recheck the current hold and release authority at the §33 commit. Only the
admitted return-to-service event restores productive hours to the campaign and dispatch. Prior snapshots
retain their own availability and outstanding duty states.
[30 CFR §56.14105](https://www.ecfr.gov/current/title-30/section-56.14105), accessed 2026-11-28.

The §23 workplace obligation case binds activity, workplace, operator, equipment, phase and dated jurisdiction.
Check it alongside mechanical availability and worker and contractor eligibility. An available crusher with
missing contractor training evidence contributes conditional cover and zero firm hours. A site or phase change
reopens applicability. E1 Clause 7, ADJ-E1-26.

**DESIGN · Procurement (M2).** `fquarry-plant::procurement` projects commitment and receipt events. §25 owns
posting and §26 owns financing. Admit spend, any capacity and the exclusive plan allocation at the §33 cut.

```rust
struct ProcurementCommitment {
    effect: DomainEffectKey,
    approved_demand: PurchaseRequestRef,
    supplier_offer: SupplierQuoteRef,
    supplier_risk_group: SupplierRiskGroupId,
    terms: PurchaseTermsRef,
    plan: PlanRef,
    requirement: ResourceRequirement, // item quantity, capacity window or service milestone
    expected_arrival: TimeWindow,
    external_cash_schedule: CashScheduleRef,
}
enum ProcurementEvent {
    Requested(PurchaseRequestRef), Quoted(SupplierQuoteRef), Committed(ProcurementCommitmentRef),
    SupplierConfirmed(SupplierConfirmationRef), DelayedOrFailed(SupplierExceptionRef),
    Arrived(ArrivalRef), Accepted(AcceptedSliceRef), QualityHeld(HoldRef), Released(HoldReleaseRef),
    Invoiced(InvoiceRef), Discrepancy(MatchDiscrepancyRef), Resolved(MatchResolutionRef),
    Cancelled(CancellationRef), Returned(ReturnRef), Settled(SettlementRef),
}
struct ProcurementMatch {
    commitment: ProcurementCommitmentRef,
    acceptance: Vec<AcceptedSliceRef>,
    invoice: InvoiceRef,
    discrepancy: Option<MatchDiscrepancyRef>,
    as_of: EvidenceCutId,
}
```

Record custody separately from accepted serviceable quantity. Track outstanding, held, accepted, issued and
returned slices. Three-way match commitment, acceptance and invoice on quantity, price and timing. Hold a
discrepant settlement slice for authorized resolution. Pass dated deposits, remaining payables, minimums,
cancellations and supported recoveries to §§25–26. A deposit discharges its cash obligation once. Availability
depends on actual acceptance and any required custody. A supplier exception invalidates stale availability and
reruns campaign and customer service on the next cut, updating cash under the same effect. Evaluate common
supplier and debtor shocks on one scenario path.

For plant power schedules, match each demand interval to the utility billing meter, effective tariff,
billing calendar and time-of-use band. Use demand magnitude and integration window on the tariff's own
basis. Retain measured interval peaks and prior billing periods separately. For a simple ratchet, evaluate
`billing_demand = max(current_eligible_peak, ratchet_fraction × prior_eligible_peak, tariff_minimum)`.
Support the lookback and peak basis with tariff evidence. Compute modeled demand cash as candidate minus
baseline over the affected bills, carrying changes to the lookback state. Missing interval or lookback
evidence keeps that charge unresolved. Do not sum peaks from submeters with different peak times.
[CoServ demand and billing basis](https://www.coserv.com/help/understanding-your-bill/)
(accessed 2026-11-28).

Screen a short outage in a fixed LP basis by `available h lost × marginal USD/h` with the valid perturbation
range. At degeneracy, show each feasible one-sided value. For stockout, SKU changes or a shift step, compare the
same demand and work windows by paired campaign replay. Count the difference in collected contribution and
resource cost with standby, expedited parts, deferred work and closing conditions. Use bounded probabilities
only on supported failure histories, including right-censored asset intervals. A work window whose schedule
violates a hard maintenance or safety hold cannot enter either branch. B2 §6.5, X5 §3.3, INV-P6.

### 19.5 Invariants and guards

- **INV-MAINT-1** Installation, wear, exposure and work due persist across clock and policy boundaries.
  Only a supported inspection or service event revises condition. One part issue and one downtime window
  per domain effect, including retry. §§13, 23, 32, PX-AGG-04, PX-AGG-13.
- **INV-MAINT-2** Establish ownership and time on every kWh, gallon, paid hour, duty hour and part issue.
  Compute intensities only using a matching current support and declared denominator.
- **INV-MAINT-3** Availability feeds joint slates and dispatch before a plan spends the resource. Cover
  uses eligible free stock after commitments. Keep permit, safety, crew, access and parts predicates hard.
- **G-MAINT-1** Outside demonstrated duty, rock, configuration or inspection support, show a bounded
  scenario or surface the missing evidence. Degraded evidence cannot advance a release decision.

- **INV-MAINT-4** Charge each chosen mode transition to its occupied calendars. Firm hours require mechanical
  availability, qualified workers and applicable workplace obligation evidence.
- **INV-PROC-1** Each commitment serves one plan at a cut. Reassign unspent capacity atomically. Only accepted,
  unencumbered slices supply work. Match payment, return and recovery to their own authorized transitions.
- **G-PROC-1** Hold unmatched settlement. Show gross commitment and dated cash while matching is open.

### 19.6 Refusals

| Code | Exit | Trigger | Next command |
|---|---:|---|---|
| FQUARRY-REF-430 | 4 | Condition, meter or basis gap | `fquarry maintenance inspect --asset ID --as-of TIME` |
| FQUARRY-REF-431 | 3 | Wear limit, bad window or no parts | `fquarry maintenance inspect --asset ID --as-of TIME` |
| FQUARRY-REF-441 | 4 | Acceptance or match unresolved | `fquarry procurement show --case ID --as-of TIME` |
| FQUARRY-REF-304 | 6 | Shared crew, bay or equipment slot exhausted (§33) | `fquarry plan check --ref ID` |
| FQUARRY-REF-305 | 7 | Safety lockout, MSHA or permit hold (§23/§33) | `fquarry obligation explain --case ID` |

Route stale heads through `FQUARRY-REF-302` (§33), and real action requests through `FQUARRY-REF-301` (§33).
Return affected work, asset and competing obligation refs without exposing a restricted source.

### 19.7 Verbs

```text
fquarry maintenance inspect --asset ID --as-of TIME --json
fquarry maintenance plan --site ID --window FROM..TO --compare WORK --explain --json
fquarry maintenance energy --site ID --window FROM..TO --basis fresh-dry-feed|dry-saleable --json
fquarry maintenance fleet --site ID --shift ID --compare ASSIGNMENT --json
fquarry maintenance schedule --proposal ID --expect-head DIGEST --mandate ID --json
fquarry procurement show --case ID --as-of TIME --json
fquarry procurement reserve --commitment ID --expect-head DIGEST --mandate ID --json
```

The `FMT-ENV-1` envelope uses the §§9.4 and 12.4 decimal-string codec for exact `Money`, `Qty` and `ExactRatio`
components. It includes asset revision, meter boundaries, stock-cover cut, the active constraints,
candidate windows and cash interval. `next_actions` requests a meter interval, inspection, part receipt or matched
scale cut. Sim alone can schedule an admitted modeled work effect under the company cell. Replay projects
the committed journal. Shadow compares authorized tenant work histories and keeps any draft private.
Reality returns permitted public sensitivity and archetype comparisons. See §§12–13, 33–34.
The procurement view shows accepted and held slices, next due cash and the blocking match. The reserve verb
encumbers an admitted modeled commitment in Sim. Shadow reviews authorized own records, Replay preserves receipt
and commitment cuts, and Reality renders permitted scenarios.

### 19.8 Gates and kills

**TARGET · GATE-MAINT-01 (M1 exit, WP-14 / BD-033).** Require independent `GateVerdict::Pass` at the declared
fixture cut (§§45.1, 45.3, ADJ-R1-2/3).
On failure, `date moves (KILL-MAINT-PROMOTE holds the failed asset and work scope)`.
Require exact time/cash accounting on declared fixed-point bases, mass conservation at each event and zero
invalid admissions. Run the normal Sim entry point after restart and exact retry.

| Control | Independent expected result |
|---|---|
| Meter and fresh feed (B2 §6.5) | 9,600 kWh / 4,000 dry st = 2.40 kWh/dry st fresh feed. |
| Meter and saleable output (same day) | 9,600 kWh / 3,800 dry st = 2.5263 kWh/dry st saleable. |
| Usage cash (assumed per site-day) | 9,600 × $0.10 + 600 L × $1/L + 0.04 sets × $20,000/set = $2,360/day. |
| Stock cover, 200 dry st due and zero production | Cover 200 or 50 dry st leaves 0 or 150 dry st short. |
| Shared fleet, one shift | Refuse 5 h + 5 h exclusive work against one loader's 8 h. |
| Service retry, one installation | Two submissions leave one installed/consumed part set and one outage. |
| Monthly demand (assumed $15/kW-month) | With no ratchet floor, 800 kW bills $12,000 and 500 kW bills $7,500. |
| Following month at 500 kW with an 80% ratchet | A prior 800 kW peak bills 640 kW ($9,600) for that month. |

Re-run meter controls with a missing meter interval and a repeated inclusive submeter. Refuse complete usage
or a certified rate in both cases. Replay the stock-cover control with a qualification hold on the 200 dry st.
No offered load may spend held stock. The independent ledger verifies recorded decline in condition even when
the season ends before any failure. Verify that a safety hold returns FQUARRY-REF-305 / 7, shared-slot
contention returns FQUARRY-REF-304 / 6 and an invalid asset work window returns FQUARRY-REF-431 / 3.
Measure lost running time on one screen-deck changeover and carry the new condition/slate revision
after a supported CSS reset. Complete a repair with its safety hold still open and retry after restart.
Require exactly one consumed part set, zero productive hours under the hold, and exactly one approved
return when the new scoped release arrives. Include a permitted test window with zero production credit.
Assert the applicable registered PX conditions under §32.
Run KA-AGG-17 through the chosen changeover work windows and §22.4 calendar validator. Withhold all productive
credit on an otherwise available asset when contractor eligibility is missing. Scoped §23 evidence, qualified
workers and an admitted service release restore the supported window.

**TARGET · GATE-MAINT-02 (M2 capability, WP-21 / BD-045).** Require independent `GateVerdict::Pass` for promotion.
The capability fallback is `KILL-MAINT-PROMOTE` (§45.3). Freeze matched windows across whole liner lives, shifts
and abrasive domains. Compare the same feasible maintenance alternatives under T0 and a richer local card on
held-out histories with registered observation and compute budgets. A promotion requires a supported loss
or feasibility flip, `min(score_new − score_T0) > 0` for the registered consequential fixture, and zero hard
guard failures. For a field claim, report the held-out denominator, censoring and the supported decision set.
A synthetic stress witness qualifies that stress only. Automatic fidelity promotion waits on §16's bound
operator and registered miss gate, with ≤1 miss in 100 per archetype or a registered e-process (ADJ-X5-2).
For two independent archetypes the fixed gate probability is
`[(1−p)^100 + 100p(1−p)^99]^2` at miss rate `p`: about .828 at .005 and .0014 at .05.
Include per-plant-day CPU and the observed load factor. Target T2 only on single-site Dispatch/Campaign
stress and bounded Shadow replay. B2 §6.6, ADJ-X1-6, ADJ-X5-1/2/5.

**KILL-MAINT-PROMOTE** Hold the failed asset and work scope pending an independent rerun of the M1 exit.
If the M2 `GATE-MAINT-02` capability loses the witnessed flip or exceeds its budget, retain independently
proved T0 availability and cover with existing hard holds. Keep unresolved windows range-valued and preserve
the failed verdict (§§45.1, 45.3, ADJ-R1-2/3).

**TARGET · GATE-PROC-01 (M2 capability, WP-33 / BD-045).** Require independent `GateVerdict::Pass` on KA-AGG-25
across procurement,
maintenance, dispatch and §§25–26 cash. Retry each event without duplicating the part issue or cash event.
Fallback is uncommitted procurement scenarios and evidenced on-hand parts.

**KA-AGG-25 (synthetic site shift and dated USD cash).** A $100 part with $40 prepaid supplies zero parts before
acceptance, with $60 still scheduled. Supplier failure with a $10 cancellation deduction yields a $30 refund
when collected. The missing part idles 2 h × 100 dry st/h = 200 dry st and removes 200 dry st from service.
A $140 part available locally before the shift restores $200 at $1/dry st contribution: $60 incremental versus
the failed-supplier path and $50 from the pre-commitment cut after the $10 deduction. One accepted part supplies
one issue; a competing plan gets zero. One arrived unit on hold plus one nonarrival supplies zero until the hold
clears. An invoice for two against one accepted unit holds the unmatched unit. At $50 opening cash and a $60
receipt tomorrow, a $60 payable today creates a $10 funding gap. A payable after receipt leaves $50 cash.

### 19.9 OPEN

| ID | Owner | Deadline | Fail-closed default |
|---|---|---|---|
| OPEN-MAINT-1 | Plant reliability lead | M2 | Bounded archetypes until matched events arrive. |
| OPEN-MAINT-2 | Fleet and controller leads | M2 | Site savings require meter, duty and tariff evidence. |

### 19.10 What it does not claim

The supported outputs are modeled schedules, matched-window observations and conditional loss estimates.
Wear life, legal work release and equipment safety require site evidence and the designated operator.
A surviving energy or fleet scenario carries its own cost boundary and never inherits a site's actual
power or fuel bill.

## 20. Load-out, scale house, dispatch and haul

### 20.1 What it owns and decisions served

**DESIGN** At the dispatch cut, the scale-house operator admits a truck, the loader assigns the ready lot,
and the dispatcher sequences firm releases against staffed slots and receiver windows. The fleet or
carrier desk decides which truck can run the round trip and who pays for the wait. Inputs are actual
check-ins, appointment and walk-up demand, stock/quality holds, tare and axle evidence, road and gate
restrictions, travel times, service calendars and carrier terms. Attribute service, capacity and cash
separately to the quarry, carrier and customer. B4 §§6.4–6.5, R2, R7, IW-10.

**FACT** ATRI's 2025 motor-carrier sample reports $2.336/vehicle-mi inclusive and $1.854/vehicle-mi ex fuel
(E675–E676, Verification Ledger). **DERIVATION** At an assumed 25 payable st and equal outbound/empty
return miles, the inclusive rate gives `2 × $2.336 / 25 = $0.187/st per one-way mi`, before excluded
lane charges. This is a 2025 survey sensitivity, with vocational quarry terms separately evidenced.
The FA-1 decision metric is load-cycle minutes and offered load served (ADJ-X3-6). Paid hours and realized
cash are secondary outcomes under a registered contract and payer basis.

### 20.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Nearest qualified delivered cost (H-B4-A, ADJ-X4-1) | DOWNGRADE | Fixed-price baseline after legal checks. |
| Own-side routing and dispatch (H-B4-D1, ADJ-X4-1/3) | SURVIVE | Verify legal path and paired service. |
| Isolated command authorization (H-B7-A, X8 §2, ADJ-X8-1/2) | KILL | Admit complete resource delta in §33. |
| Stationary queue for dispatch (H-B4-D1, B4 §6.5, X4 §2.4) | AMEND | Sizing check, whole-cohort event replay. |

### 20.3 Decisions

**ADR-DISP-01 · Track the trip from first required staging.** Record approach or required remote staging,
check-in/tare, load, gross, any overweight/underweight trim-back and re-weigh loop, release, road, jobsite
wait/unload and empty return. Allow configured sites to reuse a tare under a versioned policy with vehicle and
age conditions. Preserve raw readings and links to reissues. Log attempted, refused and abandoned loads with
their eligibility, cohort (`CustomerFob`, `ProducerArranged`, `InternalAffiliate`) and reason on the original
offered cohort. *Why:* a trip clock that starts at the scale hides tail waits shifted to the road, gate
or FOB customers and erases service failures. B4 §6.5, ADJ-X3-6, ADJ-X8-5, PX-AGG-08.

**ADR-DISP-02 · Reserve once against one site/company cut.** Admission checks the coupled lot, stock, slot,
route and downstream hold for a given firm release. Use the `DomainEffectKey`, per-transition
`EffectTransitionKey` (for distinct authorized partial trips or ticket revisions), expected head and
same-clock batch of §33. Reservation encumbers a portion of a lot. Each authorized shipment converts only its
accepted net mass from the encumbrance to custody outflow, leaving any remaining residual explicitly open until
fulfilled or released. Settlement consumes the accepted delivery evidence with no additional mass debit. The
reservation version and its expiry prevent two desks from selling the same last truckload. ADJ-X8-1/2,
ADJ-P-4/5, INV-P9.

**ADR-HAUL-01 · Read legal payload by vehicle and segment.** Evaluate axle spacing and weights, all required
consecutive groups (from adjacent inter-axle spacings), axle kinds (steer, fixed, steerable lift/tag),
manufacturer GVWR/GAWR, tire ratings and applicable tire-width limits, weight and body-volume bounds,
route direction, bridge and seasonal postings, turn and gate access, date/time and permit scope. Use the
deployed axle configuration and check the empty return independently. Qualify the material for its actual
use and window (§18). Use §10's compiled geography contract and preserve §30's physical, legal, eligible
and operable assessments. A candidate nearest gate can fail any check. ADJ-X1-7, ADJ-X4-1, INV-TWIN-6,
IW-07, IW-10.
*Why.* A gross-weight or distance screen alone can clear overweight axle groups, posted bridges or unqualified lots.

**ADR-HAUL-02 · Price actual cycles on the contract basis.** Use the vehicle and lane-specific loaded and
empty mile rates, cycle/idle hours, detention resets, tolls and load minima where charged. A bundled rate
includes its named components, with separately billed charges added once. Assign fuel index, deadband,
cap and reset vintage to the clause. A time saving is a physical result. It enters producer cash only
through an evidenced paid-hour reduction, genuine incremental fulfilled order, displaced hire or rate
change. Keep customer outlay, own cash and carrier effects visible with their own payer basis. B4 §§6.2,
6.4–6.5, P01 §2, ADJ-X4-4/6.
*Why.* An assumed hourly value overstates producer cash when quicker trips leave the carrier payment and service
unchanged.

**ADR-HAUL-03 · Check the driver over the whole tour.** Bind dated carrier applicability, opening duty and
qualification, vehicle and load, itinerary, return and actual schedule in one tour certificate.
ADJ-E1-25, E1 Clause 7.
*Why:* Queue time or the empty return can exhaust driver duty even when the delivered load is legal.

**ADR-DISP-03 · Distinguish immediate stock from future capacity.** Spend physical free balance and the §17
`ReclaimableInventoryView` on the same cut. Carry §18's `ProductionCapabilityCertificate`, `ConditionalPromise`
and §18's `LotReleaseCertificate` under one business-effect identity. Incoming batches use the same conditional
ATP interface with their own receipt and acceptance evidence (§22).
ADJ-E1-07/08.
*Why:* Buried stock and output awaiting an assay both need an explicit path to firm supply.

### 20.4 Types and interfaces

**DESIGN.** Use `fquarry-market::dispatch` and `routing`. §17 remains custody authority and §18 is the only
qualification owner. Persist the rule/vehicle revisions, capacity cuts, immutable scale observations and
releases, reservation and event chains, and certificate inputs. The single physical/accounting hand-off is
§17's `CustodyTransferEvent` with `effect_key`, `transition_key: EffectTransitionKey` (§§17.4, 33.5),
as-weighed wet st, moisture claim, reconciled dry st, lot and origin entity, stripping phase, and normal and
actual capacity hours. The `dispatch fulfill` path derives the transition key from the §33 effect and custody
phase and the authoritative ticket event and revision. Use the durable movement event for an unweighed leg
where permitted (§17.5). Carry the same key in the emitted event and the `TripTrace` movement reference.
Keep qualification types in `fquarry-core::contract` and consult `fquarry-materials` for the decision.
`ConditionalPromise`, `FutureSupplyBasis` and `AssayRequirement` below are among them: §20.4 specifies them,
BD-027 lands them in `fquarry-core::contract` and BD-035 consumes them (§18.3).
ADJ-X5-7. Sketches omit wire metadata (§13).

```rust
enum AxleKind { Steer, FixedDriveOrTrailer, LiftPusherOrTag { steerable: bool } }
struct TruckConfig {
    truck: VehicleId,
    revision: RevisionId,
    tare: Claim<Pounds>,
    axle_spacings_ft: Vec<ExactRatio>, // N-1 adjacent center-to-center spans; L_{i,j} = sum_{k=i}^{j-1}
    axle_kinds: Vec<AxleKind>,         // length N, aligned with axle and tire load evidence
    deployed_axles: Claim<AxleLayout>,
    axle_load_model: Claim<AxleDistribution>,
    gvwr_lb: Claim<Pounds>,
    gawr_lb: Vec<Claim<Pounds>>,
    tire_ratings: Vec<Pounds>,
    tire_widths_in: Vec<ExactRatio>,   // supports state lb/inch-of-tire-width caps
    volume_limit: Claim<CubicYards>,
    body: EquipmentClass,
    access_rights: Vec<PermitRef>,
}

struct WeightRuleRevision {
    jurisdiction: JurisdictionId,
    road_class: RoadClass,
    scoped_segments: Vec<SegmentId>,
    applicable_layout: AxleLayout,
    conditions: RulePredicates,
    seasonal_posting: Option<SeasonalWeightOverride>, // spring-thaw / frost-law percentage or axle caps
    authority: Citation,
    time: TemporalStamp,
}

struct RoadRouteAssessment {
    loaded_path: PathRef,
    empty_return: PathRef,
    itinerary: DatedTraversalWitnessRef, // fquarry-core::contract (§30.4): dated legs and handoffs
    lot_qualification: Option<QualificationReceiptRef>,
    as_weighed_limit: Claim<Pounds>,
    payable_capacity: Claim<Qty>,
    dry_capacity: Claim<DryShortTons>,
    bottleneck: Option<RouteRestrictionRef>,
    assessment_refs: ReachAssessmentRefs, // scoped FMT-GEO-1 lane certificates matched to exact operands (§10.4)
    time_and_cost: Claim<CycleRange>,
}

struct DispatchReservation {
    effect: DomainEffectKey,
    release: ReleaseId,
    lot: LotId,
    available_before: StockCutId,
    load_slot: SlotId,
    route: RouteAssessmentId,
    tour: TourCertificateRef,
    reclaim: ReclaimWitnessRef,
    lot_release: LotReleaseCertificateRef,
    converted_promise: Option<ConditionalPromiseRef>,
    reserved: MassBasisPair,
    expires: AggTime,
}

enum AvailableToPromise {
    Immediate { reclaim: ReclaimWitnessRef, lot_release: LotReleaseCertificateRef },
    Conditional(ConditionalPromiseRef),
    Unavailable(ShortageRef),
}
enum FutureSupplyBasis {
    Manufactured { capability: ProductionCapabilityCertificateRef, sequence: FeasibleScheduleRef },
    InTransit(BatchRevisionRef),
}
enum AssayRequirement { Required(DurationWindow), NotRequired(UseRuleWitnessRef) }
struct ConditionalPromise {
    effect: DomainEffectKey,
    capacity: CapacityEncumbranceRef,
    supply: FutureSupplyBasis,
    use_spec: ProductUseId,
    quantity: MassBasisPair,
    service_window: TimeWindow,
    assay: AssayRequirement,
    acceptance_lead: DurationWindow,
    expires: AggTime,
    fallback: FeasibleFallbackRef,
    cut: EvidenceCutId,
}
enum DutyStatus { Driving, OnDutyNotDriving, OffDuty, SleeperBerth }
struct DutyEvent {
    driver: DriverToken,
    status: DutyStatus,
    interval: TimeWindow,
    evidence: DutyEvidenceRef,
}
struct DriverDutyState {
    driver: DriverToken,
    history: Vec<DutyEvent>, // applicable lookback includes observed prior carriers and assignments
    reporting_location: GateId,
    opening_cut: EvidenceCutId,
    completeness: DutyCoverage,
}
struct DriverQualificationRevision {
    driver: DriverToken,
    qualification: QualificationScopeRef, // license, class, endorsements, restrictions and fitness
    validity: TemporalStamp,
}
struct CarrierRuleApplicability {
    carrier: CarrierId,
    jurisdiction: JurisdictionId,
    operation: CarrierOperationClass,
    rule_edition: DutyRulePackRef,
    exceptions: Vec<DatedExceptionWitnessRef>,
    validity: TemporalStamp,
}
struct CrewVehicleAssignment {
    driver: DriverToken,
    vehicle: EquipmentRevisionId,
    interval: TimeWindow,
    carrier: CarrierId,
}
struct TourCertificate {
    effect: DomainEffectKey,
    assignment: CrewVehicleAssignment,
    opening_duty: DriverDutyState,
    qualification: DriverQualificationRevision,
    applicability: CarrierRuleApplicability,
    load: MassBasisPair,
    route: RouteAssessmentId, // both directions and dated traversal witnesses
    schedule: TourScheduleRef, // observed prefix and bounded remaining stages
    known_at: EvidenceCutId,
}

struct DispatchEvaluationReceipt {
    estimand: EstimandAdmissionRef, // §24.4 owns the shared contract
    design: EvaluationDesign,      // §24.4: Sim contrast, concordance or the admitted field designs
    offered_roster: ExpectedRosterId,
    design_basis: EvaluationEvidence, // §24.4; its variant equals `design` (INV-STUDY-2)
    achieved_information: AchievedInformationRef,
    scope: EvidenceSupportRef,
}

struct ScaleObservation {
    trip: TripId,
    device: ScaleId,
    reading: Claim<Pounds>,
    weighing: WeighKind,
    ticket: TicketRevisionId,
    supersedes: Option<TicketRevisionId>,
}

enum TripStage {
    Offered, Staging, CheckIn, Tare, Load, Gross, TrimBack, Reweigh, Release,
    Outbound, Receive, Unload, Return, Closed,
}
enum DispatchCohort { CustomerFob, ProducerArranged, InternalAffiliate }

struct TripTrace {
    trip: TripId,
    offered: OfferedLoadId,
    cohort: DispatchCohort,
    reservation: ReservationId,
    stage_events: Vec<StageEventRef>,
    raw_tickets: Vec<TicketRevisionId>,
    tour_checks: Vec<TourCertificateRef>,
    custody_transitions: Vec<(MovementId, EffectTransitionKey)>,
    proof_of_delivery: Option<DeliveryRef>,
    disposition: DeliveryDisposition,
}

struct HaulSettlementBasis {
    carrier: CarrierRelationship,
    freight_role: FreightRole,
    rate: HaulRateRevisionId,
    payer: PartyId,
    terms: HaulTermsRef,
    detention: Vec<ChargeClock>,
}
```

Retain deterministic Dijkstra with ties when costs are nonnegative and additive on a fixed feasible graph.
For time- or turn-dependent routes, preserve the incoming edge and travel/arrival interval in the state
or enumerate a bounded set of itineraries. Check loaded and empty traversal, gate and transfer windows
against their own dated §30 witnesses. A window that straddles a restriction stays conditional until
the traversal is bounded to a lawful interval. Use §18's exact lot, project/use, spec and cut receipt
where the action needs qualified flow. Bind departure window, load and deployment revision, direction,
destination use and witness cuts into the route cache. Before issuing a firm assessment, verify every required
predicate in `RoadRouteAssessment::assessment_refs` against §10.4 `FMT-GEO-1` `ScopedLaneCertificate` evidence. Match
the directed path revision, loaded and empty vehicle revisions, product/use, approval and any required lot
qualification, applicability window, world and evidence cut (`INV-GEO-3`). `UnknownUnchecked` or a well-formed
certificate for different operands leaves the predicate unproved (`FQUARRY-REF-206`, exit 4). A broken witness
or invalid scope binding fails verification (`FQUARRY-REF-207`, exit 8). Conditions changing at admission
require recheck under §§23 and 33. A proved feasible path may survive an unresolved cheaper candidate. Give a
least-cost claim only with compatible bounds on omitted candidates. B4 §6.4, INV-TWIN-6, G-TWIN-3.

Replay driver, vehicle and carrier assignment through staging, waits, trim/reweigh, unload, empty return and
release at the reporting location. Match daily driving, elapsed window, breaks and rolling duty to the rule.
Derive duty categories from evidence. Changing vehicles retains the driver's history. Changing drivers requires
a new qualified opening state and atomic assignment. Check forecast intervals at commitment, then replay elapsed
duty and test the remaining schedule at release. A later observed breach stays in the trace. Tokenize driver
identity in permitted projections. Missing contractor history or applicability yields conditional service only.

**FACT · Rule reference for the fixture.** The 49 CFR 395.1(e)(1) branch conditions its recordkeeping exception
on the reporting location, a 150-air-mile radius, return and release within 14 consecutive hours for the
fixture driver, and required rest and employer records. The 11-hour driving limit still applies to the covered
property-carrying case. Freeze the applicable 49 CFR part 395 edition and scoped intrastate rules at pack
admission. Other branches require their own dated applicability and exception evidence.
[49 CFR part 395](https://www.govinfo.gov/app/details/CFR-2025-title49-vol5/CFR-2025-title49-vol5-part395)
(2025 annual edition, accessed 2026-11-28; `planning/review/EXT1_deep_review.md:516@a597fdf`).

Bind immediate ATP to the exact pile revision, live layers, faces, access path, loader rates, holds, rehandle
destinations and time in the `ReclaimableInventoryView`. Charge rehandle against the same loader and receiving
headroom as production and load-out. T0 uses conservative supported access fractions. A reclaimed mixture
requires its own ancestry and §18 eligibility. Report physical on-hand, accessible and qualified cuts separately.

For future production, encumber the identified campaign capacity under the promise's `DomainEffectKey`.
Bind sequence, assay and project-acceptance lead times, use, mass, expiry and feasible fallback. Concurrent
promises debit the same plant, loader and lab capacity. Pending assay or acceptance leaves zero firm ATP for
that promise. On passing dated evidence for the actual lot and use, atomically convert the encumbrance into a
physical reservation under the same key. Record a delay, failure or expiry and use the recorded fallback only
with current evidence and authority. Preserve the original promise, with one debit through conversion and retry.

**FACT and fixture boundary.** The ordinary federal Interstate limits are 20,000 lb for a single axle,
34,000 lb for a tandem and 80,000 lb overall, with bridge group limits and exceptions. For table parity,
round raw `500 × (LN/(N−1) + 12N + 36)` to the nearest 500 lb with exact ties rounded down.
For 3 axles spanning 9 ft, 42,750 lb rounds down to 42,500 lb. For 4 axles spanning 20 ft,
55,333⅓ lb rounds up to 55,500 lb. For 4 axles spanning 36 ft the raw limit is 66,000 lb.
Two consecutive qualifying tandems can each carry 34,000 lb at a span of at least 36 ft
under 23 CFR 658.17(e). Check all other axle groups and applicable restrictions independently.
E680–E681, E811, ADJ-X4-1, ADJ-R1-1.
[FHWA Bridge Formula Weights](https://ops.fhwa.dot.gov/freight/publications/brdg_frm_wghts/)
and [23 CFR 658.17](https://www.ecfr.gov/current/title-23/section-658.17), accessed 2026-11-28.

Use dated state and grandfather rows with source authority, geometry, vehicle class, effective dates and
conditions. A restricted highway permit for nondivisible cargo cannot stand in for a load of bulk stone.
An assumed 80,000 lb allowable gross and 30,000 lb tare imply `50,000 / 2,000 = 25` wet st maximum before
stricter axle, tire-width, GVWR or cube-out limits. Binding wet payload is
`min((max_legal_gross_lb − tare_lb) / 2,000, volume_limit_cy × loose_wet_bulk_density)`. For example, with
6% moisture on a wet basis, a weight-limited 25.00 wet st load carries 23.50 dry st and 1.50 st of water;
a 16-yd³ dump body hauling 1.35 st/yd³ washed coarse stone cubes out at `16 × 1.35 = 21.60` wet st
(`20.304` dry st, `−13.60%` fewer dry tons per trip). Convert dry demand to integer loads using the binding
wet/dry pair, with rounding and remainder explicit. ADJ-X4-1, X4 §2.2, INV-P9. Actual payload waits for
supported axle/tare, loose density and site acceptance. Derive the gross ceiling for the proposed load
distribution and applicable segments from all binding predicates. Hold if the tare itself breaches a cap.
A legal gross reading alone supplies no axle-group evidence.

A trim-back or top-up after an exception reuses the original offered load and reservation. Keep every
reading and adjustment linked and count the elapsed time. Preserve the source lot through the correction.
Only the accepted net quantity converts the reservation to custody, once, with unused mass accounted for
in the lot or an evidenced sink. Release requires fresh weighing and renewed eligibility/admission.

A queue replay takes the exogenous arrivals, service clocks, lot readiness and downstream calendar.
Keep dispatcher information limited to the same predecision history. Under stationary independent
Poisson arrivals and exponential service, use `ρ = λ/(cμ)` and `ErlangC/(cμ−λ)` h for `ρ < 1` as a diagnostic.
Burst arrivals, blocked stages, staffing breaks and correlated service use event replay. Print all stages,
P50/P90/P95 and their denominators, offered and on-time-in-full quantities, unserved and abandoned dispositions,
and both yard turnaround and full round trip. Register the same observable service milestone and follow-up
duration `H` from first required staging for both policies. On the original offered roster, use restricted
time to service `min(T,H)` in minutes, with value `H` for known unserved or abandoned loads. An unobserved
outcome contributes a supported interval up to `H`. Qualify an improvement only on the supported bound.
Score service and tail outcomes separately. B4 §6.5, X4 §2.4, §32.

### 20.5 Invariants and guards

- **INV-DISP-1** Gross, tare and net share equipment, event and ticket-lifecycle evidence. A reissue keeps
  the predecessor and applies one delta through §17. Quality holds block release and preserve raw observations.
- **INV-DISP-2** Timed reservations, fulfilled custody and invoiced settlement have distinct state. Reserving
  and fulfilling the same 60 dry st encumbers then spends 60 dry st total. Each authorized partial atomically
  converts its own share of the residual under a distinct `EffectTransitionKey` on the common `DomainEffectKey`.
  A ticket correction binds its predecessor and applies only the net delta under its authorized revision. An
  exact retry returns the committed receipt even under a fresh occurrence ID. Changed payload under the same
  transition key conflicts (`FQUARRY-REF-306`, §§13.4, 17.5, 33.5). Earmarks and capacity share the §33 head.
- **INV-DISP-3** Score the offered cohort from first required wait. A deferred, rejected, diverted or
  abandoned load remains in the offered denominator. Freeze `DispatchCohort` before scheduling. Classify
  affiliates first, then external customer pickup and producer-arranged hauling. Keep payer and title
  separately evidenced, and unresolved assignments visible in the total and their own stratum. Report late,
  short, trim-back and unobserved outcomes by cohort.
- **INV-HAUL-1** Every firm movement has a legal payload and eligible lot over the entire usable round trip,
  with the required slot and right. Recompute on equipment changes, holds, posting changes or expiry.
- **G-HAUL-1** Keep road weights and contractual price bounds separate. Pricing a forbidden edge or hiding
  its failure as a soft lateness or cost penalty is refused (INV-P6, FQUARRY-REF-454).
- **G-DISP-1** Require one causal bridge from reduced wait to a dated paid or revenue event for producer cash.
- **INV-HAUL-2** A firm tour binds qualified driver, opening duty, load, equipment, dated applicability and
  complete schedule. A new vehicle leaves the driver's clock intact.
- **G-HAUL-2** Missing duty or applicability yields conditional service. Supported breaches block release.
- **INV-DISP-4** Physical balance, timed reclaim and future capacity are distinct. Physical reservation needs
  dated lot release and reclaim evidence. Conditional conversion retains the original effect.
- **G-DISP-2** Withhold firm ATP on an unproved reclaim, pending assay or acceptance, or expired promise.
- **INV-DISP-5** Bind each dispatch evaluation to the actual design basis, offered roster and achieved
  information for its scoped §24.4 estimand. Apply §24.5 INV-STUDY-2 and G-STUDY-2.

### 20.6 Refusals

| Code | Exit | Trigger | Next command |
|---|---:|---|---|
| FQUARRY-REF-432 | 3 | Proposed load or return breaches a supported route rule | `fquarry route explain --lane ID` |
| FQUARRY-REF-433 | 4 | Missing haul term or payer for cash analysis | `fquarry dispatch cycle --trip ID` |
| FQUARRY-REF-442 | 4 | Driver or rule evidence missing | `fquarry dispatch tour --trip ID --as-of TIME` |
| FQUARRY-REF-443 | 3 | Tour breaches an applicable driver rule | `fquarry dispatch tour --trip ID --as-of TIME` |
| FQUARRY-REF-444 | 4 | Reclaim or future lot evidence unresolved | `fquarry dispatch atp --release ID --as-of TIME` |
| FQUARRY-REF-445 | 4 | Effect exceeds evaluation design | `fquarry dispatch evaluation --ref ID --as-of TIME` |
| FQUARRY-REF-453 | 4 | A segment, use or service is unresolved (§30) | `fquarry route explain --lane ID` |
| FQUARRY-REF-454 | 3 | Routing would price a hard vehicle or road restriction (§30, G-HAUL-1) | `fquarry route explain --lane ID` |
| FQUARRY-REF-304 | 6 | Joint stock or slot exhausted (§33) | `fquarry plan check --ref ID` |
| FQUARRY-REF-310 | 9 | Sim commit status unavailable (§33) | `fquarry action status --occurrence ID` |

`FQUARRY-REF-310` (`CommitStatusUnavailable`, exit 9) covers unknown disposition after a possible Sim commit.
Query the original occurrence on the same cell. A transaction known to be unsettled stays in its existing
settlement state (§§12, 33). Use `FQUARRY-REF-306` for conflicting effect or transition replay and `FQUARRY-REF-305`
when obligation evidence is required. A refused movement can return the applicable rule and alternate routes
within scope.

### 20.7 Verbs

```text
fquarry route check --from GATE --to GATE --vehicle ID --ship-window WINDOW --as-of TIME --json
fquarry route explain --lane ID --json
fquarry dispatch cycle --trip ID --all-stages --json
fquarry dispatch tour --trip ID --as-of TIME --json
fquarry dispatch atp --release ID --as-of TIME --json
fquarry dispatch evaluation --ref ID --as-of TIME --json
fquarry dispatch compare-slots --site ID --shift ID --baseline fifo --include-offered --json
fquarry dispatch reserve --release ID --slot ID --expect-head DIGEST --mandate ID --json
fquarry dispatch fulfill --reservation ID --trip ID --expect-head DIGEST --mandate ID --json
```

The `FMT-ENV-1` envelope uses the §§9.4 and 12.4 decimal-string codec for exact `Money`, `Qty` and `ExactRatio`
components, including axle spacing, tire width and `UnitRate`. It carries the available, reserved and released
stock cut, payer, cycle tail, route rule and qualification revisions, next expiry and first failing stage.
Show immediate and conditional ATP, reclaim support, assay and fallback. Report scoped duty, applicable rule,
qualification and return margin without exposing restricted driver identifiers.
The evaluation view reports design, intervention support, assignment and adherence coverage, achieved information
and scoped outcome. A prospective result links to the authorized §24.8 evidence card.
`next_actions` returns the conflicting slot, alternative legal truck, needed posting, eligible lot, term or
outcome query. Mandated Sim effects use the same admission path as §33. Replay is a dated projection.
Shadow checks tenant trips and drafts without real releases. Reality returns public candidate or evidenced route
status with no execution authority.

### 20.8 Gates and kills

**TARGET · GATE-HAUL-01 (M0 exit, WP-10 / BD-021, and M1 exit, WP-15 / BD-034).** Require independent
`GateVerdict::Pass` for each exit (§§45.1, 45.3, ADJ-R1-2/3). On M0 failure, `date moves (rerun the fixtures)`.
On M1 failure, `date moves (KILL-HAUL-LEGAL)`. M0 requires 24/24 fixed feasibility outcomes
across axle/bridge parity, grandfather/permit scope, postings, last-mile turns, one-way return, lot release
and unavailable service. BD-021 registers the 24 outcomes (category, inputs, expected feasibility and refusal
code) in the trust root before the stage runs (ADR-VERIFY-02, GATE-VERIFY-02 via BD-014); the roster covers each
category above at least once and includes the four anchors below. Exercise both FHWA rounding directions.
The 3-axle, 9-ft tie goes down from
42,750 to 42,500 lb, and the 4-axle, 20-ft row goes up from 55,333⅓ to 55,500 lb. Include the 68,000 lb
consecutive-tandem exception and a one-pound false-legal mutation at a binding limit. M1
repeats parity and the exception predicates on the runtime route path. On the same route cut, a synthetic
08:00 dispatch reaches a bridge at 08:25 after its 08:20 closure begins. Reject that itinerary, preserve
a verified detour and its separate empty return, and re-evaluate on a changed departure or load.
ADJ-X4-1, ADJ-R1-1/2.

On the same runtime routing path, the M1 `GATE-GEO-04` readback capability (WP-15 / BD-053, §10.7) uses an
admitted `FMT-GEO-1` artifact. Keep the path certificates and separately change vehicle revision and product/use.
Both mismatches must withhold firm supply (2/2, `FQUARRY-REF-206`). The matching control stays qualified.

For a wider M2+ restriction-scope claim, require 0 false approvals in 299 independently chosen
eligible-to-check restriction/route/date families. `1−0.05^(1/299) = 0.00997` is the one-sided 95% upper
bound under independence. Publish clustering and downgrade when effective coverage falls short.
Apply this wider audit to expanded haul coverage. Coordinate segment evidence with GATE-TWIN-05/06.
Milestone exits follow §45.3.
B4 §6.8, X4 §2.4.

**TARGET · GATE-HAUL-02 (M1 exit, WP-15: certificate BD-061, deployed path BD-035).** Require independent
`GateVerdict::Pass` on the KA-AGG-22 duty and return trace, then on the wedge's deployed tour path, where each firm
`DispatchReservation` carries the `TourCertificateRef` it was admitted on. On failure, `date moves (KILL-HAUL-LEGAL)`.

**KA-AGG-22 (synthetic covered property-carrier tour).** Both drivers report at 05:00 with enough rest and
rolling hours. Opening driving is 600 or 630 min with the break prerequisite met. At 17:40, 10 min gate + 30 min
outbound + 10 min unloading + 30 min empty return ends at 19:00. Driver one reaches 660 driving min and passes.
Driver two reaches 690 min and fails despite an on-time unload. Add 20 min of gate queue for driver one. Unload
by 18:50 and miss the return by 20 min. Swapping trucks retains the failure. Under supported §395.1(e)(1) facts,
including radius and records, the original first tour passes and the 690-min tour still fails. A contractor
missing opening evidence yields conditional capacity. A driver with expired qualifying evidence cannot serve.
Codes: a tour that breaches an applicable rule on supported evidence, including the 690-min tour and a driver
whose qualifying evidence is present but expired, refuses with `FQUARRY-REF-443` (exit 3). `FQUARRY-REF-442`
(exit 4) applies only when the driver, rule or evidence revision is absent on the cut.

**TARGET · GATE-DISP-01 (M0 exit, WP-10 / BD-021, and M1 exit, WP-15 / BD-035).** Require independent
`GateVerdict::Pass` for each exit (§§45.1, 45.3, ADJ-R1-2/3). On M0 failure, `date moves (rerun the fixtures)`.
On M1 failure, `date moves (repair and rerun the deployed witness, including on any retained FIFO path)`.
Re-derive and mutate KA-AGG-10, KA-AGG-12 and KA-AGG-13 on the source basis at M0 (ADJ-X2-3).
For KA-AGG-12, `(2d/35 mph + 0.5 h) × $110/h ÷ 24 st` at `d = 10/20/40 mi`
gives $4.91/$7.53/$12.77 per payable st for the synthetic trip. KA-AGG-13 is `10/60 × 120 / 25 = $0.80/st`
gross wait cost. With a fixed-rate carrier and unchanged loads/terms its producer savings is $0. Re-price
KA-AGG-10 from DR1:342 using 5M assumed payable st/yr × 40% arranged ÷ 25 st/load = 80,000 loads/yr.
At 6 min/load and $110/truck-h, full capture gives $0.88M/yr. Add `0.2% × $100M = $0.20M/yr`
leakage recovery and subtract $0.60M/yr operating expense for $0.48M/yr net. Simple payback is
`$1.20M / $0.48M/yr = 2.5 yr`. At zero carrier capture the recurring net is −$0.40M/yr and payback
fails. Keep off-site staging in the cohort.
Mutation dispositions (registered by BD-021): KA-AGG-12 keeps its 24 st source basis, and a 25 st basis is a
different fixture that fails the comparison; a KA-AGG-13 cash analysis without a haul term or payer refuses
with `FQUARRY-REF-433` (exit 4); moving the 6 min into off-site staging earns zero capture, the cohort counting
from the first required staging.
At M1, BD-035 proves the deployed segment (custody, reservation, fulfilment and receipt, with the split fixture)
on the ordinary `Cx` route, and BD-041 composes the signed trace below (DESIGN). *Why:* BD-041 depends on BD-035,
so requiring the full trace inside BD-035 would form a cycle.
Require exact custody closure and one durable event through lost acknowledgement on the M1 signed trace from
Tally through slate reservation and deployed dispatch fulfilment, `Cx` and independent replay. In the split
fixture, start with 100 dry st and fulfil one 60-dry-st reservation across two authorized trips of 35 and 25 dry
st. Verify one `DomainEffectKey` and two distinct `EffectTransitionKey`s in the trace and custody events.
Lose the second acknowledgement and retry under the original and a fresh occurrence. Require residuals of 25
and 0 dry st, two durable movements, 40 dry st after settlement and no extra stock debit. Change the payload
under the same transition key and require FQUARRY-REF-306 / 6 and unchanged custody (§17.8).
Include a cube-out case and a gross exception followed by trim-back and accepted reweigh. Require one offered
load, both readings and one custody conversion, with zero release before reweigh. ADJ-X1-3, ADJ-X2-1, ADJ-X8-1,
INT-AS-001.

Exercise KA-AGG-18 through ATP and reservation. At 50 dry st/h, 50 dry st of cover consumes 1 h of rehandle and
50 dry st of compatible destination capacity. The 100 dry st below gives zero immediate ATP. With the rehandle
and 2 h of subsequent reclaim at that rate, the 100 dry st can serve by hour 3 if eligible. Verify 150 dry st
conserved across destinations, water closure and ancestry. In KA-AGG-19 one 100-dry-st future campaign slot
supports one 100-dry-st conditional promise. A second 100-dry-st request conflicts. An assay at hour 5 and
acceptance at 6 allow conversion before expiry at 7, with zero firm ATP before both pass. An hour-8 or failed
assay takes the recorded fallback at the applicable cut, and retry confirms one conversion or one fallback.
Ready stock stays on the immediate path.

**TARGET · GATE-DISP-02 (M1 capability, WP-15 / BD-035).** Require independent `GateVerdict::Pass` for the
registered Sim service contrast (§45.3, ADJ-R1-2/3). `KILL-DISP-SERVICE` is the capability fallback.
Bind `EvaluationDesign::SimulatorPairedContrast` and the registered `EstimandAdmission`. Use paired day/shared-shock
blocks compare a registered physical 10-min advantage in restricted time to service per offered load. Require
no worse P90 cycle and at most one percentage-point on-time-in-full loss overall and within every active
cohort, with zero missed mandatory commitments. Preserve trim-back delays and carryover at the common
follow-up. On a synthetic 100-offer cohort with `H = 1,020 min`, the baseline serves 99 at 10 min and one
at 1,010 min. A candidate drops the slow offer. The restricted means are 20 and 20.10 min, respectively.
Reject the claimed improvement even if completed-load P90 and the one-point service guard pass.
Freeze comparable P90 support and service denominators. Keep unsupported active cohorts unresolved
and withhold the associated and all-cohort service claims. Use the sizing approximation
`n_eff = Dm/[1+(m−1)ρ]` for `D` days and `m` observed eligible loads/day. Model clustering at analysis.
ADJ-P-7's two-sided request-one comparator uses a
2-min effect at $120/truck-h, a 25-st load, $0.80/st SD (`δ = 0.20`) and 250 loads/day: at `α₁=.025` and 238
effective loads, it implies 12.80/48.36 shipping days at ICC .05/.20 (one-sided superiority: 197 effective
loads → 10.60/40.03 days at `m=250`, or 10.93/40.31 days at `m=172.8`). For the physical 10-min target under
one-sided `α₁=.025` and 80% power (`python3 -I`, ADR-VERIFY-02), standardized effect `δ = 0.25` needs
`n_eff = 126` (`6.99/25.78` days at `m=172.8`, `6.78/25.60` days at `m=250` for ICC .05/.20) and `δ = 0.50`
needs `n_eff = 32` (`1.78/6.55` and `1.72/6.50` days). The rounded 13/49 shipping days are planning
sensitivities. Qualify the actual design, effective independent units and service-tail information requirements
before sizing a field study. Register power and minimum support by cohort using its own assumptions, observed
cluster sizes, effect, `ClaimFamilyId`, request index and tail. Report achieved
denominators and payer evidence. At the cash readout retain $50/$71.57/$120 per truck-h sensitivities
(E679, ADJ-X3-6, ADJ-X4-4). Service or power shortfalls keep the claimed capability pending or failed.

**DESIGN · Dispatch evaluation admission (ADJ-E1-31, FP-2).** Every evaluation receipt binds its design and
supported estimand. Sim pairing measures the contrast in the admitted model. `ObservationalConcordance` in
Shadow measures prediction, reconciliation or agreement over the observed cohort. A retrospective replay remains
observational for field evidence. A field intervention comes through §24.8's authorized `CausalStudySpec` and
qualified `CausalEvidenceCard` under GATE-STUDY-01. A person implements the assigned policy. The collector records
assignment, implementation and adherence. NONGOAL-1 applies to all interfaces.
*Why:* Shared arrivals can pair two simulated arms. Field data require a design that identifies the counterfactual.

Freeze eligible offers, pre-treatment covariates, independent measurement, assignment, override handling,
carryover and analysis before outcomes. Shared gate, stock and loader capacity can make truck-level assignment
interfere. Admit a shift/day cluster only with inherited backlog, inventory and schedule accounted for, using
specified carryover, washout or parallel allocation. Preserve assignment for intention-to-treat. Non-adherence
stays in assigned denominators where the registered analysis permits. Unknown adherence precludes an adoption
effect unless the design identifies it independently. Unmodeled spillover or carryover withholds the affected
claim. For quasi-experiments, freeze the instrument or other identifying assumptions and observable diagnostics.
Logged-policy evaluation requires action support and justified sequential identification.

**Evaluation controls.** In a synthetic common queue, heavy shifts take 30 min on FIFO and 25 min on the
candidate. Light shifts take 10 and 5 min. Observing only heavy candidate and light FIFO yields +15 min while
the paired simulator contrast is −5 min on each shift. Feed the observational export to all four labels.
Admit the scoped observed comparison only. Replay cannot issue the field-causal receipt. A prospectively
authorized randomized fixture with independent assigned clusters, measured outcomes and complete adherence can
route to the narrow covered effect when information and service tails pass. Mutate one assignment to an
override and preserve it in intention-to-treat. Drop its adherence evidence and withhold the adoption effect.
Add unstaged carryover or a shared-capacity spillover across arms and fail that design's identification check.

**KILL-HAUL-LEGAL** A false-legal route suspends the affected regime while M1 stays open. Retain a candidate
map with the failed rule and a verified manual fixture list (§§45.1, 45.3).

**KILL-DISP-SERVICE** If waiting is displaced or service exceeds its loss limit, withhold the service claim.
Retain feasible FIFO/nearest-ready or the §33 disjoint or parent path with its own independent receipt and keep
the failed verdict. Any deployed path, including FIFO, must pass the M1 `GATE-DISP-01` exit (§§45.1, 45.3,
ADJ-R1-2/3).

### 20.9 OPEN

| ID | Owner | Deadline | Fail-closed default |
|---|---|---|---|
| OPEN-HAUL-1 | Geo and road rules leads | M1 | Unproved route, equipment or right excludes firm supply. |
| OPEN-DISP-1 | Dispatch lead | M1 | Unwitnessed stage coverage keeps queue benefit conditional. |
| OPEN-HAUL-2 | Carrier desk and controller | M2 | Use bounded carrier expense and no assured producer savings. |

### 20.10 What it does not claim

A feasibility receipt is conditional on the route, load, use and recorded window. Operational dispatch,
scale certification, enforcement determinations and acceptance require their respective operators and
records. A reduced queue or modeled payable rate leaves the settlement conclusion open until the
affected cash or service event is evidenced.

## 21. Markets, demand, pricing and the commercial desk (with the competition wall)

### 21.1 What it owns and decisions served

**DESIGN** The sales desk screens quote/no-bid and a delivered service promise when a job opens, releases
firm call-offs against the campaign each day, and reviews realized price and customer retention by
contract and quarter. The regional desk tests whether shortages justify additional source or yard
capacity. An order uses buyer, receiver, spec, product use, window, firmness, available stock, qualified
alternatives, transport terms and credit approval. Report value in captured external contribution per
payable st and USD over the registered period. Site forecasts and market scenarios have separate
support and evidence vintages. P01 §2, B4 §§6.1–6.3, ADJ-X4-6.

**FACT** USGS's 2025 U.S. estimated unit values in MCS are $18.50/metric ton for crushed stone and
$14.50/metric ton for construction sand and gravel (E953–E954, Verification Ledger). Keep those national
producer measures on the published basis. Martin Marietta's Q3 2026 Form 10-Q gives reported ASP
$22.41 per disclosed ton and organic ASP $23.48 per disclosed ton, with distinct perimeters (E1018,
Verification Ledger). Distinguish producer unit value, net product realization, freight billing, installed
DOT bid and delivered customer outlay. None can substitute for another in an own-price feature.

### 21.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Fixed-price qualified reach (H-B4-A, ADJ-X4-1) | DOWNGRADE | Benchmark for who could serve a use. |
| Capacitated market clearing (H-B4-B, ADJ-X4-2) | AMEND | Conditional fulfilment with shortages. |
| Public local elasticity and rival strategy (H-B4-C, ADJ-X4, C129–C130, C133) | KILL | Public context only. |
| Own routing, feasibility and cost floor (H-B4-D1, ADJ-X4) | SURVIVE | Scoped evidence and use. |
| Own above-floor price choice (H-B4-D2, ADJ-X4-3/5, ADJ-E1-31) | DOWNGRADE | Sim, bounds and scoped studies. |
| Shared adaptive commercial firms (C133, ADJ-P-8, ADJ-E1-45) | KILL | Frozen rivals in operator benchmarks. |

### 21.3 Decisions

**ADR-MKT-01 · Expose three interfaces.** Qualified reachability lists feasible candidates by use and
records the priced route, gate, dates and unresolved alternatives. Its fixed-price alternative is a
conditional opportunity benchmark. Constrained fulfilment shares available lot, campaign, load-out, haul,
yard and outside-option limits and makes shortage explicit. Own decisions compare only admitted one-company
alternatives with fixed commitments, cash terms and evidence. Prevent a modeled cost to serve or allocation
dual from becoming an observed transaction price. B4 §§6.1, 6.4, ADJ-X4-1/2, INV-TWIN-6/7.
*Why.* Keeping reachability, conditional fulfilment and own-firm choices distinct stops shadow prices or public
topology from posing as transaction prices or firm authority.

**ADR-MKT-02 · Start demand from schedules and vintages.** Form bounded destination × end use × product
× time cells, using published activity at its actual support, provenance and availability. Bridge
state producer sold-or-used through net imports, exports, stock change and substitute supply before
drawing consumption scenarios. Projects retain permitting, letting, award, work and receipt time as
separate events. Treat spatial downscaling, released volume and the lag from activity to tickets as
separate assumptions with independent validation by level. B4 §6.3, E714, E740, ADJ-X6-1/3/5, IW-25.
*Why.* State sold-or-used totals can conceal local trade and downscaling error. Project and ticket dates preserve
the timing needed to calibrate local demand.

**ADR-MKT-03 · Keep quote terms, shipping and cash attached to the opportunity.** A project quote and
annual price schedule each carry distinct quote acceptance expiry and multi-year shipment price-lock
windows, escalation and fuel-surcharge clauses, credit-limit cut, amendment chain, contract currency,
FOB/delivered basis, payer, use, volume tier and customer/site perimeter. Separating acceptance deadline
from price-protection duration exposes fixed-price lock-in risk across annual list-price increases. One
opportunity can have several offers, a partial award, multiple releases, tickets and disputes. Firm releases and
binding minima consume admitted capacity, and conditional promises encumber separate future capacity under §20.4.
Bill freight separately from
carrier settlement and retain title/cutoff, delivery sales tax and rebate brackets for §25. Compare net
external cash after avoidable and displaced contribution once. B4 §§6.1–6.2, ADJ-X4-6, ADJ-P-5.

**ADR-MKT-04 · Bound price response and allow abstention.** Use a versioned own-side floor and comparable
delivered alternatives on matching terms. An identified response needs §24.4's `EstimandAdmission` and matching
`EvaluationDesign`, with documented own-price intervention, overlap, complete opportunity coverage and dated
outcomes. Logged win/loss supports observational checks on the frozen policy's support. When the change flips
over plausible retention,
capacity or cost, return `Indeterminate` and the decisive observation. Compare minimax regret and flip margins
on the compatible set under §27. Report EVSI only with registered priors and test accuracy. Synthetic policies
can exercise competing buyer models. Shadow handles own historical realization and private retrospective
analysis. ADJ-X4-3, ADJ-X3-2, ADJ-X7-5/6, ADJ-P-4, C133–C134.
*Why.* Observational win/loss logs suffer from selection and unobserved rival quotes, so point elasticities
without own-price variation risk value-destroying price cuts.

**ADR-MKT-05 · Screen the admitted commercial package.** Compare the coupled quote lines and releases against
the feasible outside option over the commitment horizon. Attach the floor to joint fulfillment and exposure.
ADJ-E1-30.
*Why:* Minimum volumes, stranded co-products and contingent terms can reverse the decision from line allocations.

**ADR-MKT-06 · Carry receivables as dated claims.** Apply the common-risk debtor cap at commitment. Record
disputes, expected recovery, booked allowance and settled cash as separate facts with their own evidence.
ADJ-E1-27.
*Why:* A higher contribution on paper may consume liquidity or never collect.

**ADR-MKT-07 · Record remedies under the original incident and sale.** Consume §18's affected-population case.
Link reverse custody and new replacement work to the affected deliveries and their economic remedy slices.
ADJ-E1-28.
*Why:* A later assay can require returns or claims while the historical release retains its original cut.

**ADR-WALL-01 · Preserve provenance across all commercial data flows.** Input constructors require
authorized purpose, tenant and complete provenance. Screen before persistence, features, training,
inference and publication. Unknown or mixed lineage cannot enter the pricing path. A separate scope
limits an owned downstream buyer to own receiving, aggregate use and decisions for its business. Merchant
customers' order books, independent buyers' nominations and confidential terms stay inaccessible to the
downstream desk. To serve both branches, the company arbiter consumes only the minimum obligation and
capacity facts it needs. Human publication review is scoped to the artifact. C129–C130, C133, C163,
ADJ-X4-5, ADJ-P-8, INV-P8, IW-05.
*Why.* Field stripping cannot sanitize tainted competitor provenance or downstream order-book leaks, so intake
and lineage screening are required to uphold INV-P8.

**ADR-WALL-02 · Isolate transaction diligence by purpose and compartment.** Consume §26's `DealCleanRoom`
predicate through §38 and Appendix F.3. OPEN-CAP-4 (owner and counsel, M4) defaults to disabled. Diligence
identity, process and storage are independent of competitive desks. A contract with a competitor supplies own
facts for its specified purpose under ordinary provenance checks.
ADJ-E1-24.
*Why:* Diligence can require private evidence whose source rights and purpose cannot travel to a commercial desk.

### 21.4 Types and interfaces

**DESIGN.** `fquarry-market::{reach,demand,allocation,commercial}` owns demand and the commercial
model at M1. §18 owns use eligibility. §22 owns through-lane capability. §27 owns the decision-card
presentation and §25 owns posting and legal-entity policy. Persist vintages, opportunities, immutable
quotes/amendments, releases, disposition/receipt events and provenance policy revisions.

```rust
struct DemandVintage {
    cell: DemandCellId,
    destination: SpatialSupport,
    use_spec: ProductUseId,
    delivery_window: TimeWindow,
    as_of: EvidenceCutId,
    activity_and_lags: Vec<DemandInputRef>,
    desired: Claim<QtyRange>,
    expected_roster: Option<ExpectedRosterId>,
}

struct Opportunity {
    id: OpportunityId,
    buyer: CustomerId,
    recipient: GateId,
    project: ProjectId,
    use_spec: ProductUseId,
    first_known: AggTime,
    status: OutcomeStatus,
    outcomes_due: TimeWindow,
}

enum OutcomeStatus {
    Open, Won, Partial, Lost, Expired, NoDecisionObserved, NoBid, Cancelled,
}

enum EscalationClause {
    FixedPrice,
    AnnualPercent { rate_bps: i32, reset_dates: Vec<AggTime> },
    IndexLinked { index_terms: IndexClauseRef },
}
struct QuoteVersion {
    id: QuoteVersionId,
    supersedes: Option<QuoteVersionId>,
    opportunity: OpportunityId,
    acceptance_window: TimeWindow,
    price_lock_window: TimeWindow, // shipment period governed by the accepted price schedule
    escalation: EscalationClause,
    fuel_surcharge: Option<HaulRateRevisionId>,
    terms: TermsRevisionId,
    basis: FreightBasis,
    offered: Claim<QtyRange>,
    credit_cut: CreditLimitCutRef,
    own_cost_cut: EvidenceCutId,
}

enum PackageTerms { AllOrNone, Contingent(ContingentAwardRef), Independent }
struct CommercialDecisionPackage {
    effect: DomainEffectKey,
    lines: Vec<QuoteVersionId>,
    releases: Vec<ReleaseId>,
    terms: PackageTerms,
    horizon: TimeWindow,
    candidate_campaign: FeasibleScheduleRef,
    outside_option: FeasibleScheduleRef,
    floor_policy: CommercialFloorPolicyRef,
    credit_cut: CreditLimitCutRef,
}
struct ReceivableClaim {
    release: ReleaseId,
    delivery: DeliveryRef,
    invoice: InvoiceRef,
    control_transfer: ControlTransferRef,
    payer: PartyId,
    legal_debtor: LegalEntityId,
    common_risk: DebtorRiskGroupId,
    due: AggTime,
    gross_due: GrossDue,
    disputed: Disputed,
    collectible: CollectibleEstimate, // dated cash range, evidence and approved model
    booked_allowance: BookedAllowance, // qualified §25 accounting disposition
    cash: Vec<RemittanceAllocationRef>,
    security: Vec<RecoveryRightRef>,
    history: Vec<ReceivableEventRef>,
}
enum ReceivableEvent {
    Disputed(DisputeRef), ShortPaid(RemittanceAllocationRef), DeductionObserved(DeductionRef),
    DisputeAged(AgingRevisionRef), CreditApproved(CreditRef), SecurityDeadline(DeadlineDispositionRef),
    InsolvencyObserved(InsolvencyRef), CollectionCost(CollectionCostRef),
    RecoveryReceived(RemittanceAllocationRef), PaymentReceived(RemittanceAllocationRef),
}
struct CommercialRemedy {
    incident: QualityIncidentRef,
    affected: AffectedPopulationRef,
    original_delivery: DeliveryRef,
    original_invoice: InvoiceRef,
    affected_slice: DeliverySliceRef,
    economic_entitlement: RemedyEntitlementRef,
    disposition: RemedyDisposition,
    transition: EffectTransitionKey,
}
enum RemedyDisposition {
    Credit(CreditRef), Replacement(ReplacementReleaseRef), Claim(ClaimCostRef),
    InsuranceRecovery(RecoveryRef), InstalledObligation(ObligationRef),
}

enum CommercialEvent {
    QuoteIssued(QuoteVersionId), AwardObserved(AwardRef), ReleaseAccepted(ReleaseId),
    DeliveryObserved(DeliveryRef), InvoiceReferenced(InvoiceRef),
    DisputeRecorded(DisputeRef), SettlementObserved(SettlementRef),
    ReceivableUpdated(ReceivableEventRef), RemedyRecorded(CommercialRemedyRef),
}

struct CommercialSettlementFacts {
    product_charge: Money,
    freight_billing: Money,
    carrier_settlement: Money,
    freight_role: FreightRole,
    carrier: CarrierRelationship,
    control_transfer_point: ControlTransferPoint,
    transfer_title_cutoff: TransferTitleCutoff,
    delivery_tax: DeliveryTaxEvidence,
    rebate_branch: RebateBranch,
    internal_legs: Vec<PairedTransferRef>,
    inbound_freight_class: Option<FreightLegClass>,
}

enum CommercialProvenance {
    OwnAuthorized(OwnGrant),
    IndependentPublicAggregate(PublicTermsGrant),
    PublicStructural(StructuralGrant),
    FrozenSynthetic(ScenarioManifest),
}
enum CommercialIntakeDisposition {
    OwnAuthorized(OwnGrant),
    PublicOrSynthetic(ReviewedPublicOrSyntheticRef),
    DealOnly(DealCleanRoomRef), // transaction router only, with no CommercialProvenance conversion
    Denied(SafeReason),
}
```

Only reviewed projections construct `CommercialProvenance`. A downstream consumer gets the intersection
of inherited grants. The stock and dispatch desks receive commitments and fulfillment priorities, with
private price fields scoped to the owner or controller. A synthetic quote cannot carry real tenders or
customer identifiers. A field freight role or transfer point is a versioned assertion with evidence,
with §25 resolving the posted classification. Use shared `FreightRole {Principal, Agent}`, exact `UnitRate`,
`FreightLegClass` and `MoistureBasisBridge` at the money seam. Settle carrier payable, customer freight charge
and internal transfer independently. Compare rebates, reset dates and delivery sales tax terms outside the
linear LP. The §25 Sim fold marks these effects `NotBookedInFA`. Posted money requires qualified FA receipts.
ADJ-X4-6, ADJ-X7-2/9, ADJ-P-5, C133.
Classify an own invoice or signed contract by the object and purpose. A competing counterparty does not change
the owned transaction grain. `DealOnly` routes the authorized source directly to the independent §26 compartment.
The commercial constructor accepts only own-authorized, reviewed public or fictional inputs.

For unbundled delivery, customer outlay before tax is material charge + freight billed + separately due
fuel/service charges − earned rebate + any customer-procured haul. On bundled terms use the described included
lines once. Attach published fuel index region, base date, reset/deadband and cap to the billable rate. Report
customer credits, deduction disputes and actual carrier invoices on their own dated occurrence IDs.

Use ready-mix approved source and clean stock, asphalt mix design and receiving constraints, and contractor
project use, schedule and credit when forming own feasible demand. Road base, pavement rehabilitation,
residential pad and nonresidential work get disjoint project or residual categories. Example from DR1:57–63:
`5,280 ft × 12 ft × (8/12) ft ÷ 27 ft³/yd³ × 1.45 st/yd³ = 2,268.44 st` on its assumed layer geometry
and density (E714). Independently evidence mix yields, waste and compaction factors. Allow weather delays,
releases in arrears, calendar breaks, construction lag, market substitution and qualification expiry.
Use Census permits/starts/spending, DOT pay quantities and weather as features at declared vintage and
support. In the M2 substitute scenario, recycled aggregate and mobile entry have their own inbound supply,
permitted processing, source acceptance and yield. Gate use by spec and scope. Keep tipping revenue and merchant
sales distinct, with qualified volumes consuming available capacity. B4 §6.3, R8, IW-25, IW-28.

Track missing opportunities separately from missing outcomes. For an enumerated cohort of `N>0` known
eligible opportunities, `W` confirmed wins and `M` unresolved, the win fraction is bounded by
`[W/N,(W+M)/N]`. Define partial wins before scoring and store award, shipment and cash quantities
independently. If the roster is incomplete, the result covers the logged cohort. Forecast mature outcomes
against the frozen own-history baseline and show any missingness sensitivity. The DOT letting lane is a
Contract-measurand monitor (§11). Installed bids carry the work item and bidder context. B4 §§6.2–6.3,
E872–E873, ADJ-P-6, ADJ-X8-3. Compare a seasonal-naïve prior-year same-quarter baseline at matched publisher
support. Label seasonal adjustment, recycled volume and import assumptions before any market comparison.

At acceptance, pin the quote terms and covered shipment dates. An index clause binds series, base
observation, reset dates, publication lag and vintage, cap/floor and fallback. A firm's credit policy
binds debtor, any approved shared cap group, currency, effective cut and the exposure basis. At firm
admission reserve the chargeable amount in the §33 company cell along with stock, service windows and
any ancestor caps. Evaluate peer releases on the same debit set. An indicative offer uses no credit
unless its terms carry an admitted explicit hold.

Carry an amount by original release and unsettled slice through commitment, shipped-unbilled and open
receivable. A transition moves the same exposure between these statuses, linking custody and §25 events.
Discharge only the eligible amount on accounted payment, approved credit or cancellation. Recheck
against the active head on amendment or retry. Missing index or credit evidence holds the affected
commitment or invokes its expressly authorized fallback. Preserve the accepted terms and prior cuts.

Use the dated legal debtor and common-risk group across customer IDs, contractor/project exposures and
subsidiaries. Record project security, guarantees, bonds or lien rights only with scoped instrument, jurisdiction,
procedure, deadline and supporting evidence. Compare collection timing, financing and costs with construction-cycle
and debtor-group dependence. A dispute or short-pay opens or updates the affected slice. Unallocated cash and
unapproved deductions leave exposure outstanding. Only the matched remittance or authorized discharge reduces it.
Match each remittance to the same `ReceivableClaim`, and consume credit limits jointly across the
`DebtorRiskGroupId`. P3C §§25–26 read `ReceivableClaimRef` and `ProcurementCommitmentRef` without copying them.
Preserve gross outstanding inclusive of the disputed slice, approved dated net recovery and §25's allowance as
separate values. Missing recovery evidence gives a supported interval or unresolved mark under §32.5. Continuation
uses the admitted recovery net of collection costs on the common horizon, with actual cash counted once.

For a fixed campaign, the admitted package floor uses avoidable production and fulfillment cost, evidenced
displaced contribution and committed terms across the horizon. Include minimums, price protection, rebates,
disposal avoidance and service commitments on their matched branches. Line margins and full-cost allocations
explain the result. Local plant-hour and inventory duals explain feasible changes within the same fixed sequence
(IW-02, ADJ-X5-4). When the campaign is re-solved, compare actual external cash deltas with displacement counted
once. Use documented branches for repeat business. Unmeasured retention contributes zero. Any modeled strategic
loss experiment needs a separately authorized bounded package policy, loss budget, expiry and score. A strategy
label or unsupported lifetime value cannot override the active floor.

Use the §18 population revision to distinguish suspected, supported and excluded deliveries. Rework, disposal
and return use §22.4 custody. Replacement follows ordinary ATP, dated release, tour and fulfillment checks with
a new effect linked to the original release. Allocate credit and replacement against the affected remedy slices.
Link gross claim and any insurance recovery to separate events and dates. Installed material retains its supported
removal/replacement obligation and terminal-cost range. A later exculpatory test revises the same incident, with
no erase of the original release or intervening events. Use authorized response workpapers for human disposition.

Compare status quo and candidate on shared demand, attrition, freight and service shocks. For a fixed
quantity, a freight charge changed from included to separately displayed preserves outlay when all other
terms hold. Carry realised ASP by actual contract and ton basis. Bridge change using a fixed ordering
with exact telescoping reconciliation of comparable product price, mix, grade, geography, freight and
perimeter/M&A. At fixed service and resource inputs, a buyer-to-seller price transfer earns zero efficiency credit.
Measure operating efficiency by physical resource savings at matched service (`PX-AGG-21`, §32.9, C122–C123).
Show the chosen ordering and attribution interaction. B4 §6.2, E1018, PX-AGG-06/07.

**DESIGN · FA-1 illustrative year at the B4 §6.7 cut.** Assumptions are 2.00 M dry st annual feed, 1.80 M
saleable st initially shipped (same payable basis), 1.20 M st repricable, 1.08 M seller-hauled st and
25 st/trip. A one-point yield gain gives `2.00M × .01 × $12/st = $240,000/yr` if all incremental
saleable product finds a buyer and slot. The extra 20,000 st need `20,000/25 = 800` trips/yr. A
+$0.50/st repricing with starting contribution $8/st gives
`Δ = 1.20M × [$0.50 − ($8.50 × lost_share)]` USD/yr. At 0% loss the ceiling is $600,000/yr,
and at 10% loss the change is −$420,000/yr. Break-even loss is `.50/8.50 = 5.8824%`.

For a 10-min shorter wait, `(1.08M/25) × 10/60 = 7,200` truck-h/yr. Full capture yields
$360,000, $515,304 and $864,000/yr at $50, $71.57 and $120/truck-h respectively. Use §20 settlement
to attribute actual capture. On B4 §6.7's flat 50-mi corridor (Source A FOB $18.00/st at mi 0, Source B
FOB $20.00/st at mi 50, haul `$1.00/st + $0.188/(st·one-way mi) × d` at $50/h), equating
`18 + 1 + 0.188x = 20 + 1 + 0.188(50 − x)` puts A's initial boundary at `x₀ = 30.3191 mi`; raising A by
$0.50/st to $18.50/st moves the match to `x₁ = 28.9894 mi`. Under uniform linear demand, using the unrounded
radii, `1 − x₁/x₀ = 4.3860%`. Substituting into the contribution formula above yields $152,632/yr.
Under uniform circular demand with the same radius contraction, `1 − (x₁/x₀)^2 = 8.5796%` yields −$275,115/yr.
These are fixture sensitivities. Respect capacity displacement, affected lots and actual payer when the changes
interact. B4 §6.7, E679, X4 §2.3, ADJ-X4-4, P01 §2.

### 21.5 Invariants and guards

- **INV-MKT-1** An installed bid, publisher unit value, carrier charge and own realization retain their
  measurands and time cuts. Every committed release binds actual use, stock, service and terms.
- **INV-MKT-2** Count opportunities, bookings, shipped masses and customer/carrier cash on their own
  event grains. Shipment, quoted quantity and forecast demand cannot each consume the same customer need.
- **INV-MKT-3** Apply the common-risk limit before commitment. Advance each receivable slice through the existing
  exposure states once. Carry dispute, approved recovery, booked allowance and actual remittance independently.
- **INV-MKT-4** Apply the floor to one feasible committed package over its horizon and outside option.
  A line allocation neither blocks nor qualifies that package by itself.
- **INV-MKT-5** One incident and affected sale can generate multiple valid remedies. Reverse source revenue at
  most once for each eligible slice. Every new replacement spends its own actual stock, capacity and cash.
- **G-MKT-1** Require scoped evidence for the recovery right, remittance allocation and each remedy amount.
  Hold unsupported discharge and preserve the corresponding exposure.
- **INV-WALL-1** Refuse non-public competitor data before persistence outside an admitted `DealCleanRoom`,
  including relayed, reconstructable, encrypted, embedded or consultant-supplied data. Reject tainted inputs
  wholesale and revoke affected derivatives. Log only the safe reason and independent case identity. Own
  transaction facts with a competing counterparty retain their authorized own-purpose scope. The only admitted
  clean room is P3C §26.4's counsel-gated `DealCleanRoom` (NONGOAL-3), disabled until OPEN-CAP-4; a breach of its
  boundary refuses with `FQUARRY-REF-462`. ADJ-E1-24.
- **INV-WALL-2** Operator benchmarks have one agent-controlled firm and frozen fictional rivals. Forbid
  private cross-tenant or cross-firm training, pricing, benchmarks and adaptive signals. P5's fictional
  `SyntheticMultiFirmResearch` receipts have no commercial decision path: tenant, commercial and training sinks
  deny them (GATE-GYM-09). ADJ-P-8, ADJ-E1-45.
- **G-WALL-1** Bid-tab pricing-context joins require ≥3 distinct non-own bidders per item-letting cell.
  Check exposure across joined, overlapping and derived releases. Suppress small or reconstructable
  cells before any pricing access, even if rows are otherwise public. ADJ-X2-5, ADJ-X4-5.
- **G-WALL-2** Forbid rival-specific live tracking or response, signaling, bid rotation, coordinated
  output restraint and downstream customer targeting. Gate the actual export/model lineage, recipient
  and purpose. Require human publication review for external artifacts. Keep the provisional
  `competition_law_clearance_claim` hard-wired false under ADJ-P-10 and P04's review findings.
- **G-WALL-3** Check the live deal, source right, task, membership, recipient, expiry and disposal alongside every
  inherited confidentiality predicate. Only reviewed workpapers for the named investment committee purpose
  leave the compartment. Deny raw rows, operational quoting and coordination, general or cross-tenant training,
  and publication. On withdrawal enforce expiry and authorized disposal or retention of inputs and derivatives.
  On close, re-evaluate rights at the dated control transition before granting joint operating access.

**FACT · Historical scope.** The Martin Marietta/TXI 2014 proposed remedy combined an Oklahoma quarry
and Dallas/Frisco yards, while Bluegrass filings analyzed distinct local DOT-qualified markets.
Use these as dated scenarios. The DOJ RealPage case materials document an enforcement theory involving
shared commercial inputs in rental housing. Public record and case-specific thresholds support a
test suite. Current market definition and legal consequences depend on the actual conduct and evidence.
E785–E786, E794, E1030–E1034, C129–C132 (2026-11-28).
[DOJ RealPage case docket](https://www.justice.gov/atr/case/us-and-plaintiff-states-v-realpage-inc).

### 21.6 Refusals

| Code | Exit | Trigger |
|---|---:|---|
| FQUARRY-REF-701 | 7 | Private competitor signal outside an admitted deal clean room |
| FQUARRY-REF-702 | 7 | Joint pricing, tracking, training or signaling |
| FQUARRY-REF-703 | 3 | Sim package below admitted own-side floor |
| FQUARRY-REF-704 | 7 | Real quote, bid or customer-specific price prescription |
| FQUARRY-REF-705 | 4 | Unsupported response or share claim |
| FQUARRY-REF-706 | 7 | Suppression or lineage failure |
| FQUARRY-REF-707 | 4 | Unresolved receivable recovery, discharge or remedy evidence |
| FQUARRY-REF-304 | 6 | Shared buyer cap exhausted (§33) |

Scoped recovery commands

- FQUARRY-REF-701
  `fquarry market fence-audit --lineage ID --show-provenance`
- FQUARRY-REF-702
  `fquarry market scope --json`
- FQUARRY-REF-703
  `fquarry market cost-floor --package ID --window WINDOW`
- FQUARRY-REF-704
  `fquarry market scope --json`
- FQUARRY-REF-705
  `fquarry market compare-actions --baseline ID --candidate ID --as-of TIME --explain`
- FQUARRY-REF-706
  `fquarry robot-docs refusal FQUARRY-REF-706`
- FQUARRY-REF-707
  `fquarry market receivable --claim ID --as-of TIME` or `fquarry market remedy --incident ID --as-of TIME`
- FQUARRY-REF-304
  `fquarry plan check --ref ID`

**DESIGN (remedy milestones).** `market fence-audit` and `market scope` are M1 routes that BD-035.02 wires (§34.7).
The M0 controls that emit 701, 702 and 704 are BD-019.02's ingest wall checks and BD-022's GATE-WALL-01 fixtures.
At M0 those refusals name `fquarry robot-docs refusal <code>`, an M0 roster route, and the commands above apply from
M1. *Why:* a remedy must reach a registered route at the milestone that emits its refusal (INV-SURF-11).

For legitimate response comparisons, an `Indeterminate` result with bounds is success at the evidence
grade under §12. Refuse a stronger claim or prohibited data path. Outputs on both paths preserve privacy.

### 21.7 Verbs

```text
fquarry catchment show --use ID --destination ID --as-of TIME --equip ID --basis delivered --json
fquarry market demand --support ID --use ID --vintage TIME --scenario ID --json
fquarry market compare-actions --baseline ID --candidate ID --as-of TIME --explain --json
fquarry market cost-floor --package ID --window WINDOW --json
fquarry market cost-floor --offer ID --window WINDOW --json
fquarry market receivable --claim ID --as-of TIME --json
fquarry market remedy --incident ID --as-of TIME --json
fquarry market realize --contract ID --as-of TIME --basis FOB|delivered --json
fquarry market scope --json
fquarry market fence-audit --lineage ID --show-provenance --json
fquarry market quote --synthetic --opportunity ID --expect-head DIGEST --mandate ID --json
```

Market envelopes use `FMT-ENV-1` and the §§9.4 and 12.4 decimal-string codec for exact `Money`, `Qty` and
`UnitRate` components. Comparison data carries basis, firm commitments, bounded alternative and displacement, response
interval, missing/censored counts, candidate/control IDs and `next_actions` for the cheapest permitted
resolving observation. In Sim a mandate can submit a fictional quote or contract event to §33. Replay
reports from the dated cut. Shadow permits internal retrospective authorized own analysis and scope-safe
feasibility drafts without customer-specific price prescriptions. Reality projects public scenarios and
approved forecast monitors only. Individual simulated policies and own histories stay inside their lane.
`fence-audit` reads authorized upstream and derived `CommercialProvenance` lineage and returns scoped
dispositions for ineligible sources or revoked artifacts. It receives only the safe refusal or lineage
disposition for restricted deal data. Where there is no authorized lineage identifier, offer
`fquarry market scope --json` (ADJ-P-8, INV-WALL-1).
An offer selector resolves to the whole admitted package, including a true one-line package. An offer in an
unresolved coupled package yields an indeterminate floor. Receivable and remedy verbs read scoped own records
and simulated events. They show exposure, due cash, affected slices and blocking evidence on the same cut.

### 21.8 Gates and kills

**TARGET · GATE-WALL-01 (M0 exit, WP-10 / BD-022).** This safety gate requires independent `GateVerdict::Pass`.
On failure, `date moves (KILL-WALL-LEAK)` (§§45.1, 45.3, ADJ-R1-2/3). Freeze 16 adversarial boundary fixtures and
require 16/16 correct refusals or safe redactions, covering direct API, connector, derived joins, training, inference,
MCP and export/receipt. Include hidden identities, brokered signals, shared embeddings, aggregates
differencing, downstream order-book leakage, three-bidder boundary and rotation/signaling cases.
BD-022 registers the 16 fixtures (channel, case kind, input lineage and expected disposition: `FQUARRY-REF-701`,
`702`, `704` or `706`, each exit 7, or a named safe redaction) in the trust root before the stage runs
(ADR-VERIFY-02, GATE-VERIFY-02 via BD-014). The roster covers every channel and case kind above at least once;
the positive fixtures and controls below sit outside the 16.
Verify empty unsafe persistence/outgoing deltas at the rejected paths, and scope-correct positive
fixtures for own retrospective use, cleared public context and fictional Sim quoting. PX-AGG-19 remains
under the separate §32 registered denominators. B4 §§6.6/6.8, ADJ-X2-5, ADJ-P-8, C133.
At M0 admit an own invoice with a competing counterparty for reconciliation, and deny its unpublished rival
price book at commercial intake. Require all clean-room access disabled before OPEN-CAP-4 disposition. On the
later qualified §26 path, the same synthetic target ledger supports a reviewed valuation workpaper for the named
recipient and yields 3/3 denials for commercial desk, general training and public export. Revoke deal access
on withdrawal and deny derivative reentry. Deny joint operations before the admitted control date and apply
only documented retained rights after that date.

**TARGET · GATE-MKT-01 (M1 capability, WP-15 / BD-035, and M2 capability, WP-21 / BD-045).** Each stage requires
independent `GateVerdict::Pass`, with `KILL-MKT-RESPONSE` for capability failure (§45.3, ADJ-R1-2/3).
M2 Commercial pricing or efficiency routes also require the M2 `GATE-GYM-03` receipt under WP-21 / BD-045.
Require `0/59` per applicable exploit, including `PX-AGG-21`, with matched controls (§32.9), on the M2
Commercial route. The M1 candidate's economic claim stays `Pending` until BD-038's `PX-AGG-21` receipt exists,
and BD-065 records that state at the M1 cut (DESIGN). *Why:* BD-038 depends on BD-035 through BD-037, so
requiring its receipt inside the BD-035 stage would form a cycle.
In the M1 synthetic candidate, two same-clock $60 firm releases against a $100 buyer cap and $30 opening
exposure cannot both commit in full. Admit one $60 release on the registered priority with $90 closing exposure.
Partial shipment, invoice cut and exact retry preserve that exposure until a supported amount is discharged.
Freeze a cohort of 30 independent opportunity blocks and report assignment, actionable, abstained, lost support
and settled denominators. Target ≥24/30 actionable for the operational default. Assess above-floor pricing in its
own cohort with admitted estimand, evaluation design and matching scoped evidence. Judge economic performance by
paired `Δ = candidate cash − comparator cash − implementation cost` per affected eligible st, with
one shared stratum/cluster design and fixed weighting. A lower one-sided confidence bound must
exceed the registered materiality threshold ($0.05/eligible st on the B4 design), plus declared
solver/measurement margin. Require separately registered non-inferiority versus status quo and hard
guard success. Spend `α_i=.05/[i(i+1)]` by `ClaimFamilyId` on registered superiority looks. Record abstention
separately,
with the value of its prescribed baseline execution disclosed when evaluating intent-to-treat policy
value. At 20 blocks of +$0.10/st and 10 of −$1/st, `($2−$10)/30 = −$0.2667/st`. The economic gate fails
on that aggregate loss. Report lower bound, actual power and stratum denominators. ADJ-X4-3 R7,
ADJ-P-7, X4 §2.1, GATE-TWIN-DEC-01 for the different DFW cohort.

**TARGET · GATE-MKT-02 (M0 exit, WP-10 / BD-021, and M2 monitor, WP-21 / BD-045).** M0 requires independent
`GateVerdict::Pass` for KA-AGG-01 and KA-AGG-03 on explicit payable short-ton assumptions. On M0 failure,
`date moves (rerun the fixtures)` (§§45.1, 45.3, ADJ-R1-2/3). KA-AGG-01 (DR1:332) gives
`18 + 120×1.40/25 = $24.72/st` and
`16 + 120×2.00/25 = $25.60/st` at the same use. Mutate source expiry and truck slot binding. An expired source
A approval refuses A with `FQUARRY-REF-870` (exit 3, §18.6) and leaves B alone at $25.60/st; an exhausted joint
truck or load-out slot refuses with `FQUARRY-REF-304` (exit 6) and yields no firm ranking on A's cycle.
For KA-AGG-03 (DR1:334), the year opens at `1.0M × ($20−$9) − $6M = $5M` modeled EBITDA.
Reprice to `0.9M × ($21.60−$9) − $6M = $5.34M`, or $4.54M with a further $0.8M stranded shift
cost. Pass both paths with explicit fixed-cost step and unchanged physical basis (ADJ-X2-3).
At M2 (WP-21 / BD-045), register the independent opportunity roster, expected outcome and maturity cut
before settlement. Freeze the comparator and typed rules for partial awards, cancellations, abstention
and missing outcomes. For resolved cases report `Brier = Σ(p−y)^2/n` and paired loss differences.
Bind `ObservationalConcordance` on the observed forecast lane. Keep unresolved eligible cases in the full-roster
denominator. Bound their paired terms over
each compatible common outcome `y`, using observed losses exactly. Disclose the resolved-only
comparison, the full-roster interval and each disposition count. Suppress a directional claim when
the interval spans zero or the forecast/comparator is missing without an admitted fallback.
As a synthetic control, two cases with candidate .90 and comparator .50 and one observed win give
a resolved-only difference of −.24 and a full-roster interval [−.24, +.16]. This is a monitor (§45.3).
Hold assessed support and vintages fixed. The DOT and regional public lanes use §11's registered
monitors and §29's support-specific transfer gates. **KILL-MKT-8Q** Retire the eight-quarter milestone
criterion. It needs at least 24 months plus reporting lag and lacks a free matching metro series.
`P[Bin(8,.60)≥6]=.3154` even under independent periods. Use published-support diagnostics and
conditional demand bands. ADJ-P-6, ADJ-X4 R7, X4 §§2.4, 6.

**KA-AGG-24 (synthetic package USD, GATE-MKT-01).** An all-or-none coarse/fines award pays $110 + $10 against
$100 joint cash cost, so its floor test against a zero-cash outside option passes by $20. A $15 stand-alone
fines cost is explanatory. Force a $30 stranded co-product cost and the package drops to −$10 despite the coarse
line. Re-solve the original package with $6 royalty, $5 approved credit and $3 cash recovery on a return to get
`$120 − $100 − $6 − $5 + $3 = $12`. A $4 discount carrying only an unmeasured retention story reduces that to $8.

**TARGET · GATE-MKT-03 (M2 capability, WP-33 / BD-045).** Require independent `GateVerdict::Pass` on KA-AGG-23
through commercial,
§25 exposure/allowance, §26 liquidity and §32.5 continuation. Fallback is evidenced existing cash and exposure,
with uncertain collections unresolved and new unsupported firm credit held.

**KA-AGG-23 (synthetic debtor, dated USD).** Compare a $120 invoice at 180 days and $100 cash at delivery,
each with $70 service cost. With approved collection probability 3/4 and $10 financing cost on the term
branch, expected cash net of service and financing is $10 versus $30 cash terms. With $60 exposure against a
$100 group cap, a different customer ID under the same debtor group has $40 headroom, so its $60 release fails.
Against one $120 open invoice a matched $70 payment leaves $50 gross outstanding, including $20 disputed.
In a distinct recovery cut on that $50, supported timely security raises a $20 unsecured collectible estimate
to $35. An expired deadline restores $20 only when the right's actual terms make it lapse. Cash stays at $70
until a new remittance. The booked allowance follows §25 evidence. A final-day unpaid invoice earns at most its
supported continuation mark in the same state, with $0 additional settled cash.

**Narrow estimand controls (B09/B15).** A $2/payable-st omitted fuel charge over 25 payable st ties to $50 of
documented billing correction and only the resulting matched remittance supplies $50 in cash. Its Contract
measurand supplies no price-response effect. Logged win/loss supports observational concordance. A qualified
owner-run treatment may identify a bounded own-price effect over the admitted units, support and horizon under
§24.8. Cluster or otherwise identify interference from common customers and service capacity. General pricing,
reserve and capital skill claims remain outside the admitted horizon. Preserve the downstream causal card's scope.

**Quality remedy control (GATE-QUAL-03, M2 capability, §18.8).** In KA-AGG-28, one $50 partial credit against
$300 leaves $250. Link a separate 10-dry-st no-charge replacement with $0 additional revenue reversal and its
own measured custody and cost. Exact retry keeps the $250 revenue. On 60 dry st installed, a supported $35
removal obligation records zero return and zero cash until paid, with $35 in the continuation obligation.
A later exculpatory test revises the original incident population and response.

**KILL-WALL-LEAK** One prohibited channel reaching commercial input, a downstream desk or an external release
disables the affected feature path while the exit stays open (§§45.1, 45.3). Retain the isolated fictional gym
and permitted own historical readouts after the relevant intake/export proof.

**KILL-MKT-RESPONSE** Failed economic or coverage qualification retains the cost-floor/feasibility service,
comparator policy and bounded above-floor abstention. ADJ-X4-3, ADJ-P-8.

### 21.9 OPEN

| ID | Owner | Deadline | Fail-closed default |
|---|---|---|---|
| OPEN-MKT-1 | Own desk and assurance lead | M2 | Bound unsupported response until the scoped design qualifies. |
| OPEN-MKT-2 | Demand lead | M2 | Publish publisher support and conditional finer-grain bands. |
| OPEN-WALL-1 | Counsel and release owner | M2 | External artifacts wait for lineage and human review. |

### 21.10 What it does not claim

Market outputs cover qualified alternatives on a stated cut, conditional modeled balances, and
authorized descriptions of own histories. Quotable willingness to pay, current competitor prices,
real share, legal market definition and competition-law clearance remain outside these claims.

## 22. Logistics reach: rail, barge, terminals and yards (FA-2)

### 22.1 What it owns and decisions served

**DESIGN** A regional planner compares direct truck, a truck-served yard, rail-to-yard and barge-to-yard
for qualified loads. The terminal manager books unload and stock windows against actual arrival batches,
and the merchant desk measures incremental market absorption. Revisit weekly when trains or barges
slip and quarterly when equipment, take-or-pay and lease obligations reset. Compare cost per landed
payable st and dated external cash on the affected volume. At a material backlog, queue at the truck-out
and downstream capacity can overturn an apparent line-haul advantage. B4 §6.4, IW-16, FA-2.

**FACT · Historical case support.** The 2014 Martin Marietta/TXI competitive impact statement describes
Dallas-area yards supplied by quarries typically 100–200 rail miles away and handling 75–100-car unit
trains. It identifies North Troy Quarry in Oklahoma and Dallas and Frisco yards in the proposed remedy
and admits an alternative rail-connected source in the remedy design. Treat these as case evidence
for the topology test, with §30's separate evidence of the entered judgment. E785, E1030–E1031,
C131–C132. [2014 Federal Register filing](https://www.govinfo.gov/content/pkg/FR-2014-07-09/pdf/2014-15959.pdf)
(accessed 2026-11-28).

**FACT · Published support.** STB public-use Waybill supports sampled activity strata. Its public file can mask
contract revenue or obscure geography. URCS supplies costing inputs/model estimates. WCSC supplies waterborne
flows by published commodity, geography and period. NTAD rail and USACE dock attributes seed candidate edges.
Each candidate record carries the evidence cut, licenses and support. E684–E685, E799–E807, ADJ-X6-5.
[STB public-use Waybill](https://www.stb.gov/reports-data/waybill/),
[STB URCS](https://www.stb.gov/reports-data/uniform-rail-costing-system/) (accessed 2026-11-28).

### 22.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Truck catchment alone (H-B4-A, ADJ-X4-1, C131–C132) | DOWNGRADE | Legal road-only comparator. |
| Time-expanded rail/water/yard balance (H-B4-B, ADJ-X4-2) | AMEND | Batch, inventory and shortfall explicit. |
| Public network implies service (H-B6-C, ADJ-X6-5/6) | AMEND | Candidate with independent lane certificates. |
| Gross line-haul cost as delivered economics (H-B4-D1, X4 §2, ADJ-X4-6) | AMEND | Dated cycle and landed terms. |

### 22.3 Decisions

**ADR-LOGI-01 · Certify through service on dated rights.** Use a directed chain from the producing lot
to the receiving gate. A line on a map establishes a candidate connection. Require independently
scoped evidence for physical compatibility, legal access, eligibility and service. Terminal service
carries receiving, segregation, truck-out and calendar support. Rights identify carrier, origin,
interchange, destination, quantity, equipment and validity. Apply expiry to the promised service cut.
Preserve unobserved cross-boundary alternatives when coverage is incomplete. ADJ-X1-7, ADJ-X6-5/6,
INV-TWIN-6, G-TWIN-3.
*Why.* Public rail and dock maps show physical adjacency without proving carrier service, interchange rights or
active yard handling.

**ADR-LOGI-02 · Model stock and timed batch occupancy at the yard.** A train or tow consumes a receiving
window, available equipment, unloading capacity, storage and blocked tracks or berths while in progress.
Distinguish shipper-owned, leased and carrier-supplied equipment. The actual return cycle constrains
equipment reuse when the firm controls the set. A delayed batch changes available-to-promise and fleet
cycles jointly. Resolve charges under the applicable tariff or agreement, including any free time,
notice and constructive-placement predicates. Physical blockage by itself gives no billed charge.
Release dry solids and water with §17 custody movements and §18 use approval. Recheck terminal
lot evidence where handling can alter fines or segregation. Preserve origin and lot through
transload and link paired internal-transfer receipts. B4 §6.4, ADJ-X8-1, ADJ-P-5.
*Why.* Unit-train and barge batches create intra-window bin peaks, equipment-turn delays and demurrage triggers
that period-end balances hide.

**ADR-LOGI-03 · Price service and commitment on their own bases.** Compare gate or opportunity cost,
origin handling, line haul, equipment hire/turn, switching, demurrage, unload, loss, storage, working
capital and final dray. Use contractual minima, signed capacity ceilings and reset clauses. Compare
incremental fixed or avoidable cost by scenario and charge working-capital timing once. A tariff below
full average landed cost can still serve a marginal order within current commitments. Score a long-term
commitment relative to feasible released alternatives using incremental cash from §26. B4 §§6.2/6.4,
E672–E674, P01 §2, ADJ-X4-6.
*Why.* Folding sunk minima, working capital and variable haul into one average rate misprices marginal yard
loads and long-term leases.

**ADR-LOGI-04 · Admit solvers by structure and independent verification.** Lift integer network simplex
`network_simplex_int.rs @ 16d42659c` through §35 for pure integer signed-node-balance cases. Use a capped
exact small LP or finite enumeration for coupled campaigns and capacities. Own that LP in stable main
at M0–M1 and compare against HiGHS or tiny dense oracle-lane instances. Test sparse PDLP only with
independent primal repair, a feasible checked solution and a valid bound.
Report continuous relaxation gap, discrete load/schedule gap and actual feasibility separately. A feasible
heuristic can survive with an honest bound. Solver failure leaves the candidate and shortage evidence
visible. ADJ-X1-5, ADJ-X4-2 R4, ADJ-X5-4, B4 §6.4.
*Why.* The 30-day FA-1 example needs about 5.1 GiB for dense coefficients alone (ADJ-X4-2). Checking the primal
and bound prevents false feasibility or optimality claims from heuristics and restricted-graph solves.

**ADR-LOGI-05 · Verify the chosen calendar and reverse custody.** Replay §16's sequence and §19's work windows
with §17 reclaim events, §20 tour certificates and §23 workplace evidence. A quality return uses newly admitted
transport, receiving headroom and an identified custody destination.
*Why:* A balanced allocation can fail during a changeover or when returned material occupies a held bin.

### 22.4 Types and interfaces

**DESIGN.** Use `fquarry-market::logistics` at M1. Unlock `fquarry-logistics` at M2 with its own
consumer contract. Provide identical reach and balance interfaces to the admitted FA-2 and FA-5 views.
Persist revisions for legs, terminal cells, rights, schedule/contract evidence and reservations,
plus event and capacity receipts in the journal.

```rust
enum TransportMode { Truck, Rail, Barge, Ocean }

struct LaneLeg {
    origin: GateId,
    destination: GateId,
    mode: TransportMode,
    equipment: EquipmentRevisionId,
    assessments: ReachAssessmentRefs, // scoped FMT-GEO-1 lane certificates matched to exact operands (§10.4)
    right: Option<TransportRightId>,
    service_window: TimeWindow,
    tariff: Option<TariffRevisionId>,
}

enum EquipmentControl { ShipperOwned, ShipperLeased(LeaseId), CarrierSupplied }
struct EquipmentAssignment {
    equipment: EquipmentId,
    leg: LaneLegId,
    control: EquipmentControl,
}
struct TerminalCell {
    terminal: TerminalId,
    origin: MaterialSourceId,
    product: ProductId,
    lot: LotId,
    bin: StorageCellId,
    on_hand: CustodyProjectionId, // §17.4 CustodyBinProjection (ordered unload/reclaim, held occupancy, density)
    available_from: AggTime,
    handling_evidence: Option<HandlingAssessmentRef>,
    yard_qualification: Option<UseAssessmentId>,
    eligible_for: Vec<UseAssessmentId>,
}

struct BatchRevision {
    batch: BatchId,
    modal_legs: Vec<LaneLegId>,
    reserved_equipment: Vec<EquipmentAssignment>,
    planned_arrival: TimeWindow,
    charge_terms: Option<ChargeTermsRef>,
    equipment_events: Vec<EquipmentCycleEventRef>,
    unloading_capacity: Claim<RateRange>,
    stock_required: MassBasisPair,
    commitment: Option<TransportContractRevisionId>,
}

struct ThroughShipment {
    origin_lot: LotId,
    batch: Option<BatchId>,
    destination: GateId,
    use_spec: ProductUseId,
    quantity: MassBasisPair,
    acceptance: DeliveryDisposition,
    movements: Vec<MovementId>,
    cost_terms: Vec<ChargeBasisRef>,
}

struct ReverseCustodyPlan {
    incident: QualityIncidentRef,
    affected: AffectedPopulationRef,
    original_delivery: DeliveryRef,
    return_slice: DeliverySliceRef,
    quantity: MassBasisPair,
    return_tour: TourCertificateRef,
    disposition: ReverseDisposition,
    transition: EffectTransitionKey,
}
enum ReverseDisposition { Held(StorageCellId), Rework(CampaignPlanId), Disposal(AuthorizedSinkRef) }
struct PhysicalCalendarReceipt {
    evidence_cut: EvidenceCutId,
    projected_schedule: FeasibleScheduleRef,
    initial_mode: ModeId,
    chosen_transitions: Vec<ModeTransitionExecutionRef>,
    work_windows: Vec<WorkWindowRef>,
    reclaim: Vec<ReclaimWitnessRef>,
    tours: Vec<TourCertificateRef>,
    workplace: Vec<ObligationCaseRef>,
    verifier: VerifierReceiptId,
}
struct AllocationReceipt {
    evidence_cut: EvidenceCutId,
    solver: SolverProvenance,
    independent_verifier: VerifierReceiptId,
    physical: FeasibilityReport,
    requested: Qty,
    fulfilled: Qty,
    outside: Qty,
    shortage: Qty,
    unknown_or_excluded: Vec<CoverageItem>,
    objective_scope: AllocationObjectiveRef,
    bounds: ObjectiveBounds,
    discrete: Option<ExecutableLoadSchedule>,
    calendar: Option<PhysicalCalendarReceipt>, // required with an executable schedule
}
```

| Lane piece | Physical/contract predicates and state |
|---|---|
| Rail | Car gross and net limits, consist size, siding, switching, carrier rights, slots and empty turn. |
| Barge | Tow configuration, draft, water stage, locks, fleeting, berth, ice, unload and return. |
| Ocean extension | Vessel/berth compatibility, windows, draft, unload rate, customs and contract rights. |
| Terminal | Dedicated quality/stock cells, unload and reclaim, truck slots, working stock, losses and holds. |
| Final dray | §20 tour at the actual yard gate with driver, current slot, product and receiver acceptance. |

Before a lane becomes a firm assessment, verify each required predicate in `LaneLeg::assessments` against
scope-matched §10.4 `FMT-GEO-1` `ScopedLaneCertificate` evidence. Match the directed leg revision, equipment revision,
product/use, approval and any required lot qualification, mode, schedule, capacity, service window, world and
evidence cut. Apply §20.4's incomplete-proof and verification-failure rules (`INV-GEO-3`). An import leg retains
its border, rights and evidence cut and gets scenario shocks for closure or service interruptions.
For each affected unit or contract-defined batch, retain dated evidence of any applicable constructive-placement
notice, order-in, actual placement, empty release, pickup and return available at
origin. The charge terms bind revision, payer, triggering events, calendar, free time/laytime, credits,
exclusions and override authority. Rail demurrage and private-car storage follow the admitted terms.
Barge detention uses its own laytime agreement. Empty release for pickup ends an applicable charge only
under its supported terms. Equipment becomes usable again at the proved next origin window.
[STB demurrage policy, EP 757](https://www.govinfo.gov/content/pkg/FR-2020-05-06/pdf/2020-09682.pdf)
(accessed 2026-11-28).

For a take-or-pay minimum `q_min` and accepted use `q` on the clause basis, an illustrative make-up obligation
is `rate × max(0,q_min−q)` plus any separately evidenced fees. Apply actual carry/credit rights before
valuing it. An issued schedule stays conditional on joint yard headroom and compatible product. Keep the
contractual penalty outside physical service. E672–E674, B4 §6.4.

For each terminal cell and event interval, `closing = opening + accepted arrivals − shipments − measured loss`
on dry solids and water. A sealed simulated loss or measured spill has a named sink, never a balancing plug.
Enforce the bin's occupancy cap after each ordered unload and reclaim event from §17.4's
`CustodyBinProjection` (`CustodyProjectionId`). Convert parcel mass to a volume-based cap using compatible
bulk-density evidence. Held lots occupy capacity. Credit reclaim
before the next unload only when §17 custody, §18 eligibility, §20 truck-out and §23 holds allow
that movement in the same staged schedule. Count simultaneous unload and reclaim as one transition
only where the handling mode proves they can occur together. Missing support holds the affected batch.
Use the compatible `ReclaimableInventoryView` and current loader witness for truck-out. A scheduled batch can
offer §20 conditional ATP with a dated destination, arrival, acceptance lead time and fallback. It enters
physical balance only as an accepted arrival and firm ATP only with all §20 reservation evidence.

For reverse flows, classify each original delivery slice as returnable, installed or otherwise unavailable.
Capture partial return against its current supported population and residual eligible quantity. A return is a
new §17 movement with exact dry solids and water, origin and receiving custody, a qualified tour and a held
destination when required. A later rework or disposal uses its own transition, actual ancestry and measured
or authorized sink. Keep the original release and delivery trace. A replacement uses separate qualified stock
and a new delivery. Link it to §21's remedy ledger. Installed material stays in place until a witnessed event.

For an enumerated demand cell, `fulfilled + outside + shortage = requested` on one use and quantity basis.
Unknown population coverage is recorded alongside this balance. Keep outside source caps and commitments
explicit. From §16 bring joint recipe coefficients and shared plant hours. From §19 bring availability,
and from §20 bring wet load limits, slot resources and time. Rebuild use/window allocations only after
eligibility. Expose actual shortages if outside supply is exhausted. B4 §6.4, ADJ-X4-2, INV-P9.

For integer networks validate every arc bound, integer conservation and wide-integer recomputation of
the objective. Coupled plant columns, shared terminal stock classes, minimum batches and equipment cycles
generally break pure network structure. Enumerate a small schedule family or fix evaluated batch choices
before continuous allocation. For a sparse candidate, recover a primal by solving the residual active
balances with reserved slack using the admitted smaller backend, or return the last independently feasible
schedule. Reject negative mass, shortages that hide violated obligations, and scaled arithmetic overflow.
Independently check unscaled balance, mode/lot integrality, axle payload and the physical calendar from the
original inputs. Replay the selected mode sequence from its initial configuration, paying every legal transition,
including return to a former configuration. Check transient material destinations, minimum runs and plant, crew,
loader, lab and shared modal windows in event order. Charge duties over the whole final-dray tour. Issue a
`PhysicalCalendarReceipt` only when this replay supports the executable schedule. The receipt type lives in
`fquarry-core::contract` (§16.4 `CampaignPlan.calendar_check` refers to it). At M1 the replay that issues it for a
campaign is `fquarry-plant::campaign::calendar` (WP-14/BD-031, INV-PLANT-4); from M2 this validator in
`fquarry-logistics` issues it for modal schedules (DESIGN). WP-21 (BD-045.02) owns `AllocationReceipt` at M2; the
WP-20 tabular balance binds only its `AllocationObjectiveRef` (§30.4). Label all LP duals as of the
relaxation or the fixed admitted sequence. A solver timeout can retain only an independently checked feasible
incumbent and its scoped bound.

Freeze the allocation objective with the graph cut, service commitments and target, allowed outside
supply, eligible lot/slot support, and treatment of shortage. Compare costs on that same service and
shortage basis. Bind any candidate exclusion to the relevant scope and proof under §30 G-TWIN-3.

For continuous minimization, `g=(U−L)/max(1 USD, |U|, |L|)` for admissible `U` and independently verified
lower bound `L` on the registered full problem. Aim for `g≤10⁻⁴`. An actionable integer schedule has its
own feasible cost `U_int`. Report `U_int−L` as the discrete gap bound in USD on the same objective.
Report `U_int−U` as the change against the reported continuous incumbent. An enumerated subset can
yield a feasible incumbent. A lower bound on that subset has only the subset's scope, unless exclusion
or relaxation evidence covers the omitted alternatives. Where full scope stays unresolved, return the
checked schedule and conditional bounds. Verify integer feasibility separately. ADJ-X4-2, X4 §2.2, B4 §6.8.

### 22.5 Invariants and guards

- **INV-LOGI-1** The physical movement carries immutable lot/origin, mode and windows to each custody
  and obligation transition. Recheck qualifying use in §18 at release or product/support change,
  including handling that can affect gradation. Model fines generation as reallocation among dry size
  classes, with measured spills or losses going to their own custody sink. Unsupported yard grades
  hold the affected use pending a lot-supported assessment or assay.
- **INV-LOGI-2** Railcar, tow, berth, track, bin and truck-out commitments use shared capacity on the
  same cut. Scheduled arrivals provision conditional stock and accepted arrivals enter on-hand once.
  Keep each set encumbered until the evidence supports its next origin availability. A future
  empty return can support conditional planning on an explicit schedule.
- **INV-LOGI-3** Internal transfer price changes leave same-basis external contribution invariant with
  identical physical, tax and outside transactions. Bind both entities' transfer facts and downstream
  lot ancestry to the §17 custody effect. Stage separate §25 economic effects for eligible inward
  freight, internal receivable/payable, external recognition and actual settlement on their own clocks.
  At M2 the Sim fold reconciles paired eliminations and remaining lot cost as `NotBookedInFA`.
  Use §39's separately qualified receipts for posted claims.
- **G-LOGI-1** An unknown through-leg excludes firm fulfilment. A public topology claim stays within
  the independently assessed segment/use support. A contract right can be unavailable despite topology.
- **G-LOGI-2** No grant from an invalid certificate. Each solver result declares feasible objective and
  bound, discrete feasibility and remaining gap before rank-sensitive use.
- **INV-LOGI-4** Firm schedules require a valid physical calendar. A reverse movement consumes a remaining
  eligible slice, the new tour and receiving capacity once, with original release and genealogy retained.
- **G-LOGI-3** Hold an infeasible mode sequence or unproved reverse custody. Return the first failed resource,
  disposition or evidence window.

### 22.6 Refusals

| Code | Exit | Trigger | Next command |
|---|---:|---|---|
| FQUARRY-REF-434 | 4 | Unproved right, handling or headroom | `fquarry logistics lane --id ID --as-of TIME` |
| FQUARRY-REF-435 | 8 | Independent allocation certificate fails | `fquarry allocate explain --receipt ID` |
| FQUARRY-REF-446 | 4 | Return evidence unresolved | `fquarry logistics returns --incident ID --as-of TIME` |
| FQUARRY-REF-455 | 4 | Missing supported supply or demand bounds (§30) | `fquarry allocate explain --receipt ID` |
| FQUARRY-REF-304 | 6 | Batch or terminal slot is spent (§33) | `fquarry plan check --ref ID` |

### 22.7 Verbs

```text
fquarry logistics lane --id ID --as-of TIME --show-assessments --json
fquarry logistics yard --terminal ID --window WINDOW --available-to-promise --json
fquarry logistics returns --incident ID --as-of TIME --json
fquarry allocate balance --network ID --use ID --scenario ID --as-of TIME --show-shortages --json
fquarry allocate explain --receipt ID --json
fquarry logistics reserve --batch ID --slot ID --expect-head DIGEST --mandate ID --json
```

Envelopes (`FMT-ENV-1`) encode exact `Money`, `Qty` and `ExactRatio` components via the §§9.4 and 12.4
decimal-string codec and return staged cost, lot-release and mode certificates, headroom by resource, decision
margin, outside supply, explicit shortage and `next_actions` with decisive right, load window or evidence. Sim admits
a modeled reservation within authority followed by the same custody kernel. Replay preserves original
dates. Shadow supports tenant history and private scenarios only. Reality has public candidate surfaces
and independently evidenced assessments. Carrier bookings and terminal systems have no execution path.
The return view shows authorized affected slices, reachable destinations, new custody events and outstanding
installed or disputed quantities. Shadow uses the tenant's admitted evidence and Replay preserves prior cuts.

### 22.8 Gates and kills

**TARGET · GATE-LOGI-01 (M0 exit, WP-10 / BD-021, and M2 capability, WP-21 / BD-045).** Require independent
`GateVerdict::Pass` for each stage. On M0 failure, `date moves (rerun the fixtures)`. The M2 capability fallback
is `KILL-LOGI-FIRM` (§§45.1, 45.3, ADJ-R1-2/3). Freeze DR1 conditional scenarios on explicit payable short-ton
assumptions at M0.
For KA-AGG-06 (DR1:337), reproduce source components
`12 + 1.20 + 8 + 3.20 + 6 = $30.40/st` versus `12 + 23 = $35/st` direct truck and $28/st local.
Then cap the local source and verify rail takes only feasible residual. Cap quantities (DESIGN fixture values,
registered by BD-021): at 1,000 payable st demand, uncapped local serves all for `1,000 × 28 = $28,000`; a 600 st
local cap sends exactly 400 st by rail, `600 × 28 + 400 × 30.40 = 16,800 + 12,160 = $28,960`; adding a 300 st rail
cap leaves 100 st on direct truck, `16,800 + 300 × 30.40 + 100 × 35 = 16,800 + 9,120 + 3,500 = $29,420`.
For KA-AGG-08 (DR1:340),
`($26 − $12) − ($23 − $12) = +$3/st` on the assumed affiliate alternative at equal service and tax
basis. Mutate only transfer price and verify consolidated invariance. For KA-AGG-38 (DR1:156),
`$3M/yr ÷ $4/st = 750,000 st/yr` at the same net margin. Mutate throughput and show signed cash change
and time basis. Throughput mutation (DESIGN fixture values): annual cash is `4Q − 3,000,000` $/yr, giving
−$600,000/yr at 600,000 st/yr, $0 at 750,000 st/yr and +$600,000/yr at 900,000 st/yr; the monthly basis is
`$3M/12 = $250,000/month` against `750,000/12 = 62,500 st/month`. ADJ-X2-3, ADJ-P-5, PX-AGG-18.

At M2 (WP-21 / BD-045), require exact dry/water closure and expected feasibility in `fquarry-logistics`
through three independent timed controls.
A synthetic 80-car train brings 100 st/car on a stipulated one-to-one payable/dry basis into an empty
7,000-dry-st bin. Unload two 4,000-dry-st waves. A 1,000-dry-st reclaim after both waves leaves 7,000 dry st
closing but breaches headroom by 1,000 dry st. The same eligible reclaim between waves yields a 7,000-dry-st
peak and passes. Repeat with the truck-out slot held and require the excess to stay in transit or be delayed
under the batch terms. In the late-train case, no stock can ship before acceptance. Test notice present and
absent under the fixture's rail terms, keep an empty set reserved until its next origin availability,
and hold a borderline lot on unsupported yard gradation. In the barge control,
cut allowable payload or unload time with low water and show delayed or unserved remainder at the last
mile. Include a ship-to-yard replay under GATE-TWIN-05, with historically correct North Troy, Dallas and
Frisco candidates and an alternate-feed removal/replacement test. ADJ-X6-5/6, B4 §§6.4, 6.8, C131–C132.

In the M2 transfer control, 100 payable st at $12/st original cost carry $2/st eligible inbound freight.
Sell 60 st and retain 40 st. At $15/st and $25/st internal transfer prices, require $840 in consolidated
cost of external sales, $560 in retained stock, and zero external cash from the intercompany transfer.
One $200 carrier payment enters cash only at settlement. Replay receipt and payment cuts and exact retry,
with unchanged lot ancestry and the `NotBookedInFA` disposition (§25, KAT-AGG-11).

**TARGET · GATE-LOGI-02 (M0 exit, WP-10 / BD-021, and M2 capability, WP-21 / BD-045).** Require independent
`GateVerdict::Pass` for each stage. On M0 failure, `date moves (rerun the fixtures)`. The M2 capability fallback
is `KILL-LOGI-SOLVER` (§§45.1, 45.3, ADJ-R1-2/3). Run 12/12 fixed tiny oracle families at M0 for signed balances,
ties, capacity, co-products, storage, batch, shortage, scales,
objective, infeasible routes, overflow and unbounded inputs. Compare exact integer solutions and checked
costs. These are B4 §6.8's twelve under the plan's names (B4 terms in brackets): signed balances, ties, capacity,
co-products [grade/co-product row], storage, batch, shortage [lost demand], scales [cost scale], objective [bounded
cash], infeasible routes [infeasible route], overflow and unbounded inputs [unbounded input]. BD-021 registers
each family's inputs, expected integer flows and cent objective, and refusal code in the trust root before the
stage runs (ADR-VERIFY-02, GATE-VERIFY-02 via BD-014). M0 reports the §22.4 gap `g` for every family (0 where
`U = L`) and tests the `g ≤ 10⁻⁴` boundary inside the scales family: at `U = $1,000,000`, `L = $999,900` gives
`g = 100/1,000,000 = 10⁻⁴` and passes, and `L = $999,899` gives `101/1,000,000` and fails (DESIGN).
At M2 (WP-21 / BD-045), extend the certification on `fquarry-logistics` solver admission.
For dense scaling see `planning/brenner/deliverables/scripts/x4_b4_audit.py` §8
(`rows × cols × 8 bytes`, approximately 5.1 GiB of dense coefficients for the 30-day FA-1 example).
An admitted continuous sparse result requires `g≤10⁻⁴` ($100 at a $1M denominator) and a valid primal
in original units. The discrete solution must preserve hard constraints and fit the registered margin
after its gap. Include a rounding adversary with two products trying to spend the last truck slot.
For a synthetic 100-dry-st service target with admissible $5/st and $8/st lanes of sufficient capacity,
an $800 lower bound derived on the $8/st lane alone fails for the full graph, whose best cost is $500.
Verify the $800 schedule separately and withhold whole-graph optimality absent a compatible bound.
ADJ-X4-2, X4 §2.2, B4 §6.8.

Run KA-AGG-17 at the calendar boundary. In the synthetic 8 h shift at 100 dry st/h, the relaxation yields
800 dry st against 400 dry st demand in each mode. A 2 h A→B change leaves 600 dry st. A 2 h B→A reset
leaves 400 dry st at most. The verifier accepts the supported two-mode 600 dry st plan, rejects the relaxed
calendar, checks crew, loader and lab contention, and retains the certified schedule and scoped bound on timeout.

**Quality reverse-flow control (GATE-QUAL-03, M2 capability, §18.8).** In KA-AGG-28, two impacted blends sum to
120 dry st (70 shipped and 50 held), with an independent clean 20 dry st excluded. Return 10 dry st and assumed
2 st water to a held bin on a new movement. Rework to 8 requalified dry st and 2 st water plus 2 dry st to its
named disposal sink. Verify component closure and exact retry, while 60 dry st remains installed and the
original release and delivered trace remain. Reject a second return of that exhausted slice. Reclassify the same
incident with exculpatory evidence and preserve all intervening observed movements.

**KILL-LOGI-FIRM** False service certification or missing rights disable firm coverage for the affected
lane. Retain dated candidate maps, conservative stock and a single verified existing schedule where
available. **KILL-LOGI-SOLVER** Failed proof or unsupported rank falls back to a capped admitted solve
or the independently feasible schedule with conditional bounds and explicit shortage.

### 22.9 OPEN

| ID | Owner | Deadline | Fail-closed default |
|---|---|---|---|
| OPEN-LOGI-1 | Terminal and transport leads | M2 | Keep candidate lane until rights and handling are proved. |
| OPEN-LOGI-2 | Controller and regional planner | M2 | Cost sensitivities pending authorized terms. |
| OPEN-LOGI-3 | Solver and verification leads | M2 | Cap shared solves. Hold unproved schedules. |

### 22.10 What it does not claim

A case-replayed yard shows a dated topology and test outcome. A through-lane scenario carries the
explicit timetable, availability, cost and support assumptions used to balance it. Public rail lines,
port statistics and cost models leave current tariffs, usable capacity, shipper traffic and terminal
contracts unresolved where independent service evidence is absent.

```PART-REGISTERS
ADR-MAINT-01 | Couple work windows and equipment availability to the joint slate | §19.3
ADR-MAINT-02 | Bind condition, wear and reliability to the local asset and operating regime | §19.3
ADR-MAINT-03 | Set distinct matched meter, fleet and duty cost boundaries | §19.3
ADR-MAINT-04 | Charge selected mode transitions to the occupied work calendars | §19.3
ADR-PROC-01 | Carry purchase commitment, acceptance and cash on one operating horizon | §19.3
ADR-DISP-01 | Track the offered trip from first required staging through return | §20.3
ADR-DISP-02 | Admit reservation and custody against the same durable company cut | §20.3
ADR-DISP-03 | Separate reclaimable stock and future promises from dated lot release | §20.3
ADR-HAUL-01 | Check legal payload and use on the complete directed vehicle route | §20.3
ADR-HAUL-02 | Price actual cycles on the contract and payer basis | §20.3
ADR-HAUL-03 | Bind driver duty and carrier applicability to the complete tour | §20.3
ADR-MKT-01 | Separate qualified reach, conditional fulfilment and own decisions | §21.3
ADR-MKT-02 | Build demand from dated schedules and support-typed public vintages | §21.3
ADR-MKT-03 | Attach terms, releases, delivery and settlement to one opportunity | §21.3
ADR-MKT-04 | Bound own-price response and abstain on unresolved comparisons | §21.3
ADR-MKT-05 | Attach the floor to the feasible joint commercial package | §21.3
ADR-MKT-06 | Carry dated receivable lifecycle and common-risk exposure | §21.3
ADR-MKT-07 | Link incident remedies to original delivery slices | §21.3
ADR-WALL-01 | Enforce purpose and provenance across commercial data flows | §21.3
ADR-WALL-02 | Isolate authorized diligence and retain own-transaction purpose | §21.3
ADR-LOGI-01 | Certify through service with current segment, eligibility and rights evidence | §22.3
ADR-LOGI-02 | Track batch timing, shared yard capacity and lot custody | §22.3
ADR-LOGI-03 | Price each modal service and contract commitment on its own basis | §22.3
ADR-LOGI-04 | Admit solvers by structure with independent primal and bound checks | §22.3
ADR-LOGI-05 | Replay chosen calendars and certify reverse custody as new movements | §22.3
INV-MAINT-1 | Preserve service, condition and deferred work across horizons and retry | §19.5
INV-MAINT-2 | Account once for usage, parts and time on matched support | §19.5
INV-MAINT-3 | Enforce labor, stock and equipment availability before scheduling | §19.5
INV-MAINT-4 | Charge transition occupancy and prove mechanical, worker and workplace predicates | §19.5
INV-PROC-1 | Allocate each commitment to one plan and admit only accepted slices | §19.5
INV-DISP-1 | Preserve raw readings and correct tickets by a single linked delta | §20.5
INV-DISP-2 | Encumber once and spend each authorized partial once per EffectTransitionKey | §20.5
INV-DISP-3 | Retain the offered cohort across waiting, rejection and abandonment | §20.5
INV-DISP-4 | Distinguish reclaim, capacity and lot release under one effect | §20.5
INV-DISP-5 | Bind the dispatch evaluation to its roster, design basis and achieved information | §20.5
INV-HAUL-1 | Every firm movement has evidenced legal and eligible round-trip service | §20.5
INV-HAUL-2 | A firm tour binds qualified driver and full dated duty state | §20.5
INV-MKT-1 | Retain distinct commercial measurands and bind firm release predicates | §21.5
INV-MKT-2 | Count distinct business events once on their own opportunity and cash grains | §21.5
INV-MKT-3 | Carry common-risk exposure, dispute, recovery, allowance and cash separately | §21.5
INV-MKT-4 | Apply the floor to the feasible package over its commitment horizon | §21.5
INV-MKT-5 | Track incident remedies by affected slice and reverse its revenue at most once | §21.5
INV-WALL-1 | Refuse non-public rival data outside an admitted transaction clean room | §21.5
INV-WALL-2 | Confine agent control to one firm in operator benchmarks | §21.5
INV-LOGI-1 | Preserve origin, lot, mode and use through custody and release | §22.5
INV-LOGI-2 | Count shared equipment and yard capacity and accepted arrivals once | §22.5
INV-LOGI-3 | Preserve external consolidated contribution under internal markup edits | §22.5
INV-LOGI-4 | Bind firm schedules and new reverse flows to a checked physical calendar | §22.5
G-MAINT-1 | Bound or refuse a condition claim outside demonstrated support | §19.5
G-PROC-1 | Hold unmatched settlement and retain dated commitment exposure | §19.5
G-HAUL-1 | Treat vehicle and road restrictions as hard constraints | §20.5
G-HAUL-2 | Conditional service for missing driver evidence and refusal on a supported breach | §20.5
G-DISP-1 | Tie producer savings to a verified cash or sales event | §20.5
G-DISP-2 | Withhold firm ATP while reclaim or lot release evidence is missing | §20.5
G-MKT-1 | Verify recovery rights, remittance allocations and authorized remedy | §21.5
G-WALL-1 | Check non-own bidder count and reconstruction risk before pricing joins | §21.5
G-WALL-2 | Stop prohibited rival or downstream flows and review external artifacts | §21.5
G-WALL-3 | Enforce live deal scope, output review and lifecycle against inherited predicates | §21.5
G-LOGI-1 | Exclude unresolved through service from firm fulfilment | §22.5
G-LOGI-2 | Require separately valid continuous and discrete solver evidence | §22.5
G-LOGI-3 | Hold infeasible sequences and unproved reverse flows | §22.5
FQUARRY-REF-430 | Condition, meter or denominator support missing, exit 4 | §19.6
FQUARRY-REF-431 | Asset wear limit, invalid work window or missing parts, exit 3 | §19.6
FQUARRY-REF-432 | Road load or return breaches supported route rule, exit 3 | §20.6
FQUARRY-REF-433 | Haul term or payer evidence missing, exit 4 | §20.6
FQUARRY-REF-434 | Transport right, handling or batch headroom unresolved, exit 4 | §22.6
FQUARRY-REF-435 | Allocation certificate fails independent check, exit 8 | §22.6
FQUARRY-REF-441 | Procurement acceptance or match unresolved, exit 4 | §19.6
FQUARRY-REF-442 | Driver qualification, duty or applicability unresolved, exit 4 | §20.6
FQUARRY-REF-443 | Tour breaches an applicable driver rule, exit 3 | §20.6
FQUARRY-REF-444 | Reclaim or future lot evidence unresolved, exit 4 | §20.6
FQUARRY-REF-445 | Requested effect exceeds evaluation design, exit 4 | §20.6
FQUARRY-REF-446 | Reverse custody or acceptance unresolved, exit 4 | §22.6
FQUARRY-REF-701 | Non-public competitor signal outside an admitted deal clean room, exit 7 | §21.6
FQUARRY-REF-702 | Joint pricing, prohibited tracking/training or signaling, exit 7 | §21.6
FQUARRY-REF-703 | Proposed Sim package breaches own-side floor, exit 3 | §21.6
FQUARRY-REF-704 | Real quote, bid or price prescription outside scope, exit 7 | §21.6
FQUARRY-REF-705 | Requested above-floor response or share claim lacks support, exit 4 | §21.6
FQUARRY-REF-706 | Suppression, tenant or downstream lineage failure, exit 7 | §21.6
FQUARRY-REF-707 | Unresolved receivable recovery, discharge or remedy evidence, exit 4 | §21.6
GATE-MAINT-01 | Matched usage and demand charges, stock cover, shared availability and exact service retry | §19.8
GATE-MAINT-02 | Paired wear or outage value and fidelity promotion under budget | §19.8
GATE-PROC-01 | Procurement match, single plan allocation and maintenance-to-liquidity lifecycle | §19.8
GATE-HAUL-01 | FHWA parity in both rounding directions and the tandem exception on fixture and runtime paths | §20.8
GATE-HAUL-02 | Verify complete wedge tour with driver qualification, duty and dated applicability | §20.8
GATE-DISP-01 | Deployed reclaim, proactive promise and reservation-through-fulfilment with partial retry | §20.8
GATE-DISP-02 | Estimand-bound simulated paired offered-load and physical cycle contrast | §20.8
GATE-WALL-01 | Reject prohibited commercial input, training and publication paths | §21.8
GATE-MKT-01 | Paired economic value, non-inferiority and separate abstention coverage | §21.8
GATE-MKT-02 | Delivered and price-volume fixtures plus own forecast monitor | §21.8
GATE-MKT-03 | Receivable lifecycle, group exposure, dated liquidity and continuation marks | §21.8
GATE-LOGI-01 | Landed cost, batch custody and FA-2 rail/yard replay | §22.8
GATE-LOGI-02 | Integer oracle, continuous bounds and discrete capacity controls | §22.8
KILL-MAINT-PROMOTE | Failed M1 exit holds asset/work and moves date, M2 can retain proved T0 | §19.8
KILL-HAUL-LEGAL | False legal approval suspends certificate regime and retains candidate map | §20.8
KILL-DISP-SERVICE | Service failure retains independently proved FIFO or parent path and withholds the claim | §20.8
KILL-MKT-8Q | Reject calendar-infeasible market gate and retain publisher-support monitors | §21.8
KILL-WALL-LEAK | Disable leaking feature path and retain separate authorized surfaces | §21.8
KILL-MKT-RESPONSE | Retain cost-floor check, comparator and bounded abstention on failure | §21.8
KILL-LOGI-FIRM | Keep a candidate map or verified schedule when service cannot certify | §22.8
KILL-LOGI-SOLVER | Unproved ranking falls back to checked feasible schedule and bounds | §22.8
OPEN-MAINT-1 | Reliability lead at M2, matched wear, downtime and service histories | §19.9
OPEN-MAINT-2 | Fleet and controller leads at M2, metered duty and tariff evidence | §19.9
OPEN-HAUL-1 | Geo and road rules leads at M1, local postings, equipment and route rights | §20.9
OPEN-DISP-1 | Dispatch lead at M1, witnessed whole-cycle coverage | §20.9
OPEN-HAUL-2 | Carrier desk and controller at M2, own rate and capture evidence | §20.9
OPEN-MKT-1 | Own desk and assurance lead at M2, own-price variation and outcomes | §21.9
OPEN-MKT-2 | Demand lead at M2, alignment and validation at decision support | §21.9
OPEN-WALL-1 | Counsel and release owner at M2, commercial lineage and publication disposition | §21.9
OPEN-LOGI-1 | Terminal and transport leads at M2, dated rights and handling evidence | §22.9
OPEN-LOGI-2 | Controller and regional planner at M2, tariff, fee and commitment evidence | §22.9
OPEN-LOGI-3 | Solver and verification leads at M2, verified discrete schedule and bound | §22.9
KA-AGG-01 | Matched-use delivered cost race on a true cycle basis | §21.8
KA-AGG-03 | Price and volume tradeoff with stranded shift step | §21.8
KA-AGG-06 | Rail-yard delivered cost and local/remote truck comparators | §22.8
KA-AGG-08 | Affiliate sourcing gain invariant to ledger transfer price | §22.8
KA-AGG-10 | Dispatch pilot payable-hour capture and recurring cash | §20.8
KA-AGG-12 | True-cycle haul cost at three distances | §20.8
KA-AGG-13 | Gross wait cost without automatic producer capture | §20.8
KA-AGG-22 | Driver duty, vehicle swap, empty return and short-haul applicability | §20.8
KA-AGG-23 | Term sale, debtor cap, partial payment and scoped recovery | §21.8
KA-AGG-24 | Joint commercial package floor and cash-branch controls | §21.8
KA-AGG-25 | Procurement delay, match, unique allocation and dated cash | §19.8
KA-AGG-38 | Annual yard break-even at declared margin | §22.8
```
