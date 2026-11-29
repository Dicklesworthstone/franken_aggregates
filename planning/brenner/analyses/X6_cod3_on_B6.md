# X6 · cod_3 cross-examination of B6

RS-20261128-how-should-frankenaggregates-b · 2026-11-28 · Target author cod_1

Reviewed B6, the question of record, MOR_CASE and its Verification Ledger, and the other B passes for integration. **[U]** marks unverified claims.

## Verdict

Keep one evidence spine, national publication reconciliation, a dated pilot candidate graph, and the conditional bounds rule. Site transfer and a default metro decision engine remain unqualified.

USGS measures **sold or used by producers**. Give it a separate observation operator. The PA discrepancy is in Potter County, where permit rows total 128,800 source tons and the subtotal is 126,800. Printed county subtotals sum to the statewide summary. Union Pacific's April 2026 Denison announcement gives a contemporary candidate discovery case, with terms and shipments unresolved. [USGS methodology][src-15] · [PA workbook][src-17] · [Union Pacific][src-30]

## 1. Locator audit

Locators use the B6:175–176 snapshot bundle, the cited publisher or the pinned Git objects. Workbook row numbers use the original sheet.

| # | B6 claim | Result | Verified locator and scope |
|---|---|---|---|
| 01 | MSHA census, §3.2 | **VERIFIED** | B6 probe 54–74, Mines ZIP 5dd42964…35c. 92,143 IDs, live Stone 4,334 (1,059 portable, 24.43%), S&G 6,029 (2,963 portable, 49.15%). Empty coordinate 14/43. E023 should say Stone canvass. Stone has 162 facilities, 108 underground, 736 dimension-stone IDs. S&G has 23 facilities. |
| 02 | MCS sites, §3.2 | **VERIFIED** | MCS domestic-production paragraphs give 3,500 crushed-stone quarries and 6,500 S&G pits in 2025, plus separate yards. [Stone][src-1] · [Sand and gravel][src-2] |
| 03 | FRS RI, §3.2 | **VERIFIED** | B6 probe 159–166 gives 32 acronyms, no MSHA, 16 IDs with SIC 142x/144x. Scope RI. [EPA RI source files][src-3] |
| 04 | OSM counts, §3.2 | **UNVERIFIABLE [U]** | No frozen response for E761 in bundle. B6 reports HTTP 406. ODbL verified. [OSM copyright and licence][src-4] |
| 05 | Dallas, §3.2 | **VERIFIED** | Complaint ¶¶14, 23–24 gives area substitution and generic ranges. Entered judgment §II.D.4 names the origin, both yards and cars serving them, with 2013 reference period. Issuer confirms sale. [Complaint][src-5] · [Proposed judgment and CIS][src-6] · [Entered judgment][src-7] · [Martin Marietta completion][src-8] |
| 06 | TxDOT, §3.2 | **VERIFIED** | CRSQC June 30 pp. 2, 21: 0050448, 019/061, RSLA 22, RSSM 10, project-testing flag. BRSQC text row 484: 0050448, material 019 only, RSLA 28. [Concrete catalog][src-9] · [Bituminous catalog][src-10] |
| 07 | Parent edges, §3.2 | **VERIFIED** | 57 live Summit controller strings coexist with the February 2025 Quikrete closing. Arcosa 8-K Introduction says Arcosa survived under CRH Americas on October 23, 2026. E775 reverses merger direction. [Summit closing exhibit][src-11] · [Arcosa closing 8-K][src-12] |
| 08 | MSHA output, §3.3 | **VERIFIED** | msha_annual_def.txt:9 specifies coal by mine, subunit and year. [MSHA data directory][src-13] · [Field definition][src-14] |
| 09 | USGS lineage, §3.1 | **VERIFIED** | Annual description uses MSHA hours for nonrespondents. Q2 MIS front page says limited voluntary sample and revisions. Cell ancestry remains [U]. [USGS annual description][src-15] · [Q2 MIS][src-16] |
| 10 | USGS physical basis, §§1, 3.4, 6.6 | **WRONG** at gross-extraction grain | MIS Tables 2/4 and the annual description define sold or used by producers. “Origin-output” must preserve the measurement basis and stock/disposition bridge. Synthetic quarter production is valid within its fixture. [USGS annual description][src-15] · [Q2 MIS][src-16] |
| 11 | PA rows and repeats, §3.3 | **VERIFIED** | 898 rows, 847 positive, 103,947,203 row tons vs 103,945,203 printed, 6 matched pairs and 329,481 source tons of sensitivity. 2024 had 603 reporting mines. See Potter below. [PA workbook][src-17] · [PA summary][src-18] |
| 12 | PA diagnostic, §3.3 | **VERIFIED** as an exploratory retrospective | B6 probe 97–156: 51/284 links, 29 counties, 34.04% of candidate tons, hours median PA/MSHA .827; tons/h P10/50/90 4.13/12.75/22.75. WAPE 40.09 vs 64.61 vs fixed conditional 40.90%. |
| 13 | National priors/tiers, §§3.3, 6.3 | **VERIFIED** | B6 probe 77–94: crushed 99,410,121 h; Stone 146,608,942 h/4,324 IDs, S&G 66,780,452 h/6,242 IDs. Bins 722/1,764/1,838 and 690/3,340/2,212; ratios 10.86/13.03/13.82 t/operator h. |
| 14 | VA and OK returns, §3.3 | **VERIFIED** at the sampled support | VA XLS 2,683,392 bytes SHA f8104dc3…f7c8; newsletter 2024 basis short tons. OK sidecars 2020 line 14, LE-1170 1,977,720; 2025 lines 12–14, limestone 47,873,858 and S&G 23,080,849 source tons. Aligned holdouts [U]. [Virginia portal][src-19] · [Virginia newsletter][src-20] · [OK 2020][src-21] · [OK 2025][src-22] |
| 15 | USGS end use, §3.4 | **VERIFIED** | Table 4 2022 numeric components: 59.06% unspecified stone (43 W) and 76.05% S&G (20 W). W and totals excluded. [USGS workbook][src-23] |
| 16 | Vintages, §3.4 | **VERIFIED** for published numbers and arithmetic | MIS 923 vs MCS 870 Mt S&G (6.09%); MIS stone 1,480 Mt, total 2,400 Mt. 5.71 and 7.02 t/person using Verification Ledger Census H5. Cause of difference [U]. [MCS S&G][src-2] · [MIS][src-16] · [Census population workbook][src-24] |
| 17 | Routing and flow, §3.2 | **VERIFIED** | NetworkX 16d42659c: crates/fnx-algorithms/src/lib.rs:1883–1936 uses &Graph, zero starts, 1.0 fallback. network_simplex_int.rs:779–811 gives i64 demands, capacities, weights; status, cost and flows. |
| 18 | Claim pins, §6.1 | **VERIFIED** | Mining f3134cb2: crates/fmine-claim/src/lib.rs:236–268,596–607 gives no triple-time bundle and only nonempty UU for non-KnownKnown. representation.rs:5–19 has ensemble, interval kinds and refusal. |
| 19 | APO scope, §6.2 | **VERIFIED** | TCEQ Who Must Register: per extraction location, processing-only exempt, specified all-production exemptions. [TCEQ][src-25] |
| 20 | Exhibit 95, §6.2 | **VERIFIED** for Martin Marietta only | mlm_ex95_complete.html: re-extracted 214 distinct IDs, 214 Mines joins, 213 Martin Marietta controller strings. Five-issuer ~1,350 [U]. [Exhibit 95][src-26] |
| 21 | NPRI, §6.5 | **VERIFIED** with conditional substance criteria | Guide waives hours condition at ≥500,000 t/year, subject to applicable substance thresholds. [Canadian NPRI guide][src-27] |
| 22 | ASP, §6.6 | **VERIFIED** | Q3 2026 10-Q Building Materials gives 22.41 reported and 23.48 organic USD/issuer ton, with 67.1M and 57.3M respective shipments. [Martin Marietta 10-Q][src-28] |
| 23 | Fixture/lane-mile, §§3.1, 7 | **VERIFIED** | 9 positive, 1 tie, 11 negative, exact endpoints −$18k and +$27k; priors +$22,500/−$13,500. 2,268.44444 st = 2,057.89818 t; density assumed. FHWA §2 confirms ton pay items. [FHWA Engineer's Estimate Manual][src-29] |
| 24 | Gates, §6.9 | **VERIFIED** | B6 probe tails 0.92681/0.02326, 0.84742/0.01718, 0.89427/0.04937. 0/60 upper 4.8703%. |

BTS confirms the FAF6 2022 benchmark and STB confirms stratified sampling. Exact FAF6 zones, ton-mile fields, FAF/waybill and WCSC/Census overlap by retained table, Great Lakes coverage, ADOT edition date and Colorado completeness remain **[U]**. [BTS FAF6][src-31] · [STB Waybill][src-32]

### Reproduction receipts

From the project root, the original B6 probe exited 0:

    python3 -I planning/brenner/deliverables/scripts/b6_twin_refuters.py --snapshots /Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/cod_1/b6.XG2KTFpU

X6's additional controls exited 0:

    python3 -I planning/brenner/deliverables/scripts/x6_twin_cross_exam.py /Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/cod_1/b6.XG2KTFpU/pa_county_2025.xlsx /Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/agy_2/pa_2025_mines.xlsx

Both workbook copies are byte-identical (`c7a432e2…5504`). B5's 897/898 discrepancy is distinct from Potter. It treats any company/site with “total” as a subtotal, dropping row 729, **Total Recycling Corp**, permit `7874SM1` (5,940 source tons and 780 h). Potter's row 975, Donald R Reed Quarry permit `53140801`, has 2,000 tons and zero hours. The row explains the numeric difference; subtotal row 983 still counts eight entries and the agency's intended correction remains **[U]**. Retain both observations and the discrepancy.

## 2. Attack the verdicts

### A · Theory-Kill and resurrection check

The kill holds. The two endpoints keep hours and the quarter total fixed, but a point rake of 30,000 st at A declines a rail option worth +$27,000 in one admissible world. Even an oracle for exact public totals fails. The derived cutoff is 29,000 **available and qualified st for the intended use and destination in the quarter**. In the control, a mine with 31,000 st output and 7,000 st already committed has 24,000 st available and rail is worth +$15,000. Rereading “supply” as verified incremental availability saves B6's −$6,000 upper bound. A survives as a reconciliation baseline and point comparator at the measured support. There is no weak kill to reverse.

### B · Exclusion-Test on transfer

Prior reversal fires the target's proposed disjunctive falsifier for metro actions. The state holdout leg remains unrun. PA checks the incremental value of hours on **linked positive permits**. The rules exclude unattributed zeros, portable units, ambiguous measurements and many actual tons. The 51/284 denominator is narrower than the rock population and leaves 233 candidate rows unlinked. An external production denominator is different from forecast error conditional on a matched row. Leave-county-out retains potentially shared controller or report procedure across folds, and joins using later MSHA names. The simple hours baseline is 40.09% WAPE. The proposed external 25% error gate is pending, and the 40.90% fixed conditional MCS comparator is within 0.81 pp on the same rows. There is no uncertainty estimate showing local fitting earns the extra complexity.

Qualify a permit-year candidate after date-matched mapping and unit, wet/dry and operator/contractor support checks. Run simple baselines on identical frozen rows and owner/report blocks. Score linkage success for everyone selected and predictive scores on row and mass denominators. Report the missing panel. A protected VA or PA holdout tests permit/group support. An OK county-level holdout tests county × product only. Count three state transfers at most and report them separately. Prior weights have a sealed-simulation role without any change to a feasible public decision envelope.

### C · Exclusion-Test on reachability

Both bad graph rules fire. An administrative source clip loses the documented Oklahoma origin. A shortest-distance method can admit a source that fails a project condition or changes the winner. With a common $18/st FOB, synthetic $0.20/st-mile, $4/st rail and $2/st handling, a 24-mi road route costs $22.80/st and the 11-mi last mile costs $26.20/st after transfers. Those costs are fixture-only. The material-019 concrete/bituminous contrast in audit 06 gives a real counterexample to a collapsed `(producer, material)` join.

The topology claim survives these attacks. North Troy, Dallas Yard, and Frisco Yard have current operator listings, and the operator advertises a BNSF connection at North Troy. These bound identity/connectivity claims without observing current quarry-to-yard service and its authorized use. Separately, the 2026 carrier notice documents Dolese's Denison terminal opening and intended Oklahoma supply. Vulcan's Q2 release documents a Brannan acquisition including a southern Colorado quarry and a DFW rail yard. Those new records would be missed by a seed list consisting only of the historical yards. Keep their origin/destination joins and commodity-specific rights conditional. Use the historical fixture as a regression and freeze candidate logic before hiding a new discovery source and out-of-scope lookalikes for challenge scoring. [Vulcan North Troy listing][src-33] · [Dallas Yard][src-34] · [Frisco Yard][src-35] · [North Troy BNSF listing][src-36] · [Union Pacific terminal notice][src-30] · [Vulcan Q2 report][src-37]

### D · Theory-Kill on deployable bounds and Scale-Check on decisions

Three attacks limit release. First, the 25,000-st maximum for local supply gives +$12,000 only with enough usable rail throughput. At 5,000 st of terminal throughput the same $3/st, $18,000 terms give **−$3,000**. Capacity, availability and counterparty rights enter the joint feasible set before the sign does. Opening eligible yard stock can meet demand with zero current production or receipts. Gross inward flow can coexist with equal outward flow. Specify the stock basis and which alternate supply is removed before calculating shortfall. These attacks block transporting the toy rule, and the original known answer holds under its assumptions.

Second, world-by-world optimization can give a false sign even with exhaustive enumeration of every world. Two worlds have the same public observation at dispatch. The no-booking action must pick route 1 or 2 before an outage is known. Losses are (0,10) and (10,0) dollars in the two worlds. Booking a guaranteed lane costs $3 in either. Taking a separate minimum within each world gives no-booking cost $0 and spurious uniform advantage. A frozen route has worst cost $10; even randomization has minimax expected cost $5. An independent checker needs a common decision-time information set, frozen comparator and observable recourse, plus primal feasibility, objective and outer certificate checks. Use this fixture before certifying paired recomputation. Public cards distinguish a certified sign, a witness of both signs, an unresolved solver gap, all actions infeasible and exact indifference. A solver gap need not have a flip witness.

Third, §6.9's action coverage needs independent and resolvable opportunities. With iid blocks, wins nested in actionable, and per-block win/actionable probabilities .75/.80, the joint 20/30 and 24/30 pass probability is **0.60352**, despite the isolated win tail of 0.89427. This is a sensitivity, as B6 correctly disclaims joint power. Likewise 0/3 held-jurisdiction failures leaves a one-sided 95% upper failure bound of 63.16% under iid sampling. Thirty nested site or county blocks cannot replace three jurisdictions. Predeclare the opportunity frame, minimum material volume, exact fallback, affected cost, independent inputs and outcome expiry before recruiting cases. Include abstentions/outages in the assigned denominator. If the thresholds fail after the allowed revision, keep the structural map and retire the default decision engine. If cases cannot resolve, the empirical gate stays pending.

The attack on the existence of a correct conditional bound fails. The monotone B6 example has exact extrema, and tight observable constraints can exclude one sign. The finding supports an independently checkable publication rule and gives no measured DFW action coverage.

## 3. Integration tests against sibling passes

| Seam | Cross-check and decision |
|---|---|
| Crate count and build order | B1 §6.3 places the sealer in the gym as a separate binary/user and puts ingestion/geometry outside main. B5 §6.5 defers market, plant and world to M1 and gives the sealer a crate. B2 §6.1 and B4 §6.1 define logical modules. Use B5's narrower M0 and B1's isolated artifact boundary. A separate least-dependency sealer package is justified when package graph isolation needs it; verify the build closure and OS boundary. Use one wire/claim contract and one tally/recon owner. At M0 the twin needs a tabular DTO and ordinary projection, with the market, geo and plant code as later fixture consumers. Defer a twin or projection-service crate. |
| Toolchain | `asupersync@22b64e628` (0.7.0) pins nightly-2026-08-31. Cargo.toml:142–149 includes default `nightly-outcome-try`, but `build.rs:63–80` disables that path on stable E0554. `src/lib.rs:102` needs nightly when SIMD is enabled. `frankenscipy@f16c708bc:crates/fsci-linalg/src/lib.rs:1` uses unconditional `portable_simd`. `frankentui@0cfce8dd:crates/ftui-runtime/src/lib.rs:1–2` has Unix nightly features. The B1 probe's first-line matcher falsely labels the comment-heavy SciPy/TUI toolchain files as floating. These, NetworkX `16d42659c`, and fsqlite `17176dfe4` pin the same date. Keep the pin as closure policy and label feature requirements by target. Stable compilation of any selected closure remains **[U]**. |
| Forecast lane | B3 §3.4 and B5 independently count 43 stone + 42 S&G = 85 state cells among 100 nominal in Q2. B3 leads USGS/WPU1321, relevant to the national observation view. B5's potential 24-month skill lane is state DOT awards for installed-item prices, relevant to procurement on that contract. TxDOT dashboard quantity comes from the engineer's estimate, so bid-row quantity equality can be tautological. Register actual first award, explicit addenda/lot/unit, publication and cancellation/outage rules. MOR_CASE Part H and B4 §6.2's freight basis prohibit treating a construction-item bid as a quarry price. [TxDOT dashboard][src-38] · [TxDOT field definitions][src-39] |
| Forecast and dispatch power | B3 and B5 scripts reproduce 238 effective loads for a first-request $0.16/st effect, SD $0.80/st, 250 loads/day. At ICC .05/.20, 12.80/48.36 days equals 13/49 whole shipping days. N=12 is B5's separate agent-rank cohort (0.830 at true .70 in its Fisher-z approximation). R1:718–733 effectively used eight periods with mismatched per-period counts for a four-quarter design. B3/B5's 85 USGS cells with ICC .05–.30 give 65.38–12.98 effective/year, 2.37–11.94 years to fixed 155 under independent quarters. One monthly PPI has at most 24 prints in two years. B5's 25 DOT items/month gives 202.7 effective/year at ICC .02 (341 in 1.68 years) or 136.4 at .05 (2.50 years). B3's 325 and B5's 341 are distinct anytime sensitivities. Start tapes and measure dependence on frozen releases. No positive forecast-skill qualification is established. |
| Fidelity | B2 §6.6 moves from reduced T0 to T1/T2 on intervention-sensitive rank and uncertainty. B1's proposed Whiten solver belongs behind that plant interface, with B5's M1 four-SKU loop first. The checked Python mirror reproduces losses 70.699661/250 = 28.28% and 85.340289/400 = 21.34% if overflow is used without bypass, and adding bypass restores balance. Native adapter qualification remains **[U]**. B2's exact cases reproduce 0 / 1,763.59 / 2,850 USD/h marginal hour duals. B6 raw site tiers cannot select the fidelity or infer available throughput. |
| Identity and delivered economics | B4 §§6.1,6.4 assigns distinct source, site, gate, lot, legal entity and project IDs. B6's `HasGate` and qualification must refer to those domains. The catalog probe reproduces RSLA divergence on 57/65 shared keys. North Troy is a specific control. Source qualification does not qualify a yard lot, a different use, or a load after expiry. B4 reproduces $240k yield / $600k price / $360k queue as separate FA-1 annual ceilings. Preserve commitment, capture and basis before comparing or combining them. |
| Authority, projection and scoring | B3 §§6.1,6.8 commits policy and cutoff/interpreter/worlds in its ConfirmationRequest. B7 §§6.1,6.5 owns world/principal/purpose, mandates, action classes and plan of record. A DecisionCard is a shared comparative content schema with B4/B8 projections. B7's grant determines visibility and the separate effect path. Register forecast with external time evidence. A seed with a renamed rival can still encode exact private data. Carry rights into the derived artefact and seal it with access and family holdouts. |
| Mass, freight and money | B2 §§6.1,6.4 sends dry mass, moisture and lot/custody genealogy. B4 §6.2 owns delivery and billable mass, customer freight billing and separate carrier liability. B8 §§6.1–6.2 values the cost lot and bridge settlement, with principal/agent treatment and legal-perimeter elimination. One physical shipment can have several charges and modal legs. Stable event/source ID, splits and legal-perimeter keys prevent twin flow, ticket, purchase and transfer from becoming duplicate inputs. |

Sibling probes `b1_whiten_circuit_test.py`, `b1_substrate_and_txdot_probe.py`, `B2_refuters.py`, `b3_gym_checks.py`, `b4_known_answers.py`, `b5_primary_data_audit.py`, and `b5_wedge_gates_and_ka.py` (under `deliverables/scripts/`) all exited 0 using `python3 -I`. B5's limestone/dolomite 6.8× ratio in its 123-row screen reproduces for state hours, its cutoffs and its deduplication. B6's 51 links use federal operator hours and different eligibility. Similar dispersion across those frames is descriptive.

## 4. Dispositions

| ID | Target verdict | X6 disposition | Decisive evidence | Plan action |
|---|---|---|---|---|
| H-B6-A | KILL | UPHOLD | Identical hours/totals; opposite rail decisions | Retain explicit rake baseline. |
| H-B6-B | DOWNGRADE | DOWNGRADE | Prior reversal; PA 51 links and no tested state transfer | Scenario feature only until support-aligned transfer. |
| H-B6-C | SURVIVE amended | AMEND | 2014 inclusion, 2026 discovery, and use-specific material 019 | Candidate graph plus independent segment certificates. |
| H-B6-D | SURVIVE amended | DOWNGRADE | Per-world recourse can invert a verified sign; actionable denominator unproven | Keep conditional bounds; gate default decision engine. |
| §0–1 shared spine and two views | Adopt | UPHOLD | MSHA, USGS and APO describe different populations | One snapshot registry, grain-specific views. |
| §6.1 crates, scheduler | Adopt | AMEND | B1/B5 disagree; §3 | Defer optimizer extraction. Bound immutable jobs under one runtime. Refuse on incomplete proof. |
| §6.1 observations and time | Adopt | AMEND | Corrected files can carry old effective dates | Enforce validity, first availability and actual recording separately; mark late recoveries as retrospective. |
| §6.1 append-only and rolls | Adopt | AMEND | Same stock transits multiple legs; release versions overlap | Canonical event keys, support checks, component aggregation and shared draws. Retain native rows. |
| §6.1 manifest and claims | Adopt | AMEND | Empty feasible sets imply vacuous universal signs; independent checker needs context | Bind nonemptiness, information cut, variant coverage, rounding enclosures and assumption digests. |
| §6.1/7 decision and seed types | Adopt | AMEND | Scenario comparators differ if decisions can see hidden state | Share card schema. Seal priors, timetable and holdouts. |
| §6.2 site/element/ownership | Adopt | UPHOLD | Exhibit 95 and merger checks | Keep regulatory controller, operator, physical site, asset and legal parent edges. |
| §6.2 candidate blocking/grades | One-mile index and A/B/C/U | AMEND | Terminal offsets, missing centroids, hosted portables and APO exemptions limit recall | Audit candidate recall before grades. Add county, vicinity and alias fallback. Grades are relation- and time-specific. |
| §6.2 mobile episodes | One host per period | AMEND | Two sequential sites can share a calendar quarter | One allocation for each concurrent operating interval. Roll hours and mass up after identity resolution. |
| §6.2 gate resolution | Adopt | AMEND | A photo or address leaves restrictions and site access unresolved | Use direction, vehicle, validity and purpose in reachability. |
| §6.3 mass/capacity and hours | Adopt | AMEND | Sold/use, extraction, capacity and spare output differ | Separate observation operators. Freeze no-hours and hours baselines before growing the hurdle model. |
| §6.3 model tiers A/B/C/X | Adopt | AMEND | Pre-dedup hour bins can miss high-value transfer sites; scope exclusions can hide candidates | Budget by decision leverage. Preserve unresolved product-use mass, including recycled supply. |
| §6.4 DOT/demand formation | Adopt | AMEND | Same advertised quantity can be copied to bid tabs; authorizations need conversion and timing | Score pre-release requirements, installed awards and placement on separate outcomes. Abstain on unsupported other uses. |
| §6.4 deficit and substitution | Adopt | AMEND | Zero net receipts does not identify supply mix; 10 st from opening stock | Publish net flow, eligible stock service, shortfall and displacement independently. Keep scenario choice conditional. |
| §6.5 truck/cost and coverage | Adopt | AMEND | Pinned helper defaults to 1.0, zero start offsets; cheaper last mile can cost more overall | Validate weighted directed turn graph, explicit source costs and independently measured route evidence. |
| §6.5 rail/water/trade | Adopt | AMEND | Carrier notice and depot maps see connectivity at distinct grain | Carry possible/verified rights per leg. Aggregate FAF/STB/USACE/Census sources at native supports. |
| §6.5 stock/flow reconciliation | Adopt | UPHOLD | Stock, gross and net counterexamples conserve | Include in-transit, captive transformations, receipts, loss and residual with typed basis. |
| §6.6 lineage/holdouts | Adopt | AMEND | Common publisher inputs, owner grouping and revisions survive chronological splits | Leave source and owner blocks out, freeze cutoff, count unresolved rows. |
| §6.6 R8 B1 annual | ±3% | AMEND | Dual-vintage ±3% S&G overlap is just 895.31–896.10 Mt | Separate discrepancies and reference releases; fit counts as reconciliation. |
| §6.6 R8 B2 state annual | ±10%/20% | AMEND | This is publisher accuracy unless independent state returns match | Separate release and physical output tests. |
| §6.6 R8 B3 seasonality | Top 20, 3 pp | AMEND | First quarter/calendar annual denominator may mature at different times | Freeze numerator/denominator vintage and eligible states. |
| §6.6 R8 B4 price ranks | Spearman ≥.80 | DOWNGRADE | State mix/unit-value overlap and coarse support | Monitor only until matched, disjoint blocks beat baseline. |
| §6.6 R8 B5 major volume | Volume tolerance | AMEND | Audited issuer shipments change with acquisition | Freeze volume basis and perimeter by filing. |
| §6.6 R8 B6 major ASP | ASP tolerances | AMEND | Reported ASP fell while organic rose | Keep exact metric and volume basis. |
| §6.6 R8 B7 indices | Index growth/turn | AMEND | Short, serially dependent tape | Fix series ID, vintage, turning rule and uncertainty. |
| §6.6 R8 B8 fuel | Diagnostic | DOWNGRADE | One issuer episode cannot identify pass-through | Use matched price basis and declare scope. |
| §6.6 R8 B9 MSHA | Diagnostic and forecast | AMEND | Fitted hours repeat input | Score only new vintages. |
| §6.6 R8 B10 case | Replay plus blind case | AMEND | Two archived endpoints share one case/asset group | Score separately sourced discovery and negative controls. |
| §6.6 R8 B11 water | Conditional diagnostic | DOWNGRADE | Great Lakes mapping/coverage **[U]** | Verify commodity and measurement overlap. |
| §6.6 R8 B12 employment | Conditional diagnostic | DOWNGRADE | NAICS lineage **[U]** | Verify establishment scope and MSHA overlap. |
| §6.7 claim ceilings and verbs | Adopt | AMEND | Alias/registry success supplies no new evidence or authority | Typed receipts and bounded candidate/refusal calls. Reuse B3/B4/B7 verbs. |
| §6.8 DFW pilot | First metro seed | UPHOLD | New contemporary candidate challenge is available | Freeze candidate, eligibility and service scores. No 2026 complete coverage claim. |
| §6.8 draws/projection | Adopt | AMEND | Projection can concentrate prior mass on constraint boundaries | Compare mass near boundaries, rejection and pre/post ranks. Keep structural witnesses outside weighting. |
| §6.9 M0 | 12/12 | AMEND | USGS measurement and identical-information counterexamples | Add sold/use, reversal and information-cut fixtures. |
| §6.9 M1 | 0/60 | AMEND | Pooled false-positive rate cannot show recall or hard-stratum rates | Count family/row clusters separately and sample known positives independently. |
| §6.9 M2 transfer | 25/30 | DOWNGRADE | At most 3 jurisdiction transfers, with PA support unadjudicated | Permit/group/county gates remain separate; pending until usable. |
| §6.9 M2 route | 24/30, no false certs | AMEND | Correct miles can mask an illegal or unserved route | Score physical, legal, eligible and operable labels separately. A documented unknown is no verified positive. |
| §6.9 M2–M3 decisions | 24/30 plus 20/30 | AMEND | Joint power and counterfactual availability differ from the marginal win count | Freeze action information and holdout receipts; one revision then fallback. |
| §6.9 scale | Second metro and ≥1 scored family | AMEND | Accurate state forecast is orthogonal to graph or site generalization | Promote each support independently. |
| §6.9 OPEN defaults | Fail closed | UPHOLD | Rights, units, chronology, scope and resolution remain partial | Separate withheld, unknown, conflicting, unauthorized and observed zero. |
| §7 flagship test | Domain falsifier (b) fails | UPHOLD | Free pay-item and estimate method at requirement support | FA-1/FA-3 need site operations for throughput; FA-2 needs service terms; FA-4 needs accounting and rights; FA-5 gets candidate graph. |

## 5. Decisive premises for adjudication

1. Compare Potter rows 975–983 with the published subtotal and statewide total.
2. Open MIS Tables 2/4 and verify that the physical observation operator represents producer sold/use.
3. Compare June CRSQC and BRSQC for producer 0050448, material 019.
4. Ask whether blind candidate discovery returns the April 2026 Denison terminal without treating announced reach as a delivered contract.
5. Run the two-world route policy fixture and reject world-specific routing before the outage is observable.
6. Census the distinct resolver-supported DFW opportunity clusters before calling the 30-block design powered.
7. Check the VA–MSHA dated permit/year join for a protected set with independently adjudicated hours and mass basis.
8. Check asupersync's E0554 branch and the resolved main dependency feature list before asserting the nightly requirement.

Bead receipts. `br` verified all four X6 description appends from the Brenner workspace (`bb-km6`, `bb-9z4`, `bb-9ku`, `bb-l0k`).

[src-1]: https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf
[src-2]: https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf
[src-3]: https://ordsext.epa.gov/FLA/www3/state_files/state_combined_ri.zip
[src-4]: https://www.openstreetmap.org/copyright
[src-5]: https://www.justice.gov/atr/case-document/file/502356/dl
[src-6]: https://www.govinfo.gov/content/pkg/FR-2014-07-09/pdf/2014-15959.pdf
[src-7]: https://www.justice.gov/atr/case-document/file/502321/dl
[src-8]: https://ir.martinmarietta.com/news-releases/news-release-details/martin-marietta-completes-divestitures
[src-9]: https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf
[src-10]: https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf
[src-11]: https://www.sec.gov/Archives/edgar/data/1621563/000095010325001807/dp224739_ex9901.htm
[src-12]: https://www.sec.gov/Archives/edgar/data/1739445/000114036126040596/ef20084131_8k.htm
[src-13]: https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp
[src-14]: https://arlweb.msha.gov/OpenGovernmentData/DataSets/MineSProdYearly_Definition_File.txt
[src-15]: https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use
[src-16]: https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf
[src-17]: https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx
[src-18]: https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsStatewideProductionSummary.pdf
[src-19]: https://energy.virginia.gov/mineral-mining/mineralmining.shtml
[src-20]: https://energy.virginia.gov/mineral-mining/documents/NEWSLETTER/DMMNewsletter_July2025.pdf
[src-21]: https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2020_oklahoma_minerals_production_by_county_product_and_company.pdf
[src-22]: https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf
[src-23]: https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/USGS_Aggregates_Data-1971-2023.xlsx
[src-24]: https://www2.census.gov/programs-surveys/popest/tables/2020-2025/state/totals/NST-EST2025-POP.xlsx
[src-25]: https://www.tceq.texas.gov/permitting/registration/aggregates/aggregate-production-operations-how-to-register
[src-26]: https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-ex95.htm
[src-27]: https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/pits-quarries-guide.html
[src-28]: https://www.sec.gov/Archives/edgar/data/916076/000119312526447418/mlm-20260930.htm
[src-29]: https://highways.dot.gov/sites/fhwa.dot.gov/files/EE_Guidance_Manual_FP-24.pdf
[src-30]: https://www.up.com/news/growth/dolese-denison-rock-terminal-260409
[src-31]: https://rosap.ntl.bts.gov/view/dot/92758
[src-32]: https://www.stb.gov/reports-data/waybill/
[src-33]: https://www.vulcanmaterials.com/construction-materials/facilities/north-troy-quarry
[src-34]: https://www.vulcanmaterials.com/construction-materials/facilities/dallas-yard
[src-35]: https://www.vulcanmaterials.com/construction-materials/facilities/frisco-yard
[src-36]: https://transloading.vulcanmaterials.com/rail/oklahoma-rail
[src-37]: https://www.vulcanmaterials.com/news-and-events/press-releases/2026/vulcan-reports-second-quarter-2026-results-122509
[src-38]: https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-tabulations-dashboard.html
[src-39]: https://www.txdot.gov/content/dam/docs/division/tpd/txdotconnect/bid-tabulations-dashboard-txc-job-aid.pdf
