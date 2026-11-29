# B6 — The national and metro twin

| Field | Record |
|---|---|
| Pass | B6 · The national and metro twin |
| Pane | `cod_1` · `RS-20261128-how-should-frankenaggregates-b` · wave 2 |
| Pivotal question | PU-3 · How much of U.S. aggregate supply, demand and delivered reach can free data identify, at what support, and with which independent tests? |
| Inputs read | `intake/MO-PASS-B1-B8.md`, `intake/question_of_record.md`, MOR_CASE decision contract, Verification Ledger, Parts A and E–I (B6 rows), R6a/R6b and R8 (spine, public data, industry anchors and backtests), R1 (Claim and forecast), R7 (demand and freight), B1/B3/B4/B5 integration sections. |
| Commits checked | `franken_mining@f3134cb2` Claim contract and representation; `franken_networkx@16d42659c` nearest-source and integer flow interfaces. Source inspection only. |
| Beads filed | `H-B6-A bb-km6` · `H-B6-B bb-9z4` · `H-B6-C bb-9ku` · `H-B6-D bb-l0k` |
| Label legend | **FACT** checked in a primary source or reproduced. **DESIGN** proposed contract. **HYPOTHESIS** falsifiable. **TARGET** future measurable gate. **OPEN** unresolved with a default. **[U]** primary source or result unverified. |
| Units and as-of | Access 2026-11-28 unless stated. `t` = metric tonne. `st` = U.S. short ton = 0.90718474 t. `h` = hour with basis attached. `M` = million. `pp` = percentage points. Prices use USD and explicit mass and freight bases. State source “tons” retain their original unit code pending proof. |

## 0. Verdict

- **DESIGN** Build one evidence spine with two views. The national view rolls up observed records and estimated balances at their support.
  FA-5 adds source gates, product/use qualification and multimodal entry points for one pilot metro. A metro demand boundary selects
  destinations. Its eligible sources can lie beyond that boundary.
- **DESIGN** Adopt D's publication rule, C's topology and B's conditional sampling. A real-world action comparison needs either a
  certified bound with a positive decision margin on all admitted worlds, or an explicit indeterminate result with flipping evidence.
  The gym may use a model-generated value in a sealed world. It carries the generator and uncertainty family in its receipt.
- **FACT** The pinned MSHA Census reproduces 4,334 Stone and 6,029 SandAndGravel active/intermittent IDs. The portable flag applies to
  24.43% and 49.15%, respectively. An ID may represent an operation, facility or portable unit. U.S. Geological Survey (USGS) annual
  estimates share MSHA hours for some nonrespondents. E023, E718–E721, E735.
- **FACT** The PA public workbook supports a narrow, diagnostic hours–output test. Fifty-one exact-name/county candidate links across
  29 counties yielded 40.09% held-county WAPE with an hours ratio versus 64.61% with a flat-volume baseline. Match selectivity,
  reporting grain and a workbook reconciliation discrepancy keep this below production qualification. E905–E907, §3.3.
- **FACT** A historical Oklahoma quarry supplied a Dallas-area rail system. The June 2026 Texas concrete catalog has a dated
  North Troy entry. The two sources support an as-of lane fixture and a catalog lookup. A present lane, its flow and its terms
  require their own evidence. E701, E785, E870, E1030–E1031.
- **TARGET** Close one DFW evidence loop before expanding detailed metro coverage. Start report mirroring and the statistical
  forecast tape early. Qualify numeric claims separately at the site, county, metro, state and nation supports.

## 1. The paradox in your terms

**FACT** The public observations are upstream and downstream of the decisions that matter. An annual statewide total of
mine-origin material is compatible with multiple allocations across sources, saleable grades, destinations and quarters.
A current MSHA point places an operation approximately. It does not settle which gate can load a public road, how much capacity
is currently available, or which latent grades may substitute. Even several synchronized state and freight margins do not usually
close the customer and destination balance. E023, E724–E725, E735, E740, E795–E801.

**DESIGN** Split identity, activity, feasibility, economics and decision evidence. A company filing can establish legal
control at a date. A DOT record can support one material and use. A road graph can support a modeled trip. None of those
supports establishes site output, realized loads or current customer terms. Use the weakest applicable support on each derived claim.

**DESIGN** Recode “the twin” as a set of public observations, competing resolutions, conditional worlds and specified questions.
The test of detail is whether it changes the evidence needed for a specific decision. The test of honesty is whether a compatible
alternative reverses that decision, and whether the model can expose it before publication.

## 2. Hypotheses

| Hypothesis | Claim and origin | Mechanism | Sharp falsifier | Expected evidence | Cheapest discriminating test |
|---|---|---|---|---|---|
| H-B6-A · point rake (baseline) | National hours allocated to a single site inventory can support metro choices once state totals reconcile. `origin: proposed` | Distribute each state × class total by hours, choose nearest qualified point, then use the resulting residual as flow. | One pair of feasible assignments has identical released observations and opposite decisions. | Stable action within the released margins. | Two sites, constant state total and hours, alternative assignments, one rail option. |
| H-B6-B · transferable posterior | Annual output distributions learned from independent state reports can support metro decisions through pooled draws. `origin: proposed` | Hurdle + log productivity by source class, random effects and shared shocks, fitted on grouped reports. | Measurement-aligned external block materially underperforms, or a plausible observationally equivalent prior reverses the action. | Held-state coverage and incremental predictive skill plus stable rank under admissible priors. | Join one state with high-specificity names, hold out counties, and reweight the two feasible worlds. |
| H-B6-C · metro topology | A dated graph identifies useful source eligibility and route constraints even where flows remain unresolved. `origin: proposed` | Start with physical source, gate and use-specific approval records, then connect directed truck, rail and water paths. | A source known to serve the market disappears at the administrative boundary, or distance admits a disqualified source. | Historical cross-boundary transfer lane and qualified route checks independent of the graph builder. | Read the Dallas case and a dated TxDOT catalog. Exercise a minimal gate/qualification control. |
| H-B6-D · robust decision bounds | Public observations can support some metro action comparisons across all admissible worlds, with named ambiguity where they flip. `origin: third_alternative` | Search and retain extremal assignments under common observation constraints. Certify bounds on each action difference, including source and flow uncertainty. | Exact enumeration finds an omitted flip, or the design cannot resolve enough preregistered metro decisions at acceptable loss. | An exact small-world oracle, witnessed flips, and independent blocks with measured decision coverage. | Compare exact endpoints, posterior weighting and a tighter evidence restriction on the same small problem. |

## 3. Tests, refuter-first

### 3.1 A and D · equivalent public observations, opposite actions

**FACT, synthetic execution.** The two source identities and annual labor observations stay fixed at 10,000 operator h each.
Both worlds have a state observation of 60,000 st of production in the test quarter. Each site can produce 20,000–40,000 st
that quarter. Only site A qualifies at the metro destination. Demand there is fixed at 35,000 st per quarter. A rail option
costs $18,000 per quarter and saves $3/st against emergency supply on each uncovered st. Its capacity covers all such shortfall
in this fixture. The arithmetic assumes a common FOB and rail cost basis embedded in the $3/st difference.

| Assignment | Site A / site B production | Rail net value, USD per quarter | Best action |
|---|---|---:|---|
| Low A | 20,000 / 40,000 st per quarter | +$27,000 | Buy option |
| Equal-hours rake | 30,000 / 30,000 st per quarter | −$3,000 | Decline |
| High A | 40,000 / 20,000 st per quarter | −$18,000 | Decline |

**FACT, derivation.** The exact bound is [−$18,000, +$27,000] because the expression
`3 USD/st × max(0 st, 35,000 st − local_qualified_output) − 18,000 USD` is monotone in local output.
It crosses zero at 29,000 st per quarter. Enumeration at 1,000 st increments confirms both endpoints and yields 9 positive,
1 tied and 11 negative values across 21 grid points. These counts describe the grid only.

**FACT, synthetic execution.** On just the two endpoint worlds, putting 90% mass on low A produces expected gain +$22,500 per
quarter. Putting 10% there produces −$13,500 per quarter. Both weights reproduce all observation constraints in the fixture.
They falsify a posterior-only publication rule. The stronger inference that *no useful bound exists* is also false here.
A verified 31,000 st lower bound on qualified local supply reduces maximum gain to −$6,000 per quarter.
A verified 25,000 st upper bound raises minimum gain to +$12,000 per quarter, all else held fixed. These are examples of
what evidence changes the decision. They carry no DFW probability or value claim.

**FACT, provenance check.** USGS's published time-series methodology uses MSHA worker hours to estimate output of annual
nonrespondents. The Q2 2026 quarterly MIS describes a limited voluntary sample, projections and revisions. Its sample
method description does not specify which cells or vintages are independent of those annual inputs. Therefore a match to
MSHA-informed published mass, including years withheld only by date, cannot prove the hours converter against real output.
It can still test prediction of the named published series. E735, E740.
[USGS time series](https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use),
[Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf).

### 3.2 C · independent evidence on the source universe, eligibility and lane

| Check and attempt to refute | Primary result and design consequence |
|---|---|
| **FACT** Census at registration grain. Could every ID be one physical source? | MSHA Nov. 27 files, 92,143 rows. Of the active/intermittent IDs, Stone 4,334 includes 162 facilities and 108 underground operations. S&G 6,029 includes 23 facilities. Portable flags 1,059/4,334 and 2,963/6,029. Stone has 736 dimension-stone SIC 1411 records. Both commodity classes include rows with at least one coordinate empty (14 Stone, 43 S&G under the parser's empty-string rule). USGS MCS 2026 separately estimates 3,500 crushed-stone quarries and 6,500 construction S&G pits for 2025, plus distribution yards. E023, E717–E722, E951–E952. [MSHA Mines](https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip), [MCS stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf), [MCS S&G](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf). |
| **FACT** Could EPA FRS be a deterministic MSHA foreign key? | Rhode Island FRS snapshot has 32 program acronyms, zero `MSHA`, and 16 distinct registry IDs with SIC 142x/144x. This checks RI only. EPA facility and program records are air/water and regulatory evidence attached by their own keys. Spatial/address proximity is a candidate match. E757–E758. [EPA FRS RI](https://ordsext.epa.gov/FLA/www3/state_files/state_combined_ri.zip). |
| **[U]** Can OSM close inventory counts? | E761's dated result is 19,032 U.S. quarry ways and relations, 2,927 tagged resource, 1,104 operator and 3,410 name. The historical public Overpass request returned HTTP 406 in this pass. Treat all four counts as context. OSM's primary copyright notice verifies ODbL. No default-core coverage or identity assertion depends on this source. E761–E763. [OSM licence](https://www.openstreetmap.org/copyright). |
| **FACT** Could a metro be compiled by retaining source counties inside its CBSA? | In the 2014 complaint ¶¶14, 23–24, Dallas buyers could use rail yards or a Bridgeport quarry depending on destination. The complaint describes typical quarry-to-yard lengths of 100–200 miles and yards handling 75–100-car trains. The proposed judgment §II.D ties Mill Creek, OK's North Troy asset to Dallas and Frisco yards, including cars used on that connection. These named cross-border assets falsify source clipping for the historical product/use case. The complaint's ranges are contextual, not these routes' measured distances or capacities. E785–E786, E1030–E1031. [Complaint](https://www.justice.gov/atr/case-document/file/502356/dl), [Proposed judgment and CIS](https://www.govinfo.gov/content/pkg/FR-2014-07-09/pdf/2014-15959.pdf). |
| **FACT** Could address or shortest path imply qualification? | June 30, 2026 CRSQC p. 2 retains project-level checks for unrated requirements. Its table lists North Troy with producer code `0050448` and material codes `019, 061`. Record catalog, use, test revision and identity proof separately. E390 PARTIAL remains edition-specific. Use the June concrete edition's RSSM and the June bituminous edition's dated fields where applicable. E700–E701, E869–E870. [TxDOT concrete catalog](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf), [TxDOT bituminous catalog](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf). |
| **FACT** Is the current controller a historical legal parent? | The Nov. 27 Mines file still labels 57 active/intermittent IDs with controller “Summit Materials LLC.” The closing filing places Summit under Quikrete on 2025-02-10. Both records can be true about different relationships. For Arcosa, the merger subsidiary merged into Arcosa on 2026-10-23 and Arcosa survived as a wholly owned subsidiary of CRH Americas. Apply E775 CORRECTED/E021 at the legal-entity layer. Map individual assets only with scoped evidence. E744, E774–E775, E1054. [Summit closing exhibit](https://www.sec.gov/Archives/edgar/data/1621563/000095010325001807/dp224739_ex9901.htm), [Arcosa Form 8-K](https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm). |

**FACT, synthetic control.** The 8-mile candidate is disqualified. The other candidates are a 24-mile qualified local route or an
11-mile qualified last mile from a hypothetical transfer yard. The qualification filter changes the set and the local boundary
drops the yard-fed alternative. The toy ranks specified last-mile distances. No combined rail-truck cost or legal truck path was
verified. The Dallas complaint is a historical challenge case. A 2026 complete gate-level graph and route validation remain open.

**FACT, pinned code.** `git show 16d42659c:crates/fnx-algorithms/src/lib.rs` lines 1883–1935 uses zero source offsets and a
1.0 default for absent, invalid or negative weights. The integer flow interface at
`crates/fnx-algorithms/src/network_simplex_int.rs:779–811` takes signed node demands, integer capacities/weights and
returns status, cost and flows. Validate edge inputs before routing. Use explicit start offsets and B4's typed directed graph.
Supervision, build admission and numerical verification stay with B1/B4. E557, E560, E562.

### 3.3 B · estimate labor productivity only at its measured support

**FACT** MSHA annual field definition names coal production. It does not report aggregates tons. State return quantities are
collected by a different reporting pathway from USGS's imputation. A compatible production observation still needs the
same output basis, operator/time window and physical support as its MSHA predictor. One company may contribute to multiple
agencies, so “independent” here means measurement procedure/lineage separation, then an explicit correlation check.
E724–E729, E905–E907, E911–E915, E920–E921.
[MSHA field definition](https://arlweb.msha.gov/OpenGovernmentData/DataSets/MineSProdYearly_Definition_File.txt).

| Source | Lowest usable test support now | What this pass checked |
|---|---|---|
| Virginia Energy DMM | Annual permit once the year, commodity, reporting basis, unit and operator/contractor hours are resolved. | Official state page and reporting brochure establish a state annual-report collection. Fetched `Production.xls` (2,683,392 bytes, SHA-256 `f8104dc3…`). VA's agency newsletter explicitly uses short tons for its 2024 annual summary. Workbook row reconciliation and permit-to-MSHA holdout remain open. E911–E915. [DMM data](https://energy.virginia.gov/mineral-mining/mineralmining.shtml), [DMM 2024 statistics](https://energy.virginia.gov/mineral-mining/documents/NEWSLETTER/DMMNewsletter_July2025.pdf). |
| Pennsylvania DEP | Annual permit or flagged multi-permit measurement group. | Retrieved report and workbook. Summary lists 898 reporting mines for 2025 versus 603 for 2024 after adding small noncoal mines. Parsed 898 permit rows (847 positive), summing 103,947,203 source tons versus 103,945,203 source tons in the summary. Keep the 2,000-source-ton delta unresolved. Equal county/company/mineral/tons/explosives/people/hours flags produced six groups of two rows, a 329,481-source-ton sensitivity if every flagged pair shared one measurement. Gettysburg Quarry and Gettysburg Quarry North each list 193,414 source tons and 9,761 h under different permit IDs. Flag identity and measurement supports separately. E905–E907. [PA permit workbook](https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx), [PA summary](https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsStatewideProductionSummary.pdf). |
| Oklahoma DOM | Annual county × material where available with units and coverage. Company/permit only in files listing that grain. | 2020 company/county source reports Coleman permit LE-1170 at 1,977,720 source tons. 2025 state summary reports 47,873,858 limestone and 23,080,849 S&G source tons under “Products Mined.” Hold at native units and that production definition pending reconciliation. Latest county rows, operational crosswalk and any assumption that all limestone is construction aggregate remain open. E920–E921. [2020 detailed report](https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2020_oklahoma_minerals_production_by_county_product_and_company.pdf), [2025 summary](https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf). |

**FACT, exploratory county holdout.** Restricted PA to 284 positive rows in six rock categories with positive state hours,
unique normalized county/name and no repeated-fingerprint ambiguity. Required a unique PA exact county/name match within
nonportable MSHA crushed-stone SIC rows with positive 2025 hours. That yielded 51 links in 29 counties, only 34.04% of the
candidate rows' output by weight (51/284 rows = 17.96%). No tonnage or hours magnitude enters the join. The raw ratios
P10/median/P90 were 4.13/12.75/22.75 PA source tons per MSHA operator h. Median PA hours/MSHA hours was 0.827.
For each held county, train on the other candidate counties. WAPE is sum of absolute permit errors divided by sum of observed
permit tons on the linked subset. Simple pooled ratio `Σ source tons / Σ operator h` gives 40.09%, versus 64.61%
for the training mean per permit. A fixed national prior converted *conditional on PA tons being short tons* yields 40.90%.
This is evidence for hours as a feature and against a precise state/site converter. The candidate links were not manually adjudicated.
Current MSHA names and 2025 hours make this a retrospective diagnostic. The sample cannot qualify any county as a whole or
demonstrate transfer to another state.

**FACT, prior arithmetic.** `2025 MinesProdYearly` summed by mine over operator subunits before joining the current Canvass/SIC
fields. The 99,410,121 h crushed-stone SIC denominator and 66,780,452 h broad S&G denominator are reproducible. On MCS 2026
numerators, `1.5 billion t × 72% / 99,410,121 h = 10.86 t/h = 11.98 st/h` and
`870 million t / 66,780,452 h = 13.03 t/h = 14.36 st/h`. Using the MIS's 923 million t yields 13.82 t/h
(15.24 st/h). These rounded industry ratios seed weak priors only. Reporting, construction-use share, classification, captive-use and
contractor coverage can shift them. They are output per labor hour, with a different denominator from plant design throughput in t/h
of operation. E017, E727, E729, E945–E950.
[MSHA yearly](https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdYearly.zip),
[MCS stone](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf),
[MCS S&G](https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf),
[Q2 2026 MIS](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf).

### 3.4 Demand and reconciliation traps

**FACT, workbook independently parsed.** In USGS Table 4 (2022), sum numeric state end-use component rows, omit each
“Total or average” row and preserve W as suppressed. The numerators and denominators are metric tonnes. The resulting
stone mix has 33.77% unspecified-reported and 25.29% unspecified-estimated (59.06% combined, 43 W component cells).
S&G has 22.66% and 53.39% (76.05% combined, 20 W component cells). E738's rough percentages convey the same scale.
The frequently quoted ≈58–75% uses rounded shares and possibly a differing denominator. These percentages describe pooled
numeric rows for one year. They do not apply to each state or each quarter. The model keeps unspecific mass unspecific.
[USGS workbook](https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/USGS_Aggregates_Data-1971-2023.xlsx).

**FACT, vintages.** E017's 870 million t MCS and 923 million t MIS estimates for 2025 S&G differ by 53 million t,
6.09% relative to MCS. E945–E947's 2025 MIS lines report 1,480 million t stone, 923 million t S&G and
2,400 million t combined (published rounded total). Use separate observation constraints and an explicit discrepancy field.
Applying the MCS construction-use share to the MCS stone numerator, (1,500 million t × 72% + 870 million t) ÷
341.785 million people is an approximate 5.71 t/person-year (6.29 st/person-year) **origin-output** proxy. E976's
MIS all-product 7.02 t/person-year (7.74 st/person-year) is a different basis. Both can inform a prior scale. Neither supplies
county placement demand or proves a metro deficit. E017, E650–E656, E945–E950, E976.
[Census vintage 2025](https://www2.census.gov/programs-surveys/popest/tables/2020-2025/state/totals/NST-EST2025-POP.xlsx).

**FACT, reproducibility.** Ran `python3 -I planning/brenner/deliverables/scripts/b6_twin_refuters.py --snapshots /Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/cod_1/b6.XG2KTFpU`.
Exit 0. Stdout `refuters-verified.stdout` is in that directory and includes SHA-256 receipts for the five machine-read snapshots.
The only evaluated thresholds are synthetic checks and descriptive primary-source diagnostics. The remaining numbered gates are proposed.

## 4. Self-attack

**HYPOTHESIS against D.** A robust twin can be robust only to the worlds somebody remembered to include. A single omitted plant
classification, alternate gate, correlated storm or drawdown from yard stock can make a positive lower bound meaningless.
A witness search that returns two comfortable cases supplies an inner range. A solver may safely call a bound only when a valid
outer relaxation or exact discrete enumeration covers every admitted world and an independent checker validates it. Otherwise
return the found alternatives and an unresolved bound. Report exactly which assumption drives the result.

**DESIGN** Require each priority decision to survive an adverse world family with a physical or reporting mechanism and an
explicit unknown-supply or missing-observation alternative. Withhold lane and qualification evidence blocks for the replay.
A broad family can abstain on every meaningful action. Test action coverage and material value together against a simple
public baseline on all prespecified blocks, including abstentions and outcomes that fail to resolve. Maintain an explicit calendar
the model cannot shorten by skipping hard cases.

**Abandonment observation.** Any independently reproducible omitted feasible flip above the registered loss tolerance suspends
the affected action family immediately. If, after the single pilot revision defined in §6.9, fewer than 24/30 DFW blocks are
actionable or fewer than 20/30 materially beat the baseline, abandon the metro decision engine as the default release surface.
Keep the spine, observed catalogs, descriptive bands and sealed gym use. The fallback does not inherit the rejected decision claim.

## 5. Verdicts and bead updates

| Hypothesis | Verdict | Role in the plan | Bead | Description state |
|---|---|---|---|---|
| H-B6-A | **KILL** | Retain raking as an explicit comparator and aggregate accounting check. | `bb-km6` | `killed`, `high` confidence |
| H-B6-B | **DOWNGRADE** | Use hours as a useful feature and pooled posteriors as conditional draws. Require independently validated transfer and keep structural alternatives outside posterior weights. | `bb-9z4` | `downgraded`, `medium` confidence |
| H-B6-C | **SURVIVE (amended)** | Resolve eligibility and reachability, preserving outside sources and dated unknowns. Historical topology and documented constraints qualify for their own supports. | `bb-9ku` | `survived`, `medium` confidence |
| H-B6-D | **SURVIVE (amended)** | Default publication criterion with certified extrema or named ambiguity. Pilot action coverage remains untested. | `bb-l0k` | `survived`, `low` confidence |

## 6. Recommended design

### 6.1 Boundaries and types

**DESIGN** Use B1's `ingest/` boundary for `fquarry-ingest::{msha,frs,state,dot,sec,usgs,freight}`, with B1's `fquarry-geo`
compiling geometry and network snapshots. Keep the evidence projections in `fquarry-projection`. Through M1,
`fquarry-market::public` consumes compiled data and serves small fixtures and one metro seed without an extra main crate.
If the M2 checks justify it, extract `fquarry-twin` for the national fitter, rollups, scenario assembly and bounds engine.
Reuse B4's market and logistics kernels. B2 owns product and plant state, B3 owns the sealer and forecast scoring, B5 owns
mirrors and use permissions, B7 owns real authority, and B8 owns monetary bridges. Use the one admitted runtime `Cx`
and register bound jobs with budget and immutable input handles.

| Type | Required fields or semantics |
|---|---|
| `SourceSnapshot` / `Observation` | Native namespace/id/row locator, digest and schema version, native units and basis, product taxonomy, extent and geography vintage, valid period, collection time, available time, recorded time, licence class, observation support, estimate/suppression status, parent-source and transform lineage. |
| `SiteId`, `SiteRevision`, `PhysicalElement` | Stable opaque ID, dated footprint and source grade. Elements distinguish extractive workings, fixed/portable plant, load-out gate, yard, transload, recycler and customer archetype. Several elements may share a place. |
| `IdentityEdge`, `OwnershipEdge`, `OperationEpisode` | Link type, provenance and validity interval. Preserve alternative targets, rejection reason, scope and confidence grade. Mobile units get dated episodes at possible host sites and one host allocation per period in each world. |
| `QualificationRevision`, `TruckGate`, `Lane` | Authority × source × material × intended use × spec date and project condition. Gate has directed links, vehicle rules, location uncertainty and dates. Lane has product rights, terminal transfer path, schedule, capacity interval and evidence for each leg. |
| `FlowCell`, `DemandCell`, `BalanceReceipt` | Origin and destination geography/kind, quantity and native basis, period, material, end-use, inbound/outbound mode and transfer IDs. Carry inventory change, captive flow, waste and residual explicitly. |
| `TwinManifest`, `AdmissibleSet`, `TwinClaim` | Versioned jurisdiction, observation operators/tolerances, unknown-supply bounds, prior family, graph variants, hard rules, source availability and lineage graph. Claim includes support, evidence ceiling, interval kind, calibration receipt, as-of and time. |
| `DecisionCard`, `WorldSeedSpec` | Actions, baseline, dollar horizon and loss budget, witness or bound certificate, weakest evidence and flip threshold. Sealed world seed records approved input hash, realization space, priors, forecast cutoff, structural alternative and epistemic class. |

**FACT, pinned source.** Mining's `fmine-claim/src/lib.rs:236–268,596–607` at `f3134cb2` has spatial support and evidence
fields. Its generic claim lacks a physical/available/recorded time bundle and the UU check is narrower than the plan §8
sketch. Copy the contract intent and use typed time enforcement in aggregates. `representation.rs:1–19` already
distinguishes ensemble, credible interval, enclosure and refusal as vocabulary. Preserve those distinctions. E006, E116–E119.

**DESIGN · invariants.** Append-only assertions and corrections with `supersedes`. Enforce disjoint supports on additive rollups.
A rate is a ratio computed from appropriate sums, and a price is weighted using its paired quantity on the same sale basis.
A quantile of the sum is computed from shared draws. Never sum individual quantiles or grant a site a higher evidence level from
a successful state aggregate fit. Logs of use and source visibility belong in the manifest. No real-world action permission flows from
data presence. Missing, withheld, suppressed, conflicting, unverified and explicit zero each get separate states.

### 6.2 Resolve facility, operation, owner and truck gate

**DESIGN** Start with the MSHA Mines spine, operator hours and dated controller/operator history. Record state operating permits
in their jurisdiction namespace. FRS `REGISTRY_ID` and program acronym/id identify environmental regulatory entities.
Load DOT source/facility codes with material/test/use and edition. NPDES or air records can corroborate footprint and closure.
An environmental clearance listing supplies clearance evidence at its own scope. E899 PARTIAL leaves the claimed ADOT
edition date unverified. E904 PARTIAL gives Colorado parcel geometry as a candidate presence layer with no verified county
coverage rule. E900 stays [U]. Keep both geometry sources out of completeness denominators. E744, E756–E758, E870, E899–E904.
[ADOT clearance list](https://azdot.gov/sites/default/files/2024-07/ClearedMSList.pdf),
[Colorado parcel metadata](https://gis.colorado.gov/Public/rest/services/Address_and_Parcel/Colorado_Public_Parcels/MapServer/0).

**FACT** Texas APO reporting covers extraction locations and has express exemptions, including certain captive production and
public-works-only sites. Processing-only facilities need no APO registration. Carry this coverage rule into capture estimates.
Texas APO and the DOT source catalog cover different populations. E874–E875.
[TCEQ APO scope](https://www.tceq.texas.gov/permitting/registration/aggregates/aggregate-production-operations-how-to-register).

1. **DESIGN · enumerate candidates.** Start from an explicit cross-ID when present. Else block by overlapping valid time,
   state/county plus border buffer, compatible roles and commodity, then use geometry (reported uncertainty and datum),
   aliases, roads, lexicographic source keys and operator name. Search a 1-mile default screening radius for precise points
   and use county/municipality footprints for coarse or missing coordinates. These are indexing radii and absence rules cannot
   rely on them. Keep open-border, mobile, same-owner-adjacent and address/centroid pairs as labeled hard strata.
2. **DESIGN · link with relation semantics.** Record `SamePhysicalSite`, `LocatedAt`, `Measures`, `Operates`, `LegalParent`,
   `PermittedFor`, `StocksFrom`, and `HasGate` separately. Allow many permits/MSHA registrations at one site and a
   many-to-many episode mapping for plants over time. Hard conflicts in role, simultaneous operation, geography beyond stated
   locational uncertainty or explicit identifiers block automatic union. Approximate company name is only a feature.
   Use clerical review of ties and audit high-scoring negatives. One chain of fuzzy links cannot create a merged site.
3. **DESIGN · grade evidence without spurious precision.** A = dated authoritative crosswalk or separately corroborated unique
   relation with a reviewer receipt. B = one plausible candidate plus consistent role/footprint and margin; candidate interval
   use only. C = ambiguous including zero or multiple candidates; keep separate alternative assignments. U = missing or unresolved.
   Calibrate confidence scores only after stratified audits. An A identity and an A gate are distinct.
4. **DESIGN · resolve gates.** Use gate-level agency plans, operator directions in official source documents or date-matched imagery
   where rights permit. Preserve entry/exit and connected truck links, including restrictions by direction/turn, load and legal
   access. A plant address, MSHA coordinate and parcel centroid can seed candidates. Federal road geography alone supports
   screening. Unknown gate or restriction yields candidate reach, with no certified route.
5. **DESIGN · publish bitemporally.** Keep event validity separately from the first release/available time and recording time.
   `as_of(valid_at, known_at)` filters both. Closing, effective transfer, announcement and regulatory update are different dates.
   Apply a share deal to `LegalParent` with entity and deal scope, an asset deal to the named assets only and a divestiture by its
   own date. Preserve `unknown` at a split, remedy or conflicting observation. Never reconstruct historic group shares from
   current labels. Use operator and controller evidence at the scope it actually supports.

**FACT, Exhibit 95 check.** Scraped seven-digit table cells from Martin Marietta FY2025 Exhibit 95 (generic user-agent, bounded
HTTP GET). Distinct IDs 214, present in MSHA Mines 214, current controller string contains Martin Marietta for 213.
E779 independently reproduced. E779–E780 report approximately 1,350 ID appearances across five issuers if the reported
issuer-level counts are added, before cross-issuer, vintage, active-status and physical-site deduplication. The other issuers'
counts and complete union were not repeated [U]. Treat an attested ID as dated filer affiliation, alongside disclosed exceptions
and coverage limits. E1055 PARTIAL's issuer statement uses approximately 35 million “tons (mt)” with unspecified basis.
Preserve the original string and exclude it from numeric merges pending definition. E775 CORRECTED applies to the Arcosa parent
edge. [Martin Marietta Exhibit 95](https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-ex95.htm),
[CRH announcement](https://www.crh.com/media/press-releases/2026/crh-to-acquire-arcosa-leading-u-s-provider-of-aggregates-and-critical-infrastructure-products-for-8-5b/).

### 6.3 Supply, capacity and model tiers

**DESIGN** Preserve three quantities. `ExtractionMass` is ore or gross production at the quarry; `SaleableOutput` is plant yield
by product; `ShipOrUse` is sold, transferred or used with inventory timing and scope. Preserve wet/dry, captive, internal,
production vs realized and purchaser location. Model `DesignCap` (t per machine h), `AvailableCap` (t per period under hours,
wear, permitted constraints and product slate) and `ActualOutput` as different claims. Treat permits with enforceable numerical
limits as dated ceilings on their declared basis. Use disclosed engineering and B2 constraints when present. Hours alone cannot
identify utilization, unload rate or capacity.

**DESIGN · output model.** A hurdle model separates no operation, positive output and missing activity. For supported periods,
fit `log(output t / operator h) = class + state/region + size + contractor/plant/season effects + residual` on aligned outcomes,
with partial pooling, heavier tails and size and employment encodings available as-of the run. Use class groups for underground,
fixed hard rock, fixed pit, portable/mobile and wash versus dry production, with separate extraction and processing scenarios.
Treat co-products jointly in feasible mixes. Add permit, facility, yard and company observation operators to sum the outputs on basis.
Where the relation between operator/contractor h and production is unclear, include two alternative support models. Distinct
calendar constraints and correlated outages belong in each draw. An observed zero h and an absent report have different likelihoods.
The prior smooths sparsity and state totals constrain coarse distributions. Output at a particular source remains uncertain.
For a registered observation \(j\), define a support map \(A_j\), observation interval \([l_j,u_j]\), basis and error mechanism.
Require \(l_j \le A_j x \le u_j\) for exact observations with stated measurement bounds and run alternative tolerance settings
for survey estimates. Suppression adds only documented inequalities such as known aggregation constraints. Weak priors enter
the probabilistic lane without shrinking the robust feasible set. A contradiction creates a manifest diagnostic identifying
conflicting observations and support. Admission of discrepancy slack requires a named source and recorded justification.

| Tier | Admission and representation | Planning denominator |
|---|---|---|
| A · Named sites and terminals | Tier after resolution. Prioritize independently anchored large sites, yards and nodes relevant to a pilot destination. Named topology and explicit eligibility/capacity fields retaining missingness. Run full plant worlds only as evidence and decision need warrant. | R8 suggests ≈1,400–1,700 named sites. The hour screen reproduces 722 Stone IDs >50,000 h and 690 S&G IDs >25,000 h in 2025. Node budget to size work, with no implication of qualified coverage. |
| B · Archetype | Coarse economic behavior by geography, class and size. Use admissible geometry where known and an uncertain link to the original record. No published named-site economics via group assignment. | 1,764 Stone and 3,340 S&G IDs meet the respective (10k, 50k] and (2k, 25k] operator h bands, or 5,104 raw ID candidates. |
| C · County fringe | Nonnegative piecewise supply limits/prices for small, relocatable, intermittently active or unresolved supply. Track candidate origins and correlation across counties. Debit a portable unit from any host as it moves. A latent unknown-source term requires registered bounds and is separately reported. | Low-hour cuts give 1,838 Stone and 2,212 S&G annual records. County fringe uses observed FIPS vintage and an explicit outside/unlocated bucket, with no universal number of modeled operations. |
| X · Adjacent/excluded | Dimension stone, industrial/frac sand, nonconstruction/captive cement or lime, non-extractive material and unidentified category under separate mass or scope bins. Mixed sites require product/use allocation, with an unknown component until support arrives. | Zero allocation to eligible supply until product scope is justified. Recyclers have separate creation and substitution limits. |

**FACT** These R8 hour bins are reproducible counts before any deduplication, ownership rollup, commodity correction or tier
override. Stone total 4,324 annual-report IDs with 146,608,942 h. S&G total 6,242 IDs with 66,780,452 h. These are different
denominators from the late-2026 active/intermittent snapshot. Tier A through C memberships must partition each modeled period's
physical mass once. The ≈1,400–1,700 named-site envelope is a staffing target and the ≈5,100 archetypes a sizing candidate,
not a validation target. E727–E728, E983–E986.

### 6.4 County and metro demand, land use and residuals

**DESIGN** Use county × calendar quarter × end-use × product-family with geography vintage and reporting basis. Delivery in the
destination county enters demand. Source county and end-use are independent dimensions. Keep jurisdictions or historical FIPS
changes in explicit crosswalks. Group counties into reporting CBSAs. DFW demand hubs use project locations, buying nodes or
documented within-county activity weights, with uncertainty for multi-county projects. Coarse counties may have multiple nodes
and are never replaced by a precise centroid in a route claim.

| End use | Free input and model | Calibration ceiling |
|---|---|---|
| Highway and streets | Itemized TxDOT/state plans and letting quantities by advertised/awarded date. Direct mass items by unit. For geometric items use length × width × depth × compacted density and explicit loss/phase basis; installed mixes use aggregate fraction and recycling. Lag kernel from letting through placement with workable-day scenarios. | Predicted advertised/bid quantities can resolve against awards or later reports. Placement needs separately observed project quantities. One counted item per project, item, phase and material lineage. [TxDOT bid items](https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html), [FHWA engineer's estimate manual](https://highways.dot.gov/sites/fhwa.dot.gov/files/EE_Guidance_Manual_FP-24.pdf). |
| Residential | BPS authorized units by county and structure class, annual and monthly vintages, plus region starts/authorization-to-start lags as priors. Draw project sizes and base/slab/utility amounts from explicit classes. Distinguish missing county response, zero, permit-to-start delay and construction completions. | BPS validates an authorization lane. It cannot alone validate material intensity or shipment timing. Compare against a simple population/permit baseline and reserve future observed material supports where available. [Census BPS](https://www.census.gov/construction/bps/index.html). |
| Commercial/industrial, public non-highway | Free government capital project budgets or award quantities where identifiable. Aggregate spending and employment as uncertain activity weights. Separate subbase, concrete, drainage, and fill components using plan geometry and different price deflators when converting proxy spending. | No free comprehensive county-commercial placements series established here. Give component bands or Unknown. |
| Other and captive | Ballast, riprap/fill, local recycled use, internal asphalt/ready-mix versus third-party, cement/lime and unresolved. Crosswalk each native use from reported data and record ambiguous categories. | Company mix and USGS end-use summaries constrain priors at their own scope. Keep unresolved mass visible and prevent allocation of a published unknown back to named buyers. |

**DESIGN** Demand response enters scenario evaluation through B4. Choose between least delivered resource cost (no revealed
preferences) and a separately calibrated substitution model with observable outcomes and explicit outside options. Do not fit
elasticity, competitor responses, market shares or exact local mix from balance equality. Cross-county transfers, captive flows,
unknown suppliers and inventory have comparable explanatory power. A high price proxy or low production per capita can
prioritize investigation. Use a directional “deficit” label only if the minimum feasible net inward transfer for the specified
qualified product/use/time is positive **or** the minimum local service shortfall is positive. Label these two quantities separately.
If the range includes zero, offer the interval and evidence that would resolve it.

### 6.5 Reachability, capture and multimodal balance

**DESIGN** For truck lanes, compile a directed graph of gated origins, inventory nodes, and destination weights with
`RouteCostBasis`. Include laden and empty mileage/time, tolls, bridge/axle constraints, grade profile and applicable state rules,
load/unload/queue assumptions and payload. Proposed conditional delivered cost is
`FOB USD/t + (mi × USD/mi + h × USD/h + toll USD)/payload t + other handling USD/t`. Cost components need non-overlapping
coverage. B4 owns contract basis, freight and cash settlement. Rank offsets, ties and plausible alternatives. Keep threshold
surfaces for reach under time, eligibility and cost scenarios. Run fresh shortest paths with explicit offsets and row validation.
Cross-check synthetic allocations with B4's integer simplex for single-commodity balance or a checked sparse model for shared
capacities. Models with rail train counts can begin with declared batches and an explicit feasibility checker.

**DESIGN** Use Census TIGER/Line for dated county/CBSA-geography inputs and to seed coarse road edges where suitable.
Compile verified state DOT road and bridge restrictions as a distinct layer, audit the last mile and preserve vehicles for which
access remains unknown. E806, E808, E811. [Census TIGER/Line](https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html),
[FHWA bridge data specification](https://www.fhwa.dot.gov/bridge/snbi/snbi_march_2022_publication.pdf).

**DESIGN** Build the supply domain by reverse reachable roads, transfer nodes and all admissible origins upstream of them.
Maintain an outside-origin residual for uncatalogued or rights-unknown supply. Expand until a registered generalized-cost
lower bound excludes further entrants, or retain the missing-coverage class. Rail geometry and waterway links establish candidate
connectivity. Loading/unloading equipment, commodity acceptance, access rights, stock, transport schedules and contract commitment
have separate evidence. Unknown service is an optional lane for scenario analysis. Confirmed terminal configurations can enter a
constrained model with their dates. Do not infer active service from an adjacent siding or dock.

| Lane | Data and independent support |
|---|---|
| Rail | Register NTAD North American Rail Network topology and operator/terminal records. FAF region/state × mode × commodity volumes are coarse matchup constraints. STB public waybill is sampled and geographically masked, useful at its published extent. Once used by a FAF model, overlapping waybill lineage must be grouped for validation. URCS can bound cost under explicit assumptions and cannot recover commercial tariffs. E795–E802, E805. [BTS FAF](https://www.bts.gov/faf), [STB waybill](https://www.stb.gov/reports-data/waybill/), [STB URCS](https://www.stb.gov/reports-data/uniform-rail-costing-system/). |
| Inland, Great Lakes and ocean | Use USACE port/waterway reported flows and identified terminal nodes. Map WCSC commodity codes explicitly because group 43 spans more than construction aggregate. Great Lakes association statistics are a separate, potentially incomplete coverage check if verified [U]. Use Census trade by HTS/country and customs or unlading district with quantity units checked. USACE foreign totals share Census data. Imports are entry flows, with possible foreign or domestic terminal transshipment and downstream truck/rail. E803, E807, E955–E956. [USACE commerce methods](https://www.iwr.usace.army.mil/About/Technical-Centers/WCSC-Waterborne-Commerce-Statistics-Center/WCSC-Waterborne-Commerce/), [Census merchandise imports](https://www.census.gov/foreign-trade/data/IMDB.html). |
| Vintage changes | FAF6 is a 2022 benchmark with altered geography. E796 records 134 domestic and 8 foreign zones and planned ton-miles. Freeze exact files and schema, version the mode/code crosswalks, keep FAF5 bridges uncertain. CFS and FAF share observations. A commodity-wide modal share is never a terminal or county number. [FAF6 supporting data](https://rosap.ntl.bts.gov/view/dot/92758). |

**FACT** For Canadian origin screening, the NPRI guide waives the employee-hours condition at 500,000 t/yr or more,
subject to the applicable substance thresholds (E833 CORRECTED). Missing records are uninformative about actual output or
exports. NPRI is an auxiliary evidence layer. Source Canadian export quantities by the trade measurement support above.
[Canada NPRI guide](https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/pits-quarries-guide.html).

**DESIGN** For each location and period conserve:
`opening stock + extracted/recycled saleable output + imports/receipts = closing stock + outbound shipment + local use + loss`.
Use edge IDs so internal and cross-county movements net out at larger geographies. The same source mass can occupy multiple
legs, yet counts once when moved from supply into final use. Carry in-transit inventory across period boundaries. Purchases,
transfer values and shipments imported into company summaries also remain distinct. Model explicitly the captive limestone and
lime/cement boundary before comparison with broad USGS totals. Report unfunded demand/shortfall and unreconciled mass by reason.
No “free” residual may teleport through a terminal or zero-cost border.

### 6.6 Independence, calibration and R8's twelve checks

**DESIGN** Store transitive `shares_input_with`, `measurement_group` and `published_at` on every series. Each scored claim
has a frozen support/quantity definition, data availability cutoff, estimator version, uncertainty band, baseline, scoring rules
and allowed split. Targets with ancestor overlap go to `Fit`, `Reconciliation` or `ForecastOfPublishedSeries`.
`StructuralHoldout` requires distinct measurement lineage, protected holdout units and relevant support. Split by measurement
group, controller/same source where correlated, geography and time. Hold out future vintages as delivered and log later revisions
as separate outcomes. Separate final revisions from first-release accuracy. Hash the input and resolver manifest before release.

**DESIGN · state test.** Use DMM permit-year tons after independent return/basis check, PA permit/measurement-group independent
units after reconciling duplicates, and OK county × product mined totals if that grain and units are documented (or named permit
only where directly observed). A permit with another commodity or merged returns stays in the denominator with an explicit
failure/unknown type. Timestamp both inputs and permit season. Split outcomes by geography and into future years with connected
sites/owners kept together. No engineering claim follows from one state passing. Compare against no-hours exposure, national
hours ratio, and jurisdiction-only baseline with all contenders trained on identical frozen data. Score intervals with WIS
(weighted interval score), point comparators with WAPE and signed error scale, coverage by size and portable stratum. Refit on
allowed training blocks after qualification only with a fresh forward resolver.

| R8 check | Role at first release | Numerical tolerance and admissibility |
|---|---|---|
| B1 National annual tons | Reconciliation to same-vintage MIS/MCS at defined basis | ±3% by commodity/year against named report; report excluded scopes and published rounding. No independent-output credit for a fitted mass target. |
| B2 State annual tons | Reconciliation or registered forecast of stated vintage | ±10% for ≥30 million t annual origin output, ±20% below. For actual output use the separate state-return holdout gate below. |
| B3 State quarterly seasonality | Rolling vintage forecast and diagnostic on top 20 states | Q1 share within 3 pp, using matching numerator/annual denominator. Observe northern low-output quarters without hard-coding an annual percentage. |
| B4 State unit value | Coarse price/value diagnostic | Spearman ≥0.80 across 30 eligible state cells only if basis matches. Fit and blind ranking must use disjoint periods. Report low weighted tonnage and mix shifts; do not impute site FOB. |
| B5 Majors quarterly volume | Published-series forecast | Within 5% and YoY sign ≥80% on predeclared issuer periods. Use same production/shipment, consolidation and acquisition basis. Company-years are dependent, so descriptive until powered. |
| B6 Major ASP trajectories | Published-series forecast | Annual growth ≤2 pp error, benchmark level ≤5% error where exact series basis matches. Keep Martin Marietta organic ($23.48/issuer ton) distinct from reported ($22.41/issuer ton) for Q3 2026 (E018, E1018). |
| B7 Price indices | Published-series forecast | ±2 pp in 12-month growth and turning point within 2 quarters for locked BLS series, release vintage and revision rule. Index levels do not identify dollars/t. |
| B8 Diesel pass-through | Cost scenario and basis check | R8's ±1.5 pp to total/ex-diesel disclosure is an issuer-episode diagnostic [U] until matched to the exact reconciliation. No causal pass-through score from one episode. |
| B9 MSHA activity | Input audit and ahead-of-data forecast only | ±5 pp error in state YoY hours growth on withheld first releases. Replaying input h is a zero-information fit. |
| B10 Antitrust case replay | Structural correct-scope tests | Include all documented qualified lane endpoints and dated case-market inclusions within the chosen replay. Add predeclared ineligible/negative controls and an unseen case. A replay is a historical structural check, not current legal or market-share certification. |
| B11 Great Lakes | Independent regional water lane check only where lineage and coverage align | R8 ±5 pp seasonality/YoY tolerance refers to published limestone flows, not construction-only traffic. Keep descriptive until the association rows [U] and their relation to WCSC are checked. |
| B12 Employment | Establishment-level scope cross-check | ±20% state employment with predeclared QCEW NAICS crosswalk and employment/hours basis. E1048 is an anchor candidate [U] for its exact current figure. Never count fits to MSHA payroll inputs as independent. |

**DESIGN** Thresholds adapted from R8 §2.7.5 are error budgets, rather than achieved performance. Keep no-data and suppression
denominators in every test. Compare as appropriate with seasonal naïve, prior-year, most recent issuer, or low-complexity
public baseline. Use B3's prospective first-vintage ledger and alpha spending for repeated confirmatory comparisons.
An issuer supply disclosure and DOT qualification remain orthogonal. Citing a press release and its attached filing gives one
underlying observation.

### 6.7 Claim ceilings and system interfaces

| Support | Typical public inputs | Permitted claim / refusal |
|---|---|---|
| Site, permit, gate | MSHA registration/hours; permit and DOT record; public issuer attestations; independently published production records on some supports | Registrations, scoped annual tonnage when explicitly reported and crosswalked, dated tests, potential routes with conditions. Return modeled ranges for likely output. Refuse implied rated capacity, actual gate clearance without evidence, reserves, realized freight/price, customer/contract book and actual haul assignments. |
| County × quarter × product/end use | County/permit rollups, DOT plan items, BPS and model flows | Descriptive activity and origin-output records at their actual support, proxy demand bands and event-specific episodes. County output/demand/market share requires independent basis-aligned observations or partial bounds. No downscaling withheld mass. |
| Metro/destination network | Eligibility, legal and candidate routes, feasible qualified inbound scenarios, transfer balances | Candidate set with coverage gaps, distance/cost intervals and scenario-specific bottlenecks. Mark economic rankings indeterminate if witnessed flips or unknown constraints dominate. Refuse “every source” as a completeness claim until inventory, demand and lane checks qualify the support. |
| State | Named origin quarterly and annual series, agency output and value | Report vintage/definition, independent annual holdout qualification where supported and forecast the named publication. No site production, destination consumption or private price inference by promoting a state claim. |
| Nation | Aggregate collection, annual input crosswalk, exports/imports, broad coverage | National published mass/value with scope, estimate and vintage, wide flow shares where admissible and model conditional mass budgets. Geographic concentration of production can use measured subset denominators. Refuse inferred comprehensive ownership concentration or unobserved company/site details. |

**DESIGN · verbs.** `fquarry twin census --as-of --known-at`, `twin resolve --site --show-alternatives`,
`twin ownership --site --valid-at --known-at`, `twin coverage --metro --product --use`,
`twin balance --support --quarter`, `twin bound --case --baseline --loss-budget`, `twin replay --manifest`, and
`twin world-seed --contract`. Reuse B4 `route`, `catchment` and `allocate` and B3 `forecast register/resolve/score`.
Register aliases in the shared verbs registry. Every arrival returns data IDs used, evidence grade, support/units, known_at,
missing ancestors and reason including `SupportMismatch`, `UnknownRoute`, `Suppressed`, `CorrelatedValidation`,
`DecisionFlips`, `InsufficientCoverage` or `BudgetIncomplete`. Show the needed data or command on refusal. B7 owns code
numbers and permissions. No claim with an unresolved world relies on default-zero mass or an unreported point estimate.

### 6.8 From a public twin to FA-5 and sealed worlds

**DESIGN** Route DFW project/county destinations to plausible qualified truck gates and inventory hubs. Build a June 2026
catalog lookup and dated historical Dallas lane fixture independently. Freeze a traceable subset of current candidates, confirm
gate and roadway restrictions separately, retain outside and unlocated supply, and report structural and forecast checks
at their own scopes. DFW is the first pilot because the historical case discriminates between county-bounded and network
models and TxDOT publishes dated materials ratings and upcoming bid quantities. It is a case selection, so the first transfer
test uses another metro with different physical regimes.

**DESIGN** To seed B3's sealer, draw correlated identity/link choices, output, capacity, product composition, customer nodes,
seasonality and flows under the fitted conditional distribution, then project to feasibility using registered observation tolerances
and a mass-balance receipt. Record acceptance/rejection rates and where the draw lacks coverage. Add explicit structural witnesses:
high/low effective hours, spare/captive capacity, qualification drift, terminal outages, matched redistribution across county lines,
recycling, demand and freight correlation, and a missing operator. Use separate family weights and never interpret world fractions
as a real posterior without adequate calibration. Pair common exogenous shocks across policies and hold out world families
before tuning. Hide identities, customer labels and private scenario truths on the gym side. Use anonymous rivals and B3/B4's
competition boundary. Score skill separately in each family and actual registered public forecasts at publication support.
Observed agency evidence, modeled decision bounds and simulator results each carry their own receipts.

**DESIGN** Compute a lower/upper enclosure for the paired action-value difference over finite graph/qualification variants and
continuous plausible sets. Exact enumeration can certify small choices. Use feasible witnesses for attained extrema, valid outer
bounds for uncertified gaps and separate support for structural alternatives. Verify conservation, actual declared constraints
and cost arithmetic independently. A budget cap with an unresolved extreme cannot prove robust sign. Compare the bound to
task-specific decision loss and publication thresholds. Record a contextually sensible default and attainable evidence with
estimated acquisition cost where known. Public `DecisionCard` stops at a comparative, public-data-supported analysis, with
authorization and real actions outside the twin.

### 6.9 Gates, bets and kill conditions

**TARGETS** Register before constructing the holdout. Sample operational blocks, not rows, for statistical gates. Across
correlated county, long-haul and common-owner cases, split by underlying event/owner/region and estimate effective
resolution from prespecified clusters. If coverage denominator or effective blocks fall short, status is pending. Conditional
binomial calculations below assume independent, similarly distributed blocks. They are planning calculations, without joint
power claims. If repeated, B3's alpha schedule updates the confidence budget before the next holdout.

| Gate and earliest decision point | Preregistered threshold and arithmetic | Kill or fallback |
|---|---|---|
| **M0, schema and lineage** | 12/12 deterministic fixtures for ID collisions, permit vs measurement group, portable history, permit/county rollover, ownership lookahead, product/use expiry, omitted route, units, duplicate flow, suppressed data, circular validation, and mass conservation. Exact integer mass settlement at registered quantum and count divisibility; retained source rollup disagreement is explicit. | One false merge, leaked observation, suppressed-value reconstruction or double-count detaches affected adapter or blocks the affected projection until the fixture passes. |
| **M1, identity/gate audit** | 60 independent A-grade link or gate assertion decisions audited across entity and gate types, including hard geographically adjacent/portable/cross-border strata and matched negative controls. Zero material false certifications gives a pooled one-sided 95% upper bound `1 − .05^(1/60) = 4.87%` under independent sampling. Report stratum denominators and errors. Check geography/coverage recall on a separately sourced pilot inventory where possible. | Any false certification is a release failure for its class. A low false-positive rate does not repair missing sites. If no defensible inventory denominator, use observed-plus-unknown coverage. |
| **M2, quantitative transfer** | Freeze 30 independent primary block scores after source reconciliation. A block success has ≥75% coverage of registered 80% intervals at the measured support, WIS no higher than the simple hours baseline (intervals frozen from its training residuals), and WAPE ≤25% on positive basis-matched mass. Require 25/30, with pass probability 0.92681 at per-block p=.90 and 0.02326 at p=.65. Score VA and PA at permit/group support when matched, and OK at county × product unless a narrower reporting unit is verified. Publish site and county scores separately. Withhold an entire jurisdiction from fitting for its transfer claim. Three jurisdictions yield three jurisdiction-level transfer checks. | If one held jurisdiction fails or support/unit alignment is unavailable, retain state-specific conditional bands or archetypes. Failed site-support gates withhold site numeric promotion. |
| **M2, metro candidate graph** | Replay the dated Dallas case with both terminal endpoints and the documented Oklahoma origin. Blind-test 30 independently documented gate → destination cases including eligibility, fallbacks and terminal transfers, with ≥24/30 returning correct operative reachability and route length within max(2 miles, 10%) where an independent measured route exists. Require zero false certifications for prohibited or unknown routes. `P(X≥24,30,.85)=0.84742` vs 0.01718 at .60. Distances alone cannot score terminal path rights or freight price. | If clipping, phantom lanes or expired approvals survive, restrict FA-5 to candidate maps until fixed. Transfer to a second metro only after the freeze. |
| **M2–M3, decision evidence** | One DFW pilot on 30 independent preregistered decision-opportunity blocks covering lane changes, approval expiry and supply/demand shifts. Use held outcomes or independently measured inputs for paired recomputation at the identical support. ≥24/30 actionable and ≥20/30 material wins against a frozen actual-alternative baseline, including abstentions and unresolved cases in the assigned denominator. Material win exceeds the registered error budget and $0.05/st over eligible volume, after transition cost. At p=.75 the 20/30 win gate passes with 0.89427 probability, at p=.50 with 0.04937. A separately powered prospectively registered design is needed for field causal improvement. | An above-tolerance feasible omitted flip suspends the family. If one preregistered revision plus a fresh holdout still misses either threshold, retire the decision surface as default. Keep evidence and sealed simulation. |
| **M3+, scale** | Add a second metro with a different geography or lane mix. Target deterministic national reconciliation within budgets B1–B3, unchanged evidence ceilings and 100% accounting of applicable numeric, excluded and unknown rows. Resolve support for ≥1 public forecast family with proper-score improvement and B3 power/lineage checks before using forecast skill in qualification. | Do not add metros by replicating unknown site economics. If new coverage only raises row counts with no better validated decision/support coverage, retain the national reporting spine and targeted metros. |

**HYPOTHESIS · bets.** At M1, the tier rules still cover the high-value historical nodes after permit/portable resolution; falsify
with the Dallas offtake fixture or a withheld case whose relevant transfer node was dropped. At M2, partial pooling beats
the strongest simple hours reference on one protected test in a held-out U.S. jurisdiction; falsify on failed transfer, then keep the
archetype scenario. At M2–M3, at least one real case of route or capacity change materially tightens a decision bound; falsify
with exclusively sign-indeterminate results under the frozen measurement plan. These claims are testable before the national build.

| OPEN | Fail-closed default |
|---|---|
| PA permit-unit and 2,000-source-ton mismatch, VA permit row reconciliation and OK county grain/units | Preserve source tons and provenance. Keep diagnostic use, withhold qualification and currency/mass rollups at incompatible grain. |
| OSM and other redistribution rights, TOARC/CGS and restricted source terms, CA reporting confidentiality | B5 source registry governs admission. Default core without ODbL, separate evidence refs and no restricted raw redistribution. Unresolved confidentiality blocks the output at the requested support. |
| Exact truck gates, legal last-mile access, yard/rail rights, terminal capacities and import assignments | Candidate topology and bounded flows with unknown source/lane state. No certified fulfillment. |
| Private commercial demand, product substitution/availability, transaction ASPs, rivalry, limits and prices | Conditional scenarios or ranges with source-sensitive bounds; abstain on unqualified public commercial actions. |
| Common-owner/revision dependencies and pending outcomes | Group the lineage, block overlap, and keep qualification pending until independent evidence resolves at the target support. |

## 7. Flagship check

| Flagship | B6 contribution | Boundary and falsifier (b) evidence |
|---|---|---|
| FA-1 Metro-fringe quarry | Build the source, gate and product/use eligibility join; evaluate access under an own-site campaign or capacity condition. Link B2's product yield/inventory to B4 catchments. | Free TxDOT ratings identify relevant tests, DMM/PA provide independently reported output on compatible support and DOT quantities constrain one public demand segment. Stockpiles, SKU economics and exact available throughput in the current quarry need own records. |
| FA-2 Rail-yard network | Multimodal origin→yard stock→truck customer graph and separate cost/rights representations. Use Dallas replay, outside-source alternative and transfer accounting. | Complaint and judgment support historical topology; public FAF/WCSC/STB supports coarse flow. Shipment unit-cost models and public inputs admit conditional costs. Free current contracts, equipment rights and lane-specific rates/tonnage remain unverified. |
| FA-3 Seasonal wash plant | Own geology/plant variant; S&G hours and explicit portable episodes; annual permit outputs and modeled quarterly allocations with northern shutdown alternatives. | S&G annual production and h predictors are public at differing supports. Site-quarter wash recovery, pond capacity and saleable mix require local/model evidence. No MSHA zero h rule implies zero usable stock. |
| FA-4 Company | Effective-dated parent and assets under distinct roles; basis-specific issuer series; intra-company transfers and M&A scenario cuts. | Filing verifies some ownership changes and commercial metrics at issuer support. Private attribution and market power stay indeterminate without relevant customer/quantity data. Accounting, reserves and claims of improvement defer to B8/B3. |
| FA-5 Metro | Deliver dated observed source set and coverage, multimodal conditional reach, demand intervals by county/quarter/use, tested chronology and protected forecast/validation loops. | DFW lane fixture and public DOT quantities establish a feasible scoped twin. Every qualified source serves as a coverage target with a named denominator, and limitations remain visible. State production fit does not close destination demand. |

**FACT · falsifier (b) does not fire.** Public FHWA quantitative estimating methods together with public DOT bid-item quantities
give a decisive, free-data model/test pair at **project base-material requirement** support. The lane-mile known answer in E714
is 5,280 ft × 12 ft × (8/12 ft) ÷ 27 ft³/yd³ × 1.45 st/yd³ = 2,268.44 st (2,057.90 t); density is the stated scenario
input. Published agency methods and the actual tender quantities permit a strictly scoped check. Those quantities are
specified/estimated demand, with realization timing needing additional records. The hours-ratio is an explicit model with a free
independent diagnostic target in PA and workable read paths in VA/OK. A published nationally validated site-capacity or full
county-quarter end-use model with matched free outcomes was not verified [U]. Private current utilization, price, customer
switching, spare capacity, freight commitments, actual OD shares and site reserves by quality remain unclaimed.
[FHWA estimate manual](https://highways.dot.gov/sites/fhwa.dot.gov/files/EE_Guidance_Manual_FP-24.pdf),
[FHWA FP-24 §109](https://highways.dot.gov/federal-lands/specs/fp-24.pdf),
[TxDOT letting quantities](https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html).

## 8. Plan-ready summary

- **Adopt D + amended C.** One public evidence spine, national observation/rollup view, DFW qualified network view. B's posterior is a conditional planning/gym input. A is the benchmark.
- **Build boundaries.** `fquarry-ingest` adapters and `fquarry-geo` compile evidence, `fquarry-projection` indexes it, `fquarry-market::public` consumes little through M1. Extract `fquarry-twin` after M2 admission. Reuse B4 routing and B3 sealing.
- **Core types.** `SourceSnapshot`, `Observation`, `SiteRevision`, `IdentityEdge`, `OwnershipEdge`, `OperationEpisode`, `TruckGate`, `QualificationRevision`, `Lane`, `FlowCell`, `DemandCell`, `BalanceReceipt`, `AdmissibleSet`, `TwinClaim`, `DecisionCard`, `WorldSeedSpec`.
- **Registries.** Sources/permissions, series lineage and vintages, commodity/use/basis crosswalks, identity/ownership/episode adjudications, gate/qualification/weight rules, geography and modal graph vintages, observation operators, holdouts, baselines, world families, cost/loss/coverage and solver budgets.
- **Verbs.** `twin census/resolve/ownership/coverage/balance/bound/replay/world-seed`; use shared `route/catchment/allocate` and `forecast register/resolve/score`.
- **Identity.** MSHA ID, physical extraction site, plant, permit, owner, project-use qualification and truck gate are separate. Use A/B/C/U relation grades, outside/unknown buckets and bitemporal queries. Preserve surviving Arcosa entity and legal-parent event (E775 CORRECTED).
- **Tiering.** R8 ≈1,400–1,700 named and 5,104 archetype raw candidates are budgets. County fringe retains relocations, unknown locations and unnamed supply. The 4,334/6,029 live-canvass IDs are not physical-site counts.
- **Unit invariants.** Actual output, available/rated capacity, production, sales, transfers, consumption and inventory remain distinct. Use metric t canonical and native basis at ingestion. FOB, delivered and corporate unit values carry scope and period.
- **Independent validation.** Hold VA, PA and OK outcomes at actual measurement supports, use matched mass units and sampling/lineage controls. Verify holdout provenance. USGS imputation shares MSHA h, and FAF/CFS and WCSC/Census share selected inputs. Keep the R8 B1–B12 roles explicit.
- **FA-5.** County-quarter-use demand with observed DOT quantities and other activity proxies. Build source reach by product/use and gate from destinations, including upstream yards and non-local modes. Only date-matched qualification plus verified truck/rail/water constraints supports certified mobility.
- **Bounds.** Extremal compatible worlds, support-aware observations, exact/enclosure receipts, explicit residual and tested coverage. Action comparison survives all admitted worlds or reports a flip and the discriminating input.
- **Gates.** M0 12/12 fixtures. M1 0/60 false certifications. M2 transfer ≥25/30 grouped blocks, route ≥24/30 with zero prohibited false certifications, independent support. M2–M3 ≥24/30 actionable plus ≥20/30 material wins on fresh blocks; one failed revision retires the default decision surface. A known omitted feasible flip suspends it immediately.
- **Gym.** Generate correlated, conditionally calibrated draws plus structural witnesses; expose anonymous rivals and observations via B3, never raw fitted competitors. Register public forecasts early with first-vintage outcomes and separate scores.
- **OPEN defaults.** Ambiguous names/units or measurements → candidate/unknown. Unresolved licence → exclude. Missing route rights/capacity/qualification → candidate only. Unidentified use/demand/private economics → interval or refusal. Underpowered cohorts → pending. State fit alone can never promote a site claim.
