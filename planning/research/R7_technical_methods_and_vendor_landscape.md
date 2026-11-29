# R7 — Technical Methods and Vendor Landscape for FrankenAggregates

**Task:** R7 (planning research) · **Access date for every web anchor:** 2026-11-28 · **Status:** research input to the design plan, not a spec.

**Label legend.** FACT = verified on the cited source during this pass. FACT[U] = cited, but not verified against the primary source in this pass (seen only via a secondary source, abstract, search snippet, an older edition, or recalled standard formula with its canonical citation). DESIGN = a proposal for FrankenAggregates (FA). HYPOTHESIS = a falsifiable claim, with its test named. TARGET = a performance or quality goal. OPEN = unresolved. Numbers without a label are derived arithmetic from labeled inputs; the inputs are given beside them.

**Anchors.** URLs are given in full. `DR1:n` / `DR2:n` point to line *n* of the owner's research files `deep-research-results-chatgpt.md` and `deep-research-results-chatgpt-jeprompt.md`. "Metso CSH5" is the *Metso Crushing and Screening Handbook, 5th ed.*, read in full text from https://www.ausimm.com/globalassets/insights-and-resources/minerals-processing-toolbox/metso_handbook_fifth_ed.pdf. "VMC-10K-2025" is Vulcan Materials' FY2025 Form 10-K (filed 2026-02-19): https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm. "MLM-10K-2025" is Martin Marietta's FY2025 Form 10-K (filed 2026-02-19): https://www.sec.gov/Archives/edgar/data/916076/000119312526059193/mlm-20251231.htm.

**How this pass was run, and its limits.** The planned parallel sub-agents could not start because the session's concurrent-agent limit was reached, so one agent did all nine topics. Part-way through, the shared web-search quota for the session ran out. After that, only direct fetches of known URLs were possible, and several publishers (MDPI, Wiley, U. Chicago Press, CORE, justice.gov case pages) refused automated fetches. As a result, the equations of the classic comminution, classification, fragmentation and spatial-IO literature are mostly **FACT[U]**: canonical forms with canonical citations, not re-read from the original papers. Regulatory, SEC, USGS, ATRI, MSHA, Metso-handbook, autonomy and vendor-ownership claims were mostly verified against the source (**FACT**). Section 4 lists the verification backlog.

---

## 1. Executive summary — 24 decision-relevant findings

1. **The MSHA silica rule does not currently bind metal/nonmetal (MNM) mines, and it is being rewritten.** The Eighth Circuit stayed compliance with the 2024 Respirable Crystalline Silica Rule on 2025-04-11. MSHA's Program Information Bulletin P26-01 (issued 2026-04-09) says MSHA "will continue to enforce the existing MNM standards" (30 CFR 56.5001, 56.5005, 57.5001, 57.5005) and will delay the conforming amendments that were due 2026-04-08 (FACT, https://www.msha.gov/compliance-and-enforcement/compliance-assistance/program-information-bulletins/p26-01). On 2026-11-10 MSHA announced a new proposal. It keeps the 50 µg/m³ 8-h TWA PEL, but citations would issue only on MSHA's own samples, periodic-evaluation sampling would go, and medical exams for new MNM miners would become voluntary. It was scheduled for the Federal Register on 2026-11-12, with comments due Jan 11 and a hearing on Dec 15 (FACT, Safety+Health 2026-11-11). **DR1:95 states the 2026-04-08 MNM date without the stay. R7 corrects it.** DESIGN: model regulation as a *regime-switching* object (stayed / proposed / final) rather than one compliance date.

2. **Fast crushing baseline: a Whiten-type matrix model per crusher.** Product p = (I − C)(I − B·C)⁻¹·f, with classification C(x) set by K1, K2, K3 and K1/K2 regressed on CSS, throughput, F80, liner age and throw (FACT[U], Whiten 1972; Andersen & Napier-Munn). The model is linear in the feed vector. Precomputing it over a grid of CSS values makes a crusher evaluation cost one small matrix–vector product, which suits many sealed-world runs. Evertsson's compression-zone model and DEM are the ADVANCED reference for producing calibration tables offline (FACT[U]).

3. **Screens have a ready-made, citable capacity model that includes moisture.** Metso CSH5 gives Area = Qu·S/Qspec, with Qspec = A·B·C·D·E·F·G·H·I·J·K·L. The moisture factor L is 1.0 at ≤3%, 0.85 at 3–5% and 0.7 at 6–8%. The efficiency factor J runs from 1.4 at 70% efficiency to 0.9 at 96% (FACT, Metso CSH5 §4). Combined with a partition (efficiency) curve, this is the BASELINE screen.

4. **Yield and availability dominate quarry profit, so the gym must model them first.** In Metso's worked example, +1% saleable yield gives +5.2% profit, +1 point of process availability gives +4.3%, and "a ten day stoppage can wipe out the entire annual profit" (FACT, Metso CSH5 §6). DESIGN: scoring should weight yield, availability and product balance at least as heavily as tons.

5. **Reduction-ratio limits set the number of crushing stages.** Typical F80/P80 ratios are: primary gyratory 6–8, jaw 3–5, HSI 5–8, secondary cone 3–4, tertiary cone 2–3.5, VSI rock-on-rock 1.5–2, VSI rock-on-anvil 1.5–3. Further rules: cones should not take −5 mm feed or more than 3% moisture; the final stage should run at 100% load (choke), secondary at 80% and primary at 70% (FACT, Metso CSH5 §6).

6. **Shape (flakiness) depends on which stage made each fraction, not only the final CSS.** In Metso's granite example, the 4–16 mm product is 29.3% flaky when it comes from all stages and 14.0% when all of it comes from the tertiary cone (FACT, Metso CSH5 §6). DESIGN: carry shape as a mass-weighted attribute per stream and per stage of origin.

7. **Theoretical vs observed comminution energy.** Bond's law E = 10·Wi·(1/√P80 − 1/√F80), with Metso's test-database mean Wi = 12.8 (n = 1,432, sd 5.6), gives about 0.81 kWh/st for 400 mm → 16 mm. Metso's medium-hard-rock flowsheet example implies about 1.23–1.33 kWh/t of *crusher* draw (279–389 kW at 227–293 t/h). Both come from Metso CSH5; the arithmetic is derived. Whole-plant kWh/t, including screens and conveyors, is OPEN (§2.13).

8. **Kuz-Ram is cheap but biased, and must be calibrated per site.** In 12 limestone-quarry blasts, uncalibrated Kuz-Ram predicted X50 32.6–39.9% higher than WipFrag image analysis. Refitting the rock-mass coefficient from 0.06 to 0.0383 fixed it (FACT, Tosun et al. 2014, Arch. Min. Sci. 59(2):477–488). Kuz-Ram is also known to under-predict fines (FACT[U]). BASELINE: Kuz-Ram or KCO/Swebrec with a learned rock factor per site and bench. ADVANCED: JKMRC crush-zone or two-component models for fines.

9. **Blast-vibration and airblast limits exist as tables, but the federal tables are for coal.** 30 CFR 816.67 (SMCRA, coal) sets PPV limits of 1.25 / 1.00 / 0.75 in/s at 0–300 / 301–5,000 / >5,000 ft, scaled-distance factors of 50 / 55 / 65, W = (D/Ds)² per 8 ms, airblast limits of 134 / 133 / 129 dB peak (0.1 / 2 / 6 Hz flat) and 105 dBC, and a flyrock limit of "not more than one-half the distance to the nearest dwelling" (FACT, LII). Quarry limits are set by states and localities and vary. DESIGN: a per-jurisdiction parameter table; state-level values are OPEN.

10. **Aggregates majors file S-K 1300 *summary* disclosures with no per-property technical reports.** Vulcan says "no individual mining property is individually material". It reports 16.6 Bt of proven and probable reserves (13.8 Bt or 83% production-stage, 63% on owned land). It values reserves and resources at average prices of about **$14.30–$28.10/t by market** (FACT, VMC-10K-2025). Martin Marietta says "No individual quarry or mine is material", reports about 85 years of reserves, nets reserves of mining and plant losses, and excludes setbacks (FACT, MLM-10K-2025). Rule 229.1303 permits aggregation by "regions … state, groups of states" (FACT, LII). DESIGN: the gym's reserve-disclosure generator can use this grammar, and agent reserve claims should be audited against it.

11. **Quality is a vector of thresholds plus noisy tests plus a source-approval state machine.** Examples: ASTM C33 class 4S LA abrasion ≤50 and MgSO₄ soundness ≤18 (older edition, FACT[U]); fine-aggregate −75 µm ≤3.0% for concrete subject to abrasion and ≤5.0% otherwise (FACT[U]); ASR concrete-prism test 0.04% at 1 year (FACT[U] via FHWA/NCHRP); miniature concrete prism ≤0.030% at 56 days (FACT[U] via NCHRP 1083D). TxDOT's AQMP samples rated sources "at least twice a year" and publishes rated source values (RSLA, RSSM, RSMD, RSAI). The AQMP does **not** exempt project-level QA (FACT[U]; catalog text seen via search; TxDOT PDFs not fetched).

12. **In stockpile tonnage, density and moisture error can outweigh drone volume error.** Peer studies report UAV-vs-TLS volume deviations of about 0.9–1.9% depending on ground-control-point (GCP) count and flight height (FACT[U]). Propeller *claims* 1–3 cm vertical accuracy and "97–99% volumetric accuracy" (vendor claim, FACT that it is claimed). DESIGN: tons = V·ρ_bulk·(1 − w_wet). Propagate σ_V, σ_ρ and σ_w explicitly, and keep reconciliation variance as a first-class reported quantity rather than a plug (DR1:124).

13. **Freight equivalences and mode shares come from primary filings.** Vulcan: a truck carries 20–25 t; a railcar holds 4–5 truckloads; a barge 65 truckloads; its ocean vessels 2,500 truckloads; about 80% of shipments go directly by truck (FACT, VMC-10K-2025). ATRI's 2026 update puts the 2025 average truck operating cost at **$2.336/mi** (+3.4%) and $1.854/mi excluding fuel (FACT, ATRI 2026-07-15). ATRI's 2025 per-hour figure for 2024, $90.89, is FACT[U]. Vocational dump-truck rates are not published by ATRI and are **OPEN**.

14. **Legal payload is a table problem.** Federal limits are 20,000 lb single axle, 34,000 lb tandem, 80,000 lb gross, plus the Bridge Formula W = 500·(LN/(N−1) + 12N + 36). 23 U.S.C. 127 also lists state carve-outs, for example Michigan's 1982 laws, Kentucky segments up to 120,000 lb, and New Hampshire dump-trailer combinations up to 99,000 lb (FACT, LII). DESIGN: a per-state, per-configuration legal-payload table that drives tons per load.

15. **Rail costing has a public reference implementation.** STB's URCS Phase III is a downloadable Excel workbook that costs individual movements. The latest data year is 2024 (page dated 2026-03-20). The 2024 Public Use Waybill sample may contain masked revenue (FACT, stb.gov). DESIGN: an URCS-like parametric rail cost (fixed per car plus per car-mile plus switching) as BASELINE, and a URCS-replica as ADVANCED.

16. **Water and ocean logistics are contracts, not only costs.** Martin Marietta's Bahamas and Nova Scotia contracts of affreightment are take-or-pay, with minimum and maximum volumes, and expire in 2026 and 2027. Minimums were met in 2025 (FACT, MLM-10K-2025). Vulcan's Calica (Mexico) and Puerto Cortés (Honduras) production and sales are halted, with a NAFTA arbitration pending (FACT, VMC-10K-2025). DESIGN: contracts of affreightment and sovereign/permit loss belong in the gym as first-class objects.

17. **Market-model BASELINE: delivered-cost logit with capacity limits and source qualification.** The pieces are a logit over delivered cost (FOB + freight + queue time), capacity-constrained suppliers, and DOT-qualification gating. Hotelling/Salop provide the analytic sanity checks. ADVANCED: a Miller & Osborne-style structural spatial price-discrimination model (FACT[U] for the literature). DOJ aggregates cases define markets by *product × qualification × locality* (DR1:17, DR1:224). A SSNIP harness belongs in scenario validation.

18. **Per-capita demand, derived as a sanity anchor.** U.S. construction aggregate in 2025 is about 1.95 Gt: 72% × 1.5 Gt crushed stone (FACT, USGS MCS 2026) plus 0.87 Gt construction sand and gravel (DR2:5). Divided by about 340 million people (Census V2024, FACT[U]), that is **≈5.7 t (≈6.3 short tons) per person per year**. Including non-construction crushed stone it is about 7.0 t. DESIGN: demand should be generated bottom-up (lane-miles, starts, square footage) and *checked* against this anchor, not driven by it.

19. **Price levels for calibration.** The USGS 2025 average unit value of crushed stone is $18.50/t (metric), up from $13.26 in 2021 (FACT). Vulcan's Q3 2026 freight-adjusted ASP is $22.84/t (DR2:15). Vulcan's reserve price assumptions span $14.30–$28.10/t (FACT). Together these bound the gym's gate-price distributions.

20. **Autonomy in aggregates is real but unaudited.** At Cat/Luck Stone's Bull Run, Cat 777 trucks went live in November 2024 and had hauled more than 3.5 Mt by September 2026. On 2026-09-16 two Cat 775 fleets were announced for Boscobel and Bealeton, the first autonomous haulage on the 775 (FACT, Global Mining Review). Pronto reports Heidelberg Materials' Lake Bridgeport, TX quarry passed 2 Mt with a mixed Cat/Komatsu fleet (FACT[U]; BusinessWire 2026-01-15 seen via search). Pronto bought SafeAI in July 2025 (FACT[U]). **No public productivity or cost numbers exist** (FACT: none reported in the Cat release). DESIGN: model autonomy as a capex/opex option with an *uncertain* productivity parameter.

21. **Ticketing/dispatch has consolidated around Command Alkon**, a Thoma Bravo portfolio company. It acquired Trimble's Construction Logistics business (completed about 2020-11-02), Libra Systems (Dec 2020), Marcotte Systems (Jul 2024) and Ruckit (date OPEN). In September 2024 it committed $20M to "Aggregates and Asphalt Cloud" Dispatch and Scale Ticketing, said to be available in early 2025 (FACT[U]; press and trade coverage seen via search). DESIGN: Command Alkon (CONNEX/COMMANDseries) is likely FA's #1 read-only connector target for ticket truth.

22. **Equipment OEMs expose telemetry APIs.** Metso Metrics is cloud telematics with a "Production Tracker" (conveyor mass flow) and an external API to customer systems (FACT[U], Rock Products 2024-05-06). Weir acquired Motion Metrics (machine vision) in a deal announced November 2021 for an initial CAD$150M (FACT[U]). DESIGN: OEM APIs are read-only telemetry sources; FA reconciles them against tickets and surveys.

23. **Aggregates-native AI start-ups are thin, and none found is an "evidence-native operating layer".** Activity clusters in autonomy (Pronto), blast design (Strayos, about $1.9M raised per CB Insights, FACT[U]), dump-truck dispatch and e-ticketing (TRUX, Tread, HaulHub with about $35M raised, FACT[U]), and pricing/CRM (Slabstack, BulkSource BidSmart, PriceBee; PROS at Tarmac UK) (FACT[U]). No vendor found reconciles tickets, belt scales, surveys, lab and telemetry *and* scores decisions counterfactually. That gap is FA's lane (DESIGN; HYPOTHESIS: holds after a fuller vendor scan, test in §4).

24. **Steady-state flowsheet models miss the dynamics that decide shippable tons.** Asbjörnsson's Chalmers theses (2013 licentiate, 2015 PhD) build time-dynamic crushing-plant models (wear, mechanistic crushers and screens, segmented variable-speed conveyors, bins with segregation) running in real time against a PLC/HMI (FACT[U], Chalmers records). DESIGN: FA's plant should be a discrete-time model with surge bins and stockpiles. Steady-state PBM is used inside each tick.

---

## 2. Detailed findings by topic

Each method is written up as: governing equations → parameters → validity domain → data needed → published accuracy → **BASELINE vs ADVANCED** for the gym.

### 2.1 Crushing models

#### 2.1.1 Population-balance (matrix) crusher models — Whiten, Andersen–Whiten, JKMRC

**Governing equations (FACT[U]; Whiten 1972, *J. S. Afr. IMM*; Napier-Munn et al. 1996, *Mineral Comminution Circuits*, JKMRC; the standard textbook form is in R. P. King, *Modeling and Simulation of Mineral Processing Systems*, crusher chapter).** Discretize sizes into n classes, typically a √2 sieve series. Let **f** be the feed mass vector and **p** the product vector.

- Classification matrix **C** = diag(C(x_i)). C(x) is the probability that a particle of size x is selected for breakage:
  - C(x) = 0 for x < K1
  - C(x) = 1 − ((K2 − x)/(K2 − K1))^K3 for K1 ≤ x ≤ K2
  - C(x) = 1 for x > K2.
- Breakage (appearance) matrix **B**: lower-triangular, with B_ij the fraction of broken class-j mass reporting to class i. Classic forms:
  - Broadbent–Callcott: B(x, y) = (1 − e^(−x/y))/(1 − e^(−1)).
  - JK t10 family: t10 = A·(1 − e^(−b·Ecs)), with the full product size distribution reconstructed from t-curves (FACT[U]).
- Internal mass balance x = f + B·C·x gives **p = (I − C)·(I − B·C)⁻¹·f**.
- Andersen & Napier-Munn regress the classification parameters linearly on operating variables (FACT[U], SysCAD help, which was blocked from direct fetch; MDPI *Minerals* 14(9):919 abstract):
  - K1 = a0 + a1·CSS + a2·TPH + a3·F80 + a4·L_mantle
  - K2 = b0 + b1·CSS + b2·TPH + b3·F80 + b4·LinerAge + b5·Throw.
  Their 1988/1990 work adds a single-particle-test breakage function and a power prediction (FACT[U]).

**Parameters.** K1 is the size below which no breakage occurs; it scales with CSS. K2 is the size above which every particle breaks; it scales with OSS/CSS + throw. K3 shapes the curve, typically about 2–3 (FACT[U]). Breakage parameters (A, b) or t10 come from drop-weight tests and are rock-specific.

**Validity domain.** Steady-state, well-mixed, choke- or near-choke-fed compression crushers. The classification and breakage functions are assumed independent of CSS once fitted for a given rock and crusher, which is what lets one simulate other CSS values (FACT[U], King notes). The model does *not* represent shape, wear progression (beyond the liner-age regressor), or chamber packing limits.

**Data needed.** Feed and product PSD at three or more CSS settings and two or more throughputs, power draw, liner age, and drop-weight or t10 tests.

**Published accuracy.** Calibrated Whiten/JKSimMet models of granite aggregate circuits are reported to match plant PSDs with "high correlation", but the published excerpts give no standard error metric (FACT[U], Universiti Sains Malaysia Juru granite studies). **OPEN:** there is no published cross-site validation statistic for aggregates. FA should publish its own (§3).

**Gym recommendation.**
- **BASELINE (DESIGN):** precompute T(CSS) = (I − C)(I − BC)⁻¹ for each crusher on a CSS grid (for example 1 mm steps, 20–30 size classes) and interpolate between grid points. Each tick then costs one matrix–vector product. Add a wear-drift term (K1, K2 drift with liner tonnage) and a capacity curve that caps throughput by CSS.
- **ADVANCED:** Evertsson-type mechanistic model or DEM run offline to *generate* T(CSS, wear, rock) tables and capacity curves.
- **HYPOTHESIS:** a 25-class Whiten emulator reproduces an Evertsson/DEM reference product PSD within ±3 percentage points cumulative passing at every sieve over the operating CSS range. Test: fit on half the CSS grid, validate on the other half.

#### 2.1.2 Evertsson cone-crusher model (Chalmers)

**Core idea (FACT[U]; C. M. Evertsson, *Cone Crusher Performance*, PhD thesis, Chalmers 2000, ISBN 91-7197-856-9; Chalmers record https://research.chalmers.se/publication/759).** The chamber is a sequence of compression zones set by mantle/concave geometry, eccentric speed and stroke. Material falls between nips according to the kinematics of the head. Each crushing event has a **selection function** (probability a particle breaks when the bed is compressed) and a **breakage function** (fragment distribution). Both come from laboratory compression tests on the rock. Breakage is single-particle or inter-particle depending on where the choke level sits. The three main drivers of size reduction are breakage mode, the number of crushing zones and the compression ratio (FACT[U]). In Evertsson & Bearman (1997, *Minerals Eng.* 10:199–214) the selection function is a second-order polynomial in stroke/bed-height, with values 0.05 < S < 0.4 for the chamber analysed (FACT[U]).

**Accuracy and extensions.** Later DEM work (Quist & Evertsson 2016, Svedala H6000) reports "relatively good correspondence" with experiments (FACT[U]). Particle-shape prediction (Bengtsson, Chalmers) links flakiness to compression ratio and inter-particle breakage (FACT[U]).

**Gym recommendation.** Too slow and data-hungry for inner loops. **ADVANCED reference** only, used offline to build or validate the baseline emulator tables (DESIGN).

#### 2.1.3 Jaw, gyratory, HSI and VSI

- **Jaw and gyratory (compression):** Whiten form with K1 ≈ f(CSS) and K2 ≈ f(OSS). Capacity is set by manufacturer tables. Reduction ratio 3–5 for a jaw and 6–8 for a primary gyratory (FACT, Metso CSH5 §6). Metso's effects table: raising the jaw setting increases the product 80% point, curve steepness and capacity, and lowers power and crushing force. Raising speed lowers the 80% point (FACT, Metso CSH5 table "Effect on product/crusher").
- **HSI (impact):** reduction ratio 5–8. Suited to crushability >40% and abrasiveness <500 g/t (FACT, Metso CSH5). For soft rock (below Mohs 5), two HSI stages can reach about 1:100 because each can reduce about 1:10 (FACT, Metso CSH5). Product fineness rises with rotor tip speed (FACT[U]). BASELINE: breakage matrix indexed by tip speed instead of CSS.
- **VSI:** reduction ratio 1.5–2 rock-on-rock and 1.5–3 rock-on-anvil. Breakage is mainly by attrition, so the reduction ratio is very small but the shape is excellent. It is the shaping and manufactured-sand machine (FACT, Metso CSH5). BASELINE: a light breakage matrix plus a shape "reset" toward a cubical target; capacity is set by rotor power.

#### 2.1.4 CSS → gradation and particle shape

- **Gradation:** manufacturers publish product curves per crusher and CSS. Metso's qualitative effects for cones: a larger setting gives a smaller share of 0/4 mm, a higher 80% point, a steeper curve, more capacity, and less power and crushing force. A longer stroke increases capacity and power (FACT, Metso CSH5).
- **Shape:**
  - Best shape from compressive crushers comes at a reduction ratio of 1.5–2.5 (FACT, Metso CSH5 §6).
  - Choke feed (a full cavity) improves shape, lowers nominal kWh/t and lowers wear-part g/t compared with half-full feed (FACT, Metso CSH5 cavity-filling table).
  - Flakiness in the feed propagates to the product (FACT, Metso CSH5 effects table).
  - Shape depends on the stage of origin: in the granite example, estimated flakiness of the 4–16 mm fraction is 50% from feed and primary, 30–35% from the secondary cone, and 14–20% from the tertiary. Blending them gives 29.3% vs 14.0% for the two flowsheets (FACT).
  - Shape-standard equivalence: EN 933-3 flakiness index 10% ≈ BS 812 12% (FACT, Metso CSH5). ASTM D4791 (flat and elongated) is the U.S. analogue (FACT[U]).
- **DESIGN:** each stream carries a *flaky-mass* scalar per size class, mixed by mass. Each crusher has a "flakiness emission" function of reduction ratio and choke state. Product specs test the stream value against limits.

#### 2.1.5 Comminution energy

- **Bond (FACT, Metso CSH5 §13):** E = 10·Wi·(1/√P80 − 1/√F80), with E in kWh/st, Wi in kWh/st, and P80/F80 in µm. Metso's test database gives Wi mean 12.8, sd 5.6, n = 1,432. The histogram axis says kWh/t while the text says kWh/st, so treat the unit as ±10% (OPEN).
- **Derived check.** With F80 = 400 mm and P80 = 16 mm (Metso's three-stage example), Wi = 12.8 gives E ≈ 10 × 12.8 × (1/126.5 − 1/632.5) ≈ **0.81 kWh/st**. Metso's five-case medium-hard flowsheet gives total crusher power of 279–389 kW at 363,200–468,800 t/yr over 1,600 h, which is **1.23–1.33 kWh/t** of crusher draw (inputs FACT; ratio derived). The gap (about 1.5×) is the no-load and mechanical-inefficiency overhead.
- **DESIGN:** power = P_noload + k·Bond-energy·TPH. Calibrate k per crusher type.

### 2.2 Screening models

**Capacity model — VSMA/Karra family as printed in Metso CSH5 (FACT).**

> Area [m²] = Qu·S / Qspec, where Qu is the undersize in the feed [t/h] and S is a safety factor of 1–1.4.
> Qspec = A·B·C·D·E·F·G·H·I·J·K·L, where:
> - A: basic capacity [t/h/m²] for the separation (chart)
> - B: oversize factor
> - C: half-size factor
> - D: deck position — 1 / 0.9 / 0.8 / 0.7 for decks 1–4
> - E: wet screening — 1.4 (1–6 mm) … 1.0 (>75 mm)
> - F: material density — 0.5 / 1 / 2 at 1.35 / 2.7 / 5.4 t/m³
> - G: open area / 50%
> - H: opening shape — round 0.9, square 1, rectangular 1.05
> - I: particle shape — rounded 1.2, cubical 1, flaky 0.9
> - J: efficiency — 70% → 1.4, 75% → 1.25, 80% → 1.1, 85% → 1.05, 90% → 1.0, 92% → 0.98, 94% → 0.95, 96% → 0.9
> - K: screen type — 0.9–1.4
> - L: moisture — ≤3% → 1.0, 3–5% → 0.85, 6–8% → 0.7.

Karra (1979, *E/MJ*, Rexnord) reversed the VSMA sizing method into an *efficiency-predicting* method (FACT[U]).

**Probability and partition models (FACT[U]).**
- Gaudin's single-trial passage probability for square apertures: p = ((a − d)/(a + w))², where a is the aperture, d the particle size and w the wire diameter. After n trials passage is 1 − (1 − p)ⁿ.
- Ferrara and Subasinghe give kinetic (rate) models.
- The Whiten partition curve, used for screens and classifiers: E_oa(x) = (e^(αx/d50) − 1)/(e^(αx/d50) + e^α − 2), with a bypass term for the undersize misplaced to oversize.

**Moisture and blinding.** Metso's L factor (above) is the operational baseline (FACT). One 2024 SME/IMPC paper states that for *fine dry* separations "even 0.5% moisture" can degrade performance (FACT[U], search snippet). Cones also stop accepting feed above 3% moisture (FACT, Metso CSH5). Blinding mechanisms are bridging and sticking of near-size and clayey particles (FACT[U], patent literature). The gym needs a moisture state per stockpile and stream, driven by weather and washing.

**Deck loading.** Efficiency falls as bed depth rises (FACT[U]). DESIGN: efficiency = J⁻¹ evaluated at the actual load ratio Qu/(Area·Qspec), clipped so that over-loaded decks shift d50 upward and raise misplaced fines in the oversize.

**Gym recommendation.**
- **BASELINE:** a partition curve with d50 ≈ aperture × g(load ratio, moisture, shape) and sharpness α per media type. Efficiency and load come from the Metso factor product, which is computed once per configuration.
- **ADVANCED:** DEM screen models or Subasinghe kinetic models for calibration.
- **HYPOTHESIS:** at load ratios ≤1.2, the factor model predicts measured undersize recovery within ±3 points. Test: compare against belt-scale and sieve audits from a shadowed plant.

### 2.3 Washing, classification, dewatering and fines handling

- **Sand screws / fine-material washers (physics FACT; vendor capacity tables OPEN).** The overflow cut is set by the upward water velocity v_up = Q_water/A_pool against the settling velocity. In the Stokes regime v_s = g·(ρs − ρw)·d²/(18·μ). Particles with v_s < v_up report to overflow. The cut is therefore d_c ≈ √(18·μ·v_up/(g·Δρ)), and pool area and water rate are the controls. BASELINE: a Whiten partition curve with d50 = d_c and a bypass equal to the water split.
- **Hydrocyclones — Plitt (1976) empirical model (FACT[U]; CIM Bull. 69(776); equations from standard reproductions).**
  - Corrected cut: d50c [µm] = 50.5·Dc^0.46·Di^0.6·Do^1.21·exp(0.063·φ) / (Du^0.71·h^0.38·Q^0.45·(ρs − 1)^0.5), with dimensions in cm, Q in L/min, φ the feed volume % solids and ρs in g/cm³.
  - Sharpness: m = 1.94·exp(−1.58·Rv)·(Dc²·h/Q)^0.15, with Rv the volumetric split to underflow (FACT[U], SysCAD reproduction).
  - Pressure-drop and flow-split are power-law equations of the same family (FACT[U]). Nageswararao's model is the main alternative in simulators (FACT[U]).
  - Accuracy: both models need site calibration factors (FACT[U]).
  - Gym use: ADVANCED for manufactured-sand plants. BASELINE is a partition curve with d50 linked linearly to the feed % solids.
- **Attrition scrubbers:** the key variables are energy input (kWh/t), retention time and % solids (FACT[U]). Typical values are OPEN. BASELINE: reduce the clay-coating attribute by an exponential in specific energy.
- **Dewatering screens:** the product moisture of washed sand is the variable that matters downstream (stockpile drain-down, payload, and a concrete producer's water correction). Typical values are OPEN. DESIGN: model it as a moisture state that decays with stockpile drain time, using a first-order time constant per material.
- **Thickeners (FACT[U]; Kynch 1952 solids-flux theory):** total flux G(C) = C·v_s(C) + C·Q_u/A. The minimum flux sets the unit area. Flocculant dose and underflow density are the controls.
- **Filter and belt presses:** cake moisture and throughput are vendor-specific (OPEN). These decide whether fines become a sellable or landfill-able cake or need ponds. Ponds cost land and permits.
- **Fines volume (FACT[U]):** FHWA estimates at least 159 Mt (175 Mst) of quarry by-products a year in the U.S., mostly from crushed-stone operations (FHWA *User Guidelines for Waste and Byproduct Materials*, quarry by-products chapter, https://www.fhwa.dot.gov/publications/research/infrastructure/structures/97148/qbp121.cfm; seen via search snippet only).
- **Gym recommendation.** BASELINE: a wash circuit as one partition stage for −75 µm plus a water balance (m³/t make-up, recycled fraction, pond or press capacity as a hard constraint). ADVANCED: a Plitt cyclone, screw settling and Kynch thickener for wet-plant designs and water-limited scenarios.

### 2.4 Flowsheet simulation and population balance; software landscape

**Steady-state PBM solution (FACT[U], standard practice).** Each unit is a linear or piecewise-linear operator on size × attribute vectors. For a recycle loop with closed-circuit gain R, the circulating stream solves x = f + R·x, so x = (I − R)⁻¹·f. When units are nonlinear (load-dependent screens), the loop is solved by successive substitution or Wegstein acceleration. The circulating load is CL = recycle mass / new-feed mass.

**Dynamic simulation (FACT[U], Chalmers records).** Asbjörnsson's licentiate (2013, "Modelling and Simulation of Dynamic Behaviour in Crushing Plants") and PhD (2015, "Crushing Plant Dynamics") use continuous ODE models in MATLAB/Simulink. They cover crusher wear, mechanistic crusher and screen models, segmented conveyors with variable-speed drives, and bins with misaligned feeding and segregation. They ran in real time with an HMI/PLC for control tuning and operator training (https://research.chalmers.se/publication/224408).

**Software (owner and status as verified):**

| Tool | Owner / status | What it models | Evidence |
|---|---|---|---|
| JKSimMet | JKTech (University of Queensland) | Steady-state PBM; Whiten/Andersen crusher, screen and cyclone models; used for granite aggregate circuits (Juru studies) | FACT[U] |
| Bruno | Metso | Crushing and screening steady-state simulator. Metso cites about 3,000 licensed users in one source and a "7,000th user" in a 2020-era blog, so counts are inconsistent. **My Plant Planner** (2020) is a free online 3D configurator "based on proprietary Metso Outotec VPS and Bruno" | FACT[U] (Metso blog and press via search) |
| PlantDesigner | Sandvik | Crushing and screening plant simulation | OPEN — current status not verified this pass |
| AggFlow / AggFlowDM | BedRock Software (since 1993; founder Bryan Lewis) | Aggregate and water mass balance; stationary and mobile equipment; >2,500 equipment models; power, cost and emissions reporting; free education version | FACT[U] (aggflow.com and trade press via search) |
| Limn | Excel add-in (Leroux & Hardie, CIM papers) | Steady-state flowsheet mass balance including closed circuits; "not a dynamic simulator" | FACT[U] |
| NIAflow | Haver & Boecker | Screening and processing flowsheet simulation (manual online) | FACT[U] |
| HSC Sim, USIM PAC, METSIM, MODSIM, Plantsmith | Various (Metso, Caspeo, others) | General mineral-processing flowsheets | FACT[U] |

**Gym recommendation.**
- **BASELINE (DESIGN):** FA-native Rust PBM over a fixed sieve series of 20–30 classes plus attribute channels (flaky mass, −75 µm clay or plastic fines, moisture, lithology tags). Units are precompiled linear operators. Loops are solved by a direct (I − R)⁻¹ solve where linear, otherwise by Wegstein. All of this is wrapped in a **discrete-time** plant (1–15 min ticks) with surge bins, stockpiles, breakdowns and wear.
- **ADVANCED:** export the flowsheet to, or validate it against, a commercial simulator or a published dynamic model. Commercial tools are closed, so the validation interface is PSD and tph tables, not code.
- **TARGET:** a ten-unit flowsheet step costs ≤50 µs on one core (HYPOTHESIS; test with a Criterion-style microbenchmark in the FA repo once code exists, which is outside R7's remit).

### 2.5 Recirculating loads, saleable yield, fines

- **Tertiary circuits** run at reduction ratios below 2:1, so "circulating loads are generally high" (FACT[U], handbook text reproduced by 911Metallurgist via search). One vendor case study says about 80% of crushed material goes straight to saleable product, with "very little recirculating load" (FACT[U], Superior Industries / Pit & Quarry; vendor-connected).
- **Saleable-yield bridge:** DR1:109–118 gives an *illustrative* split of 33% premium coarse, 22% intermediate, 21% manufactured sand, 19% base/screenings and 5% loss; it is not measured. DR1:120 makes the co-product point: the plant "co-produces a slate".
- **OPEN:** there is no verified public distribution of U.S. circulating loads or minus-#4 / minus-#200 generation rates by rock type.
- **HYPOTHESIS:** with Whiten-emulated tertiary cones at reduction ratio 2–3.5, the gym's circulating load lands at 100–250% of new feed. Test: compare against JKSimMet or Bruno outputs for the same flowsheet and against any shadowed plant's belt-scale data.
- **DESIGN:** the gym must expose yield **by product**, not one "saleable %". Scoring must penalize producing unwanted co-products (screenings or fines) that pile up in inventory (DR1:120; DR2:188).

### 2.6 Drill and blast

#### 2.6.1 Fragmentation models

**Kuz-Ram (Kuznetsov 1973 + Cunningham 1983/1987). Equations FACT as reproduced in Tosun et al. 2014, DOI 10.2478/amsc-2014-0034.**

- X50 [cm] = A·(V0/Qe)^0.8·Qe^(1/6)·(S_ANFO/115)^(−19/30), where:
  - V0 = rock volume per hole [m³] (burden × spacing × bench height)
  - Qe = explosive mass per hole [kg]
  - S_ANFO = relative weight strength (ANFO = 100).
- Equivalently, the specific charge for a target X50 is q = [A·Qe^(1/6)·(115/S_ANFO)^(19/30) / X50]^1.25 [kg/m³].
- Rock factor (Lilly 1986 as adopted by Cunningham 1987): **A = 0.06·(RMD + JF + RDI + HF)**, where:
  - RMD = 10 for powdery/friable rock, JF for vertically jointed rock, 50 for massive rock
  - JF = JPS + JPA
  - RDI = 25·ρ[t/m³] − 50
  - HF depends on Young's modulus or UCS.
  - In practice A is about 7 for medium-hard rock, 10 for heavily fissured hard rock and 13 for low-fissure hard rock.
- Rosin–Rammler: R(x) = 1 − exp(−(x/xc)ⁿ), with xc = X50/(ln 2)^(1/n).
- Uniformity index (Cunningham 1987; FACT[U]): n = (2.2 − 14·B/d)·√((1 + S/B)/2)·(1 − W/B)·(|BCL − CCL|/L + 0.1)^0.1·(L/H), where:
  - B = burden, S = spacing, d = hole diameter, W = drilling deviation
  - BCL / CCL = bottom and column charge lengths, L = charge length, H = bench height.
  - n is usually 0.7–2 (FACT[U], Cunningham 2005 "20 years on" via search).
- Known issues (FACT[U]):
  - "Mean" in the 1987 paper is in fact the median.
  - The model under-predicts fines.

**KCO / Swebrec (Ouchterlony 2005, *Mining Technology* 114(1):29–44; FACT[U]).**
- P(x) = 1/{1 + [ln(x_max/x)/ln(x_max/x50)]^b} for x ≤ x_max. The parameter b controls curve undulation.
- KCO keeps the Kuznetsov X50 and links b to the Kuz-Ram n through b ≈ 2·ln2·ln(x_max/x50)·n.
- One basalt sieving case fitted b = 1.83 (FACT[U], arXiv 2103.09761 via search).

**JKMRC models (FACT[U]).** The crush-zone model (Kanchibotla et al. 1999) and the two-component model (Djordjevic 1999) add a fines-generating crushed annulus around each hole on top of the coarse Rosin–Rammler. They address Kuz-Ram's fines bias.

**Published accuracy (FACT).** In Tosun et al. (2014), 12 production blasts at a Turkish limestone quarry were compared with WipFrag image analysis of the muckpile. Uncalibrated Kuz-Ram gave X50 of 23.8–30.4 cm against measured 14.5–18.8 cm, an over-prediction of **32.6–39.9%**. A recalibrated coefficient of 0.0383 (instead of 0.06), fitted on 8 blasts, gave close agreement on the other 4 blasts at a second region. Image-analysis truth is itself biased against fines (FACT[U]).

**Cost coupling (FACT, Metso CSH5 Table 1, qualitative).** A larger drill pattern cuts drilling and blasting cost. It raises hammering (secondary breaking), loading and crushing cost, adds boulders and reduces fines and micro-cracking. A higher blastability index cuts excavation cost. "TOTAL COSTS" therefore has an interior optimum, and **mine-to-mill coupling is the decision variable**.

**Powder factors in U.S. aggregates quarries: OPEN.** No verified source was obtained this pass. DESIGN: treat powder factor (kg/m³ or lb/yd³) as a per-bench decision variable with a site-calibrated A. Do *not* hard-code an industry constant.

**Gym recommendation.**
- **BASELINE:** Kuz-Ram X50 plus Swebrec (KCO) curve, with A learned per bench from observed crusher-feed PSD and secondary-breaking hours. The hidden true A differs from the a-priori Lilly estimate by a site factor drawn from a prior centred near the Tosun ratio (0.64) with wide variance (DESIGN). Fragmentation drives primary-crusher throughput, oversize and hammer hours.
- **ADVANCED:** a two-component or crush-zone fines model, plus a muckpile image-analysis *observation* model with its own fines bias, so agents face a realistic measurement problem.
- **HYPOTHESIS:** agents that learn A from crusher-feed data beat fixed-A agents on cost per saleable ton by a measurable margin. Test: an A/B in sealed worlds where hidden A varies by bench.

#### 2.6.2 Ground vibration, airblast, flyrock

**Scaled-distance attenuation (FACT[U], USBM RI 8507 / ISEE practice).**
- Square-root scaling for ground vibration: PPV = K·(D/√W)^(−β), where D is the distance to the structure, W the maximum charge per delay and K, β site constants fitted by regression of monitored blasts.
- Cube-root scaling D/W^(1/3) for airblast.
- Site constants vary widely, so they are calibration parameters, not constants.

**Federal coal rule used as a template: 30 CFR 816.67 (FACT, https://www.law.cornell.edu/cfr/text/30/816.67).**

| Distance from blast (ft) | Max PPV (in/s) | Scaled-distance factor Ds (no seismograph) |
|---|---|---|
| 0–300 | 1.25 | 50 |
| 301–5,000 | 1.00 | 55 |
| ≥5,001 | 0.75 | 65 |

- Charge weight without monitoring: **W = (D/Ds)²** per 8-ms period.
- Alternative: the frequency-based "Figure 1" blasting-level chart, which requires a seismogram with both PPV and frequency.
- Airblast limits (lower frequency limit of the measuring system → max level): 0.1 Hz flat → 134 dB peak; 2 Hz → 133; 6 Hz → 129; C-weighted slow → 105 dBC.
- Flyrock may not travel "more than one-half the distance to the nearest dwelling or other occupied structure", beyond the area of control, or beyond the permit boundary.

**USBM RI 8507 (Siskind et al. 1980; FACT[U] via secondary sources).**
- Threshold cosmetic damage was typically about 2–3 in/s and was never observed below 0.5 in/s.
- The frequency-dependent safe-level curve sits at 0.75 in/s for drywall and 0.50 in/s for plaster at low frequencies, rising to 2.0 in/s at high frequencies.
- The study had no direct measurements below 5 Hz.

**Jurisdiction.** 816.67 is SMCRA coal law. Non-coal quarries are governed by state mining, explosives and local ordinances, which often borrow the RI 8507 / OSM curve. State-level quarry limits (for example Pennsylvania 25 Pa. Code ch. 211, Virginia, Georgia, North Carolina) were **not verified this pass (OPEN)**.

**MSHA blasting.** MSHA's metal/nonmetal explosives standards (30 CFR 56.6000-series) govern blast-area security, warnings and misfires (FACT[U]). Flyrock incidents are a recurring MSHA fatality class (FACT[U]).

**Flyrock prediction (FACT[U]).** Lundborg's empirical maximum throw, L_max ≈ 260·d^(2/3) (L in m, d = hole diameter in inches), is an upper-bound envelope. Richards & Moore (2004) relate throw to burden or stemming per unit charge mass (face burst, cratering, rifling modes).

**Gym recommendation.**
- **BASELINE:** each blast draws PPV and airblast at each receptor from the site-calibrated attenuation law with lognormal residuals. Compliance is checked against a jurisdiction limit table. Complaints are a Poisson process whose rate rises with PPV and airblast and with the hour of day. Exceedances trigger regulator events.
- **ADVANCED:** frequency-domain checks against the RI 8507 curve and a structure-response model.
- **DESIGN:** charge per delay (W) is an agent decision bounded by W = (D/Ds)² when the site is unmonitored. That ties *neighbour encroachment* (smaller D) to *fragmentation* (smaller W per delay, so more delays or smaller holes, so cost) — the urban-fringe squeeze DR1:111 describes.

### 2.7 Quarry extraction planning and reserves

#### 2.7.1 Bench design, sequencing, overburden, groundwater, deepening, haul roads

- **Ground control and berms.** MSHA 30 CFR 56.3130 requires mining methods that maintain wall, bank and slope stability (FACT[U]). 30 CFR 56.9300 requires berms or guardrails "at least mid-axle height of the largest self-propelled mobile equipment which usually travels the roadway" wherever a drop-off exists (FACT, LII), with a narrow exception for rarely used elevated roads. Bench heights and widths are site- and permit-specific (OPEN as industry ranges). DESIGN: bench geometry is a site parameter bounded by equipment reach and a stability rule.
- **Sequencing (DESIGN).** Represent the deposit as a block model of benches × panels. Each block carries tonnage, lithology, quality vector, stripping requirement and drill/blast parameters (A). Precedence constraints: no block below until the block above is mined, plus ramp access. BASELINE scheduler: a greedy or rolling-horizon heuristic. ADVANCED: an MIP with product-balance and quality-blending constraints. Agents choose the panel sequence. Mining the easiest, best benches first is a known incentive trap (DR1:220).
- **Overburden and interburden.** The stripping ratio is a per-panel attribute. Stripping is a sustaining capital and opex flow that EBITDA hides (DR1:188).
- **Groundwater and dewatering (physics FACT).** Pump power P = ρ·g·Q·H/η. Head H grows with depth, and inflow Q depends on aquifer properties and pit area (OPEN, site-specific). Discharge permits cap Q or set water-quality limits (FACT[U]; EPA Sector J stormwater and mineral-mining effluent guidelines, DR2:206).
- **Deepening economics.** DR1:338 has an illustrative case: $9 → $11.50/t extraction cost plus $25M development over 20 Mt gives a $3.75/t burden before discounting. DESIGN: haul cycle time, pump head and ramp congestion are endogenous functions of depth in the gym, so the burden emerges from the model rather than being entered as a number.
- **Haul-road design and rolling resistance (FACT[U]; Caterpillar Performance Handbook; USBM IC 8758, Kaufman & Ault 1977; Thompson's haul-road papers).**
  - Total resistance [%] = rolling resistance + grade.
  - Rolling resistance runs from about 2% (hard, stabilised, well-maintained) to about 10% or more (loose or rutted, soft).
  - Rule of thumb: 1% rolling resistance ≈ 10 kg per tonne of gross vehicle weight.
  - Truck speed on each segment comes from rimpull/retarder curves against total resistance. Cycle time is the sum of load, haul, dump, return, spot and queue.
  - BASELINE: piecewise-constant segment speeds from a (grade + RR) lookup per truck class, with road maintenance changing RR. ADVANCED: rimpull-curve integration per segment, plus a payload-dependent fuel model.

#### 2.7.2 Reserve estimation practice and S-K 1300

- **The rule (FACT, LII).**
  - 17 CFR 229.1302: a dated, signed Technical Report Summary (TRS) by a qualified person (QP) is required for each *material* property when reserves or resources are first disclosed or change materially. The commodity price must provide "a reasonable basis" for economic viability, must be disclosed with reasons, and must be current as of fiscal year-end.
  - 229.1303: registrants with two or more properties give summary disclosure. That covers maps, an overview including aggregate annual production for three years, and summary resource and reserve tables "by commodity and geographic area" ("country, regions of a country, state, groups of states, mining district"). A property goes in the tables if it holds ≥10% of combined measured-and-indicated resources or of reserves. Resources are reported exclusive of reserves, on an attributable basis.
- **Vulcan practice (FACT, VMC-10K-2025).**
  - "No individual mining property is individually material."
  - Reserves are estimated by internal experts, with QP review.
  - Supporting data include aerial photography, topography, geologic maps, core drilling, hand samples, bulk testing, geophysics, hydrology, archaeology, biology, boundaries, zoning and permitting.
  - Economic viability uses average prices of about **$14.30–$28.10/t** by market, for both reserves and resources.
  - Reserves include only owned or leased quantities with zoning and permits.
  - 16.6 Bt proven and probable: 13.8 Bt (83%) on production-stage and 2.8 Bt (17%) on development-stage properties; no exploration-stage reserves; 10.5 Bt (63%) owned and 6.1 Bt (37%) leased.
  - Proven / probable are defined by drill spacing and the "so closely spaced" geologic character.
- **Martin Marietta practice (FACT, MLM-10K-2025).**
  - 400 quarries, mines and yards in 28 states, Canada and The Bahamas. "No individual quarry or mine is material."
  - Reserves average about 85 years at 2025 production.
  - Drilling intensity varies, with more for greensites and acquisitions; third-party drilling data are sometimes used.
  - Drill samples are tested by an accredited laboratory "for soundness, abrasion resistance and other physical properties".
  - Reserve tons are **net of mining and plant-processing losses**, and exclude setbacks, boundaries and plant-configuration sterilisation.
- **Others (DR anchors).** Knife River reports 1.3 Bt of reserves (DR1:33). CRH Americas reports about 88 years to depletion (DR2:78). DR1:85 lays out the seven-layer reserve-to-market bridge.
- **Gym recommendation (DESIGN).**
  - BASELINE: each sim site has a hidden "true" block model and an *estimated* model whose error variance shrinks with drill spacing and sampling spend. Disclosure follows the S-K 1300 summary grammar: by division or state, proven/probable, owned/leased, production/development stage, with a price assumption.
  - ADVANCED: geostatistical (kriging or conditional simulation) quality fields per bench.
  - Scoring audits agent reserve statements against truth, testing both the number and whether the price assumption is "reasonable".

### 2.8 Quality control and specifications

#### 2.8.1 Specification families and thresholds

| Spec / test | What it governs | Representative limit (edition noted) | Label |
|---|---|---|---|
| ASTM C33/C33M (current edition C33/C33M-23) | Concrete aggregates: fine grading, deleterious, coarse class designations by weathering severity | Coarse class 4S (pavements, decks, curbs): LA abrasion ≤50%, MgSO₄ soundness (5 cycles) ≤18% (C33-01). Fine aggregate −75 µm ≤3.0% for concrete subject to abrasion, ≤5.0% otherwise | FACT[U] (old-edition text via search) |
| ASTM D448 / AASHTO M43 | Standard size numbers (#57, #67, #8 …) | #57: 100% passing 37.5 mm, 95–100% 25 mm, 25–60% 12.5 mm, 0–10% 4.75 mm, 0–5% 2.36 mm | FACT[U] (recalled standard band) |
| ASTM D692 / D1073 | Coarse / fine aggregate for bituminous paving | Gradation plus soundness and abrasion limits per specifier | FACT[U] (scope only) |
| AASHTO M80 / M6 / M283 | Coarse PCC / fine PCC / coarse for highway and airport | Class-based abrasion, soundness and deleterious limits | FACT[U] (scope only) |
| LA abrasion — ASTM C131 (small), C535 (large); AASHTO T96 | Impact and abrasion degradation | Max % loss (commonly 40–50) set by spec | FACT[U] |
| Sulfate soundness — ASTM C88 / AASHTO T104 | Freeze-thaw / weathering proxy | Na or Mg sulfate % loss after 5 cycles | FACT[U] |
| Micro-Deval — AASHTO T327 / ASTM D6928 (coarse), D7428 (fine); TxDOT Tex-461-A | Wet abrasion durability | Spec-specific max % loss | FACT[U] (TxDOT method number FACT[U] via search) |
| ASR — ASTM C1260 / AASHTO T303 (AMBT, 14 d), ASTM C1293 (CPT, 1 yr), AASHTO T380 (MCPT, 56 d), classification per ASTM C1778 / AASHTO R80 | Alkali-silica reactivity class R0–R3 | CPT ≤0.04% at 1 yr = non-reactive (2 yr for preventive measures); MCPT ≤0.030% at 56 d; AMBT 0.10% at 14 d widely used. R80 class bands R1 0.04–0.12, R2 0.12–0.24, R3 >0.24 (CPT %) | CPT/MCPT FACT[U] (FHWA/NCHRP via search); AMBT and class bands FACT[U] (recalled). ASTM C1778-25 listed active, updated 2026-03-03 (FACT[U]) |
| Polish / skid — ASTM D3319 (accelerated polish), British pendulum, AIMS texture; acid-insoluble residue ASTM D3042 (TxDOT RSAI) | Surface-course friction | Spec-specific | FACT[U] |
| Deleterious — C142 (clay lumps, friable), C123 (lightweight / chert), D2419 (sand equivalent), D4791 (flat and elongated), D5821 (fractured faces), C1252 (fine-aggregate angularity) | Cleanliness, shape, angularity | Spec-specific | FACT[U] |

#### 2.8.2 State DOT source approval and monitoring

- **TxDOT Aggregate Quality Monitoring Program (AQMP), Tex-499-A.**
  - Concrete and bituminous *Rated Source Quality Catalogs* (crsqc.pdf, brsqc.pdf).
  - Sources "are subject to sampling and testing at least twice a year".
  - Catalogs list rated source values: RSLA (LA abrasion), RSSM (MgSO₄ soundness, Tex-411-A), RSMD (Micro-Deval), RSAI (acid insoluble).
  - Sources are added based on their testing history of material supplied to TxDOT projects.
  - **The AQMP does not exempt sources from project-level QA testing.**
  - All of the above is FACT[U]: catalog and procedure text seen via search; the TxDOT PDF fetch failed TLS verification. DR1:49 also notes that a June 2026 bituminous catalog exists.
- **Other programs (FACT[U], existence only):** PennDOT Bulletin 14 (approved aggregate sources), INDOT Certified Aggregate Producer Program (ITM 211), GDOT Qualified Products List, FDOT mine/source certification, NCDOT approved sources. Each requires a producer QC plan, sampling frequency, independent assurance and decertification rules. The details are OPEN.
- **Economic meaning.** DOJ complaints identify DOT-qualified supply as the relevant market (DR1:17, DR1:115). Qualification is product- and source-specific and does not carry over automatically on acquisition (DR1:49).

#### 2.8.3 Sampling, control charts, acceptance

- **Sampling (FACT[U]):** ASTM D75 / AASHTO T2 (field sampling — stopped-belt or full-stream cut preferred; stockpile sampling with segregation precautions). ASTM C702 / AASHTO T248 (splitter or quartering reduction to test size). ASTM D3665 (random sampling locations and times).
- **Producer QC charts (FACT[U], common DOT practice):** Shewhart charts on individual sieve results and on moving averages of n = 3–5 tests, with action limits set at spec limits or 3σ.
- **Lot acceptance (FACT[U]; AASHTO R9 and FHWA QA guidance):** percent-within-limits (PWL). Quality index Q_U = (USL − x̄)/s and Q_L = (x̄ − LSL)/s. PWL comes from the beta-distribution table for the sample size n. Pay factor = f(PWL). This is the bridge from *process variability* to *money*.
- **Gym recommendation (DESIGN).**
  - Every stockpile and stream carries a **true quality vector**: PSD, −75 µm %, flaky %, LA, soundness, Micro-Deval, absorption, ASR class, acid-insoluble, moisture.
  - Tests are noisy observations with test-specific repeatability σ_r and reproducibility σ_R. Their numeric values come from the ASTM precision statements and are OPEN until purchased or verified.
  - DOT approval is a state machine (unrated → rated → suspended → decertified), driven by the sampling cadence (≥2 per year in the TxDOT analogue) and test outcomes.
  - Project acceptance uses PWL with pay factors.
  - Agents choose sampling effort, so they face a real *value-of-information* trade-off.

#### 2.8.4 How plant settings and bench geology map to properties (DESIGN mapping, sources as noted)

| Lever / state | Properties affected | Basis |
|---|---|---|
| Crusher CSS, stage, choke state | Gradation, flakiness, fines generation | FACT, Metso CSH5 effects and flakiness tables |
| VSI use | Cubicity (better), fines (more), manufactured-sand grading | FACT, Metso CSH5 |
| Washing (screws, scrubbers) | −75 µm, clay lumps, sand equivalent | Physics FACT; parameters OPEN |
| Bench lithology (shale seams, weathered zones, chert) | LA abrasion, soundness, absorption, ASR, deleterious | FACT (MLM tests drill samples for soundness and abrasion); DR1:45 |
| Blasting (powder factor, pattern) | Micro-cracking → LA and Micro-Deval; fines | FACT, Metso CSH5 Table 1 (micro-cracks rise with a tighter pattern) |
| Stockpile handling | Segregation (gradation drift), contamination, moisture | FACT[U], D75 cautions |

### 2.9 Stockpile measurement and inventory reconciliation

- **Survey accuracy.**
  - UAV photogrammetry vs terrestrial laser scanning on stockpiles: an Indonesian coal stockpile study found −0.87% to −1.50% deviation with 6 GCPs and up to 1.94% with 3 GCPs, with 60 m flight height most consistent. RMSE did not always track volume accuracy (FACT[U], UGM 2025 via search).
  - An Estonian gravel/peat study (Kokamägi, Türk, Liba) found UAV volumes within about 4% of TLS models, accurate enough even without GCPs, with GCPs improving accuracy (FACT[U]).
  - An ISPRS 2016 open-pit quarry case compared GPS and UAV stockpile volumes (FACT[U]; https://isprs-archives.copernicus.org/articles/XLI-B1/999/2016/isprs-archives-XLI-B1-999-2016.pdf).
  - Vendor claim: Propeller advertises 1–3 cm vertical accuracy with AeroPoints GCPs and "97–99% volumetric accuracy" against manual methods with "10–15% variance" (FACT that it is claimed: https://www.propelleraero.com/workflows/inventory-volume-measurements-workflow/).
- **Volume → tons (physics FACT; DESIGN parameters).** Dry tons = V·ρ_bulk,dry. Wet tons = dry·(1 + w), where w is the dry-basis moisture content. Bulk (loose) density depends on gradation, shape, compaction and segregation and is far below particle density. Swell from bank to loose is material-specific (OPEN as defaults). To first order, σ_tons/tons ≈ √((σ_V/V)² + (σ_ρ/ρ)² + (σ_w/(1 + w))²). With a 1.5% volume error and a 5% density uncertainty, density dominates (derived).
- **Base bleed and pile toes.** Base-surface definition (the "toe" and the pad under the pile) is a systematic bias source (FACT[U], vendor literature).
- **Reconciliation identity (DR1:124):** opening surveyed tons + production − scaled shipments − internal use − disposal = closing surveyed tons ± measured variance. Shrinkage must not become a permanent plug.
- **10-K practice.** Neither VMC-10K-2025 nor MLM-10K-2025 text searches located a description of survey-based stockpile quantity methods. A keyword search of the converted text found no "aerial survey" or "physical inventory" passage (FACT: absence in keyword search; OPEN whether the methods sit in notes or critical audit matters not matched by the keywords).
- **Gym recommendation.**
  - BASELINE: each stockpile holds true tons, a true PSD and quality, moisture and density. Surveys return V·(1 + ε_V), with density estimated from periodic tests.
  - Book inventory runs from belt scales (with drift and calibration error) and tickets (accurate).
  - Agents choose survey cadence and density testing. The scorer compares reported inventory, write-downs and adjustments with truth.
  - ADVANCED: a geometric pile model (cone or windrow with angle of repose), segregation by fall height, and a drainage-moisture model.

### 2.10 Load-out, scale house, dispatch and freight

#### 2.10.1 Queueing at loaders and scales

**Open-system models (FACT[U]; standard queueing theory, e.g. Gross & Harris, *Fundamentals of Queueing Theory*).**

- **M/M/c with Erlang C.** Utilisation ρ = λ/(c·μ). The probability that an arrival waits is
  P_W = [(cρ)^c / (c!·(1 − ρ))] / [Σ_{k=0}^{c−1} (cρ)^k/k! + (cρ)^c/(c!·(1 − ρ))].
  Mean wait W_q = P_W/(c·μ − λ), and time in system W = W_q + 1/μ.
- **G/G/c (Allen–Cunneen):** W_q ≈ W_q(M/M/c)·(c_a² + c_s²)/2, where c_a and c_s are the coefficients of variation of inter-arrival and service times. Kingman's G/G/1 form has the same structure.
- **Why it matters for quarries.** Truck arrivals peak in the early morning (paving and ready-mix start times) and are bursty, so c_a > 1. Service (loader bucket cycles × passes + scale + ticket) has c_s < 1. Waits blow up non-linearly as ρ → 1, so the *peak hour*, not the daily average, sets service quality. DR1:122 lists scales and trucks among summer bottlenecks.

**Closed / finite-source models (FACT[U]; truck–shovel queueing literature).** When trucks are a captive fleet cycling between loader and dump, the right model is a finite-source "machine-repairman" (M/M/1//N) or closed network. Loader utilisation and truck waiting are joint functions of N. This is the classic match-factor problem, MF = (N_trucks·t_load)/(N_loaders·t_cycle).

**Discrete-event simulation (ADVANCED).** Entities are trucks; resources are loaders, scales and ticket windows. Mixed product SKUs and stockpile positions add travel inside the yard. DES is needed for appointment-slot policy studies and yard layout.

**Appointment systems.** Container-terminal truck appointment systems are the best-studied analogue (FACT[U], general literature; no specific study re-verified this pass). Appointments flatten λ(t) but add no-show and early/late-arrival noise. DESIGN: appointment adherence is a stochastic parameter per hauler class.

**E-ticketing.** FHWA's Every Day Counts round 6 (EDC-6) promoted e-Ticketing for materials delivery (FACT[U]). HaulHub provides DOT e-Ticketing and digital daily work reports (FACT[U], CB Insights / Mergr profiles). TRUX and Tread provide hauler-side paperless tickets; Tread integrates with Command Alkon CONNEX (FACT[U], vendor pages via search).

**Gym recommendation.**
- **BASELINE:** a per-tick fluid / Erlang-C approximation for queue length and wait at each loader and scale group, using the time-varying λ(t) from the order book. It is fast and differentiable.
- **ADVANCED:** an embedded DES for scenario studies and for validating the baseline. **HYPOTHESIS:** Allen–Cunneen W_q is within ±20% of DES mean wait for ρ ≤ 0.85. Test: paired runs across ρ and c_a grids.
- Scoring (per DR1:144): saved minutes count only if they turn into paid-hour savings or extra cycles.

#### 2.10.2 Truck freight economics

- **ATRI national benchmark.**
  - 2025: **$2.336/mi** total marginal operating cost, +3.4% from $2.260. **$1.854/mi** excluding fuel, +4.2% from $1.779. Tolls +13.2%, repair and maintenance +8.6%, tires +6.4%. Truckload and refrigerated operating margins below 1%. Released 2026-07-15 (FACT, https://truckingresearch.org/2026/07/new-atri-report-details-accelerating-costs-and-low-profitability-despite-cuts/).
  - 2024: $2.260/mi, released 2025-07-01 (FACT).
  - Per hour 2024: **$90.89** with fuel and $71.57 without (FACT[U], CDLLife summary).
  - Implied average speed: $90.89 ÷ $2.260 ≈ 40.2 mph. Applying that to 2025 gives about **$93.9/h** with fuel. This is a DESIGN estimate, not an ATRI figure.
- **Vocational dump-truck economics: OPEN.** ATRI's sample is long-haul for-hire fleets. Aggregates haulers run short-haul, high-idle, high-tire-wear duty cycles with wait time at both ends. Candidate public sources were not verified this pass: state DOT equipment rental-rate schedules, prevailing-wage hauling rates, and state haul-rate tariffs.
- **Delivered-cost formula (DR1:72, DR2:140):** D_i = P_i + (C_truck·T_cycle,i + tolls + detention)/payload_i + terminal_i, with T_cycle = load + queue + loaded travel + unload/wait + empty return.
- **Gym recommendation (DESIGN).**
  - BASELINE: C_truck [$ per truck-hour] by class (tri-axle, quad, tractor-trailer) drawn from a regional prior centred on the ATRI-derived about $94/h, with vocational multipliers (OPEN to calibrate).
  - Payload from the legal-weight table.
  - Travel time from a road network with congestion profiles.
  - ADVANCED: an explicit cost build-up per truck (fuel model, driver wage, insurance, depreciation) and hauler-market clearing, where rates rise when local truck supply is short — a source of DR1's "carrier keeps the saving" trap.

#### 2.10.3 Legal weights

- **Federal (FACT, 23 U.S.C. 127, https://www.law.cornell.edu/uscode/text/23/127).**
  - 20,000 lb single axle; 34,000 lb tandem; **80,000 lb gross** on the Interstate, enforcement tolerances included.
  - **Bridge Formula W = 500·(LN/(N − 1) + 12N + 36)**, where W is the gross on any group of consecutive axles (nearest 500 lb), L the outer axle spacing in ft and N the number of axles.
  - Two tandems at 34,000 lb each if ≥36 ft apart (30 ft for certain tank, dump and container vehicles under pre-1989 rules).
- **Statutory state carve-outs in §127 (FACT):**
  - Michigan: laws in effect 1982-05-01 apply.
  - Maine and Vermont: state limits on Interstates.
  - Kentucky: designated segments up to 120,000 lb.
  - New Hampshire: truck-tractor + dump trailer with ≥6 axles up to 99,000 lb with ≥28 ft axle spread.
  - Wisconsin: logging up to 98,000 lb on a segment of I-39.
- **Off-Interstate state law:** many states have higher gross weights or special permits for aggregates, construction or "raw materials" (for example Michigan's multi-axle trains, commonly cited up to 164,000 lb; FACT[U]). Specific aggregate permits by state are **OPEN**.
- **DESIGN.** A legal-payload function L(state, road class, configuration, permit) → max net tons. Wet aggregate hits weight before volume (DR1:136), so moisture enters payload.

#### 2.10.4 Rail

- **Equivalences (FACT, VMC-10K-2025):** a railcar holds about 4–5 truckloads, i.e. about 80–125 t at 20–25 t per truck (derived). The 286,000-lb gross-rail-load standard for modern open-top hoppers and gondolas is FACT[U].
- **Unit trains:** aggregates unit-train practice (car counts, cycle times) was not verified this pass (OPEN). Martin Marietta flags rail risks — "track congestion, crew availability, railcar availability, locomotive availability" and minimum shipping volumes (FACT, MLM-10K-2025).
- **Costing (FACT, https://www.stb.gov/reports-data/uniform-rail-costing-system/).** URCS estimates unit costs and total variable costs for U.S. Class I railroads, with eastern and western regional costs. Phase III applies unit costs to individual shipments and is used to cost the Carload Waybill Sample. It is a downloadable Excel workbook covering 2006–2024. The page is dated 2026-03-20.
- **Waybill data (FACT, https://www.stb.gov/reports-data/waybill/).** The latest public-use sample is 2024. It is a stratified sample from carriers terminating ≥4,500 carloads a year, and the revenue field "may be masked". DR1:150 says the same.
- **Demurrage:** 49 CFR part 1333 governs demurrage liability, and STB adopted demurrage/accessorial billing requirements in 2024 (FACT[U]; verify the docket). Waterborne demurrage is a Martin Marietta risk factor (FACT).
- **Gym recommendation.**
  - BASELINE: rail cost = fixed per car-trip + c₁·car-miles + switching + demurrage(dwell − free time) + terminal handling, with a car-supply constraint and stochastic transit times.
  - ADVANCED: an URCS-Phase-III-equivalent cost model with eastern and western unit costs.

#### 2.10.5 Barge and ocean

- **Barge.** Vulcan says "a barge has a capacity of 65 truckloads", about 1,300–1,625 t (derived; FACT, VMC-10K-2025). That fits the commonly cited ~1,500 short-ton standard jumbo hopper barge, 195 × 35 ft (FACT[U]). Tow size is set by the waterway and locks, smaller on the upper Mississippi and Ohio and larger on the lower Mississippi (FACT[U]). Public barge-rate proxies such as the USDA AMS *Grain Transportation Report* "percent of tariff" series are FACT[U] and are a grain, not aggregates, proxy.
- **Ocean.**
  - Vulcan's ocean vessels carry about 2,500 truckloads, i.e. about 50,000–62,500 t (derived; FACT, VMC-10K-2025).
  - Martin Marietta ships from The Bahamas and Nova Scotia under **take-or-pay contracts of affreightment with minimum and maximum requirements**, expiring 2026 and 2027. Minimums were met in 2025 (FACT, MLM-10K-2025).
  - Vulcan's Calica (Quintana Roo) and Puerto Cortés operations are **halted**, with a NAFTA arbitration pending (FACT, VMC-10K-2025). This shows *sovereign / permit* risk on an import supply chain. U.S. crushed-stone import sources for 2021–24 were Canada 42%, Mexico 23%, The Bahamas 15%, Honduras 15% (FACT, USGS MCS 2026).
  - Great Lakes self-unloaders as an aggregates mode were not verified this pass (OPEN).
- **Gym recommendation (DESIGN).** Barge and ship legs are scheduled resources with capacity, cycle time and weather downtime. Contracts of affreightment carry min/max take-or-pay terms. Terminals are inventory nodes with land and dock constraints. The landed-cost stack follows DR1:154.

### 2.11 Spatial economics and market models

#### 2.11.1 Pricing regimes and canonical models

All FACT[U]: textbook forms with canonical citations, not re-read.

- **FOB (mill) pricing:** the buyer pays p_j + t·d_ij. The firm's price does not vary with location.
- **Uniform delivered pricing:** one delivered price within a zone, which means *freight absorption* on distant buyers.
- **Basing-point pricing:** delivered price = base mill price + freight from the basing point regardless of actual origin. This was condemned in *FTC v. Cement Institute*, 333 U.S. 683 (1948).
- **Spatial price discrimination:** the mill net (delivered price − freight) falls with distance when the firm absorbs freight to meet a rival's delivered cost. This is the norm when competitors bracket a customer.
- **Hotelling (1929, *Econ. J.* 39:41–57) and Salop (1979, *Bell J. Econ.* 10(1):141–156).** On a Salop circle with unit customer density and linear transport cost t, the symmetric equilibrium is p = c + t/n. Free entry gives n* = √(t/F), where F is the fixed cost. *Prediction:* higher t (freight) means fewer, more spaced-out firms with higher markups — the aggregates pattern.
- **Spatial discrete choice (logit):** buyer i chooses source j with probability s_ij = exp(δ_j − α·D_ij)/(1 + Σ_k exp(δ_k − α·D_ik)), where D_ij is the delivered cost (FOB + freight + expected queue cost) and δ_j captures quality, qualification and service. A nested logit groups by qualification.
- **Capacity-constrained competition:** Bertrand–Edgeworth and Kreps–Scheinkman results show that capacity limits soften price competition. In aggregates, peak-season capacity and stockpile cover make this the empirically relevant case (DR1:170, DR2:116).
- **Entry deterrence and preemption:** incumbents can deter entry by holding permitted reserves, buying terminals and buffer land, and by local permitting politics. MLM buys contiguous property as buffer or reserves (FACT, MLM-10K-2025). DR1:210 notes that entry first comes via recycling, distant supply and terminals.

#### 2.11.2 Empirical literature on transport-cost-limited markets

- **Syverson (2008), "Markets: Ready-Mixed Concrete", *JEP* 22(1):217–234 (FACT, abstract via AEA).** Ready-mix may face greater transport barriers than any manufacturing industry except manufactured ice. Its low value-to-weight ratio and short working life force local production, and foreign trade is essentially nil.
- **Syverson (2004), *JPE* 112(6):1181–1222 (FACT[U]).** Denser local demand → more substitutability → less productivity dispersion and higher average productivity among surviving plants.
- **Collard-Wexler (2013), *Econometrica* 81(3):1003–1037 (FACT[U]).** A dynamic entry/exit model of ready-mix shows that demand volatility in local markets reduces the number of plants.
- **Miller & Osborne (2014), *RAND J. Econ.* 45(2):221–247 (FACT[U]).** A structural model of the U.S. Southwest cement industry with spatial differentiation finds substantial spatial price discrimination: mill nets fall with distance through freight absorption. Transport costs are a large share of delivered price.
- **Ryan (2012), *Econometrica* 80(3):1019–1061 (FACT[U]).** Dynamic oligopoly in cement. The 1990 Clean Air Act Amendments raised sunk entry costs, and welfare losses came mainly through reduced entry and market power.
- **Fowlie, Reguant & Ryan (2016), *JPE* 124(1):249–302 (FACT[U]).** Market-based CO₂ regulation in cement with market power and leakage; output-based allocation interacts with concentration.
- **Aggregates-specific structural IO: OPEN.** None was located this pass. The cement and ready-mix literature are the nearest analogues. Aggregates differ in having far more sources (USGS: about 3,500 crushed-stone quarries and 6,500 sand-and-gravel pits, DR2:7) and stockpile-able inventory (DR2:186).

#### 2.11.3 Antitrust market definition in DOJ aggregates cases

- **Method (FACT[U]; 2010 and 2023 Merger Guidelines).** The hypothetical-monopolist / SSNIP test asks whether a hypothetical monopolist of a candidate product × area could profitably impose a small but significant non-transitory increase in price (customarily 5%).
- **Application in aggregates.** The geographic market is drawn around *customer locations* by delivered-cost alternatives, and the product market often narrows to **DOT-qualified** coarse aggregate. Remedies are divestitures of quarries *and rail yards* (Martin Marietta / TXI: an Oklahoma quarry plus Dallas and Frisco rail yards; DR1:115, DR2:192). Further examples:
  - Southern West Virginia CRH / Pounding Mill: "only three DOT-qualified sources", plus a vertical foreclosure theory (DR1:17, DR1:79).
  - Vulcan / Aggregates USA (2017): 17 facilities divested (DR2:90).
  - Vulcan / Florida Rock (2007); Martin Marietta / Bluegrass (2018) (DR1:224).
  - CRH / Arcosa (closed 2026-10-23): DOJ referred an NJ hot-mix-asphalt concern to the state (DR1:226).
  - These are summarised from DR files, which cite DOJ. They were not re-verified this pass because justice.gov case URLs returned 404 or were not found (FACT[U]).
- **DESIGN.** FA scenario validation should include a **SSNIP harness**: in a sealed world, raise a candidate set of sources' prices 5% and measure diversion, using the market model. A sealed world whose implied antitrust markets look nothing like DOJ's county- and qualification-level markets is mis-calibrated.

#### 2.11.4 Supply–demand studies and per-capita consumption

- **USGS (FACT, MCS 2026 crushed stone, https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf).**
  - 2025 crushed stone: 1.5 Gt, $27B, about 1,400 companies, 3,500 quarries, >180 yards. The top 10 states produce 56%.
  - Uses: 72% construction aggregate, 17% cement, 6% lime.
  - Unit value $18.50/t (2025e) vs $13.26 (2021). Recycled material 37 Mt. Imports 10 Mt. Net import reliance 1%.
  - USGS expects urban shortages to keep growing "owing to local zoning regulations and land-development alternatives".
  - Demand drivers: commercial/industrial construction, infrastructure funding, labour, single-family starts, weather. Data-centre, manufacturing and energy capex were expected to support 2026 demand.
  - IIJA authorised $56.8B for FY2026 Federal-aid highways, and that funding "will expire at the end of FY 2026".
- **Per-capita (derived; inputs as labelled).**
  - Construction aggregate 2025 ≈ 0.72 × 1.5 + 0.87 = 1.95 Gt (FACT + DR2:5).
  - U.S. population about 340.1 million (Census V2024, FACT[U]).
  - That gives **≈5.7 t/person/yr (≈6.3 short tons)** of construction aggregate, and ≈7.0 t/person/yr including non-construction crushed stone.
  - Association claims of roughly 10 tons per person per year are FACT[U] and are not consistent with this derivation unless they use a different scope.
- **Regional studies.**
  - USGS regional aggregate supply studies (Front Range/Denver; Puget Lowland) and W. H. Langer's methodology papers: FACT[U], not re-read this pass.
  - Ontario's *State of the Aggregate Resource in Ontario Study* (SAROS, 2009–2010) and TOARC annual production statistics: per-capita figures OPEN; commonly quoted as above the U.S. level.
  - California Geological Survey **Map Sheet 52**: forecasts 50-year demand per Production-Consumption (P-C) region as per-capita consumption × projected population and compares it with *permitted* reserves (FACT[U], methodology). The latest edition (2018) numbers are OPEN because the CGS PDF URL was not found.
- **DESIGN.** These public studies define the two *validation* targets for the gym's demand generator: (a) a per-capita intensity by region and (b) "years of permitted supply". A sealed world should reproduce realistic distributions of both.

#### 2.11.5 Demand intensity and forecasting

- **Physical intensity (DR1:57–63, derived).** One lane-mile 12 ft wide with an 8-inch base is about 1,565 yd³, about 2,270 short tons at 1.45 st/yd³, before pavement aggregate. A 12-inch base is +50%.
- **Association rules of thumb (FACT[U], not re-verified).** About 400 tons per new house and roughly 85,000 tons per mile of four-lane interstate are widely repeated by NSSGA-type sources. Per-warehouse and per-data-centre intensities are **OPEN**. DESIGN: derive them bottom-up from slab area × thickness × concrete aggregate fraction (about 80% of ready-mix by weight; asphalt about 95%, DR2:39), plus site base and utilities.
- **Lead–lag chain (DR1:65):** appropriation → obligation → letting → award → mobilisation → material order → shipment. Phase timing front-loads aggregate (site work and base) ahead of structure.
- **Forecasting.** USGS names the drivers qualitatively (FACT). Public regression evidence linking shipments to starts or lettings was not verified (OPEN). BASELINE (DESIGN): project-level demand generation from synthetic lettings, permits and starts with phase-timing kernels. ADVANCED: hierarchical Bayesian forecasting calibrated to USGS quarterly state shipments.

### 2.12 Maintenance and reliability

- **Dominant failure modes (FACT[U]; engineering practice; Metso CSH5 discusses liner wear profiles and wear-part life).**
  - Crushers: liner and mantle/concave wear (gradual, which shifts product size), bearings, eccentric/countershaft, hydraulic setting and tramp-release systems, tramp-iron events, toggle plates on jaws.
  - Conveyors: belt damage and rips, splice failure, idler and pulley bearings, misalignment, gearboxes and drives.
  - Screens: media wear and breakage, side-plate and cross-member fatigue cracking, exciter bearings, springs.
- **Economic framing.**
  - Metso: +1 point availability gives +4.3% profit, and a 10-day stoppage can wipe out annual profit (FACT).
  - DR1:130: expected lost contribution = P(failure) × constrained tons × contribution/t, adjusted for stockpile cover.
  - DR2:303: target the assets that stop the whole value stream first.
- **Reliability models (FACT[U], standard).**
  - Weibull life R(t) = exp(−(t/η)^β): β > 1 for wear-out such as liners and bearings, β ≈ 1 for random events such as tramp metal.
  - Repairable systems use NHPP (power-law, Crow-AMSAA) intensity λ(t) = (β/η)·(t/η)^(β−1).
  - Series availability A = Π A_i with A_i = MTBF/(MTBF + MTTR). Surge bins and stockpiles decouple stages, so that a stage outage stops downstream only after the buffer empties.
  - Critical spares: Poisson demand over lead time → stock level s with service level α.
- **Wear as a state.** Liner wear moves K1/K2, and therefore product PSD, and lowers capacity before failure. Asbjörnsson modelled gradual deterioration with wear (FACT[U], *Minerals Eng.* 2012 per Chalmers record). Wear-part consumption (g/t) is lower under choke feed (FACT, Metso CSH5).
- **Published availability / MTBF benchmarks for U.S. aggregate plants: OPEN.** None was verified this pass.
- **Gym recommendation.**
  - BASELINE: each component has Weibull time-to-failure plus a wear state. PM and inspection actions reset or reduce hazard. Condition-monitoring signals are noisy functions of hidden degradation, so agents can buy sensors and infer it. Repair needs parts (inventory with lead time) and crew.
  - ADVANCED: physics-of-failure for bearings (L10 life vs load) and liner wear profiles from Evertsson/DEM.
  - **HYPOTHESIS:** agents using condition signals cut expected lost contribution vs time-based PM. Test: sealed-world A/B with identical hidden failure draws (common random numbers).

### 2.13 Energy

- **Electricity (crushing).** Bond plus Metso example (§2.1.5): about 0.8 kWh/st theoretical vs about 1.2–1.3 kWh/t of crusher draw (derived). **Whole-plant electricity per ton (crushing + screening + conveying + washing pumps) is OPEN.** Candidate verification sources are aggregates Environmental Product Declarations (EPDs), the DOE *Mining Industry Energy Bandwidth Study* (2007) and Nordic LCA studies; none was re-read this pass.
- **Demand charges.** Industrial tariffs bill $/kW-month on peak 15/30-minute demand. Crusher start-ups and simultaneous plant starts set the peak (FACT[U]). U.S. demand-charge levels are OPEN. DESIGN: a tariff object with energy, demand and time-of-use components per utility territory. Agents can stagger starts or run off-peak.
- **Diesel.** Loading and hauling fuel per ton is OPEN this pass. DESIGN: fuel/h = SFC × rated power × load factor per machine class, calibrated to OEM performance-handbook tables. Fuel per ton then follows from cycle time and payload.
- **Cost share.** In Metso's crusher-only example, energy is about a quarter of crusher operating cost; the pie shows capital 39%, wear parts 21%, other 15% (FACT for the pie values; energy share derived as the remainder).

### 2.14 Electrification and autonomy

- **Cat / Luck Stone, Bull Run (Chantilly, VA) (FACT).**
  - Autonomous Cat 777 trucks with MineStar Command for hauling went live in November 2024. They had hauled 1 Mt by July 2025 and **more than 3.5 Mt** by September 2026.
  - On 2026-09-16 two Cat 775 fleets were announced for Luck Stone's **Boscobel** and **Bealeton** operations, with loader technology. This is "the first time Caterpillar will deploy its autonomous haulage solution on the Cat 775". No deployment dates or productivity figures were given.
  - Caterpillar AHS fleet-wide: >13 Bt hauled and >455 million km "with no reported injuries while operating".
  - Sources: https://www.globalminingreview.com/mining/16092026/luck-stone-builds-on-autonomous-hauling-success-with-caterpillar/; Cat press pages via search. A Cat executive is quoted with four 777s at Bull Run (FACT[U]).
- **Pronto (FACT[U], BusinessWire and trade press via search).**
  - Camera-based retrofit autonomous haulage.
  - Acquired SafeAI in July 2025.
  - Heidelberg Materials' Lake Bridgeport, TX limestone quarry: >2 Mt hauled autonomously with a mixed Cat + Komatsu fleet (BusinessWire 2026-01-15). Heidelberg plans about 100 autonomous trucks by 2028 (trade press, FACT[U]).
  - Komatsu North America launched "Komatsu Smart Quarry Autonomous" with Pronto via dealers (BusinessWire 2025-08-07, FACT[U]).
- **Electric quarry demonstrations.** Volvo CE / Skanska "Electric Site" at Vikan Kalk (Sweden, 2018) used autonomous battery haulers and electrified loading. Its claimed CO₂ and cost reductions were **not re-verified (OPEN)**.
- **Conveyors vs trucks (FACT[U]).** In-pit crushing and conveying (IPCC) trades flexibility for lower energy and labour per t-km. Its economics depend on haul length, face-advance rate and relocation cost.
- **Gym recommendation (DESIGN).** Autonomy, electrification and IPCC are capex **options** with:
  - uncertain productivity multipliers (prior wide, because no public audited numbers exist);
  - labour substitution;
  - safety-incident hazard reduction;
  - site-suitability constraints (road geometry, mixed traffic, fleet size).
  The gym should not hard-code vendor claims. DR1:249 sets the financial test: labour, fleet, throughput or safety must actually change.

### 2.15 Safety and health regulation

- **Respirable crystalline silica (FACT unless noted).**
  - The 2024 final rule set PEL 50 µg/m³ and action level 25 µg/m³ (8-h TWA). It was published 2024-04-18 and effective 2024-06-17; coal compliance was 2025-04-14 (FACT[U] for these three dates); MNM compliance was due **2026-04-08** (FACT, P26-01).
  - The Eighth Circuit stayed compliance on **2025-04-11** (FACT, P26-01).
  - MSHA's PIB P26-01 (2026-04-09) says MSHA continues enforcing the existing MNM standards 56.5001, 56.5005, 57.5001 and 57.5005 and is delaying the conforming amendments by Federal Register notice. Some commentators call the delay "indefinite"; it runs until the court's stay ends (FACT[U] for the "indefinite" characterisation).
  - 2026-11-10 proposal (Safety+Health 2026-11-11, FACT): retains the 50 µg/m³ PEL; sampling "as frequently as necessary"; removes periodic evaluation and post-evaluation sampling; citations only on MSHA samples; voluntary medical exams for new MNM miners and changed surveillance; removes NIOSH X-ray reporting; incorporates OSHA 1910.134 by reference; bars miner rotation as a corrective action. FR publication was scheduled 2026-11-12, comments close Jan 11, and a virtual hearing is set for Dec 15.
  - NSSGA's 8th Circuit case is pending with no reported ruling (FACT, same source).
- **Surface mobile equipment.** 30 CFR part 56 subpart T (§56.23000) requires surface MNM operators to "develop, implement, and update a written safety program for surface mobile equipment" (FACT, LII). The final rule was published January 2024 and became effective 2024-07-17 (FACT[U]). Any 2025–2026 changes are OPEN.
- **Berms and haulage.** 30 CFR 56.9300 berm rule (FACT, §2.7.1). Powered haulage is a leading MNM fatality category (FACT[U]; current-year statistics OPEN).
- **Gym recommendation (DESIGN).**
  - Safety and health are **hazard processes** coupled to exposure: dust from crushing, screening and haul roads; mobile-equipment interactions. Controls (water sprays, enclosures, proximity detection, traffic plans) reduce hazard at a cost.
  - Regulation is a regime-switching object (stayed / proposed / final). Enforcement intensity is a parameter.
  - Scoring penalises incidents heavily and **never** rewards a policy that trades safety for tons.

### 2.16 Incumbent software and AI vendor landscape

| Vendor / product | Category | Owner / status (verified level) | What it holds | Integration surface | Public claims (labelled) |
|---|---|---|---|---|---|
| Command Alkon (COMMANDseries, Integra, CONNEX, TrackIt, TFleet, Sales & Quoting) | Ticketing, dispatch, quoting, fleet | Thoma Bravo portfolio (FACT[U]). Acquired Trimble Construction Logistics (completed ~2020-11-02), Libra Systems (Dec 2020), Marcotte Systems (Jul 2024), Ruckit (date OPEN) (FACT[U]) | Orders, tickets, scale weights, truck GPS and status, quotes | CONNEX collaboration platform; partner integrations (e.g. Tread, Slabstack) (FACT[U]) | $20M (Sep 2024) to finish "Aggregates and Asphalt Cloud" Dispatch and Scale Ticketing, said available early 2025 (FACT[U]) |
| Libra Systems (now Command Alkon) | Plant automation, scale ticketing, Sentinal GPS/asset | Wholly owned Command Alkon subsidiary since Dec 2020 (FACT[U]) | Scale tickets, plant data | Via Command Alkon | — |
| Ruckit (now Command Alkon) | Digital ticketing, invoice reconciliation, third-party hauler management | Acquired by Command Alkon (FACT[U]; date OPEN) | Hauler tickets, invoices | Via Command Alkon | — |
| HaulHub Technologies | DOT e-Ticketing, digital daily work reports, inspection | Independent, venture-backed; ~$35M raised (Series B) per CB Insights (FACT[U]) | DOT-side delivery tickets, inspection records | DOT enterprise platforms | — |
| TRUX; Tread (Canada, founded 2016) | Dump-truck dispatch, e-ticketing, driver pay | Independent (FACT[U]) | Hauler dispatch, tickets | Tread integrates with Command Alkon CONNEX, Sage Intacct, QuickBooks (FACT[U]) | — |
| Trimble / Viewpoint (Vista, Spectrum) | Construction ERP / accounting | Trimble (FACT[U]) | GL, job cost, equipment | APIs / partner ecosystem (FACT[U]) | CRH: ~15 ERPs across SAP and Viewpoint being consolidated to SAP (DR1:247) |
| SAP S/4HANA; Oracle JD Edwards; Microsoft Dynamics (with aggregates ISV add-ons) | ERP | Vendors as named (FACT[U]); **specific Dynamics aggregates ISVs OPEN** | Financials, inventory valuation, procurement | OData/BAPI/REST (generic, FACT[U]) | — |
| HCSS | Heavy-civil estimating, equipment, safety | Independent (FACT[U]) | Estimates, equipment hours | APIs (FACT[U]) | — |
| Metso Metrics (+ Production Tracker) | OEM telematics | Metso (FACT[U]) | Machine data, conveyor mass flow | **External API** to customer systems (FACT[U], Rock Products 2024-05-06) | — |
| Metso Bruno / My Plant Planner | Plant simulation / configurator | Metso (FACT[U]) | Flowsheet designs | Desktop / web | ~3,000 licensed users (one Metso source; FACT[U]) |
| Sandvik (My Sandvik, plant automation); Weir Synertrex; Haver & Boecker Pulse; McLanahan; Superior; KPI-JCI/Astec; Telsmith | OEM condition monitoring / IIoT | OEMs (FACT[U], names only; product details **OPEN**) | Vibration, temperature, hours | Vendor portals / APIs (OPEN) | — |
| Weir ESCO / Motion Metrics | Machine vision (GET, fragmentation, payload) | Weir; deal announced Nov 2021, initial CAD$150M (FACT[U]) | Images, fragmentation and payload metrics | Vendor platform | — |
| Propeller Aero; DroneDeploy; Stockpile Reports; Skycatch; Kespry | Drone survey / stockpile inventory | Propeller (FACT, claims page). Stockpile Reports: Redmond WA; American Robotics (Ondas) automated drones 2021 (FACT[U]); no 2024–25 acquisition found (OPEN). Others FACT[U] | Surfaces, volumes, inventory reports | Exports / APIs (OPEN per vendor) | Propeller: 1–3 cm, "97–99% volumetric accuracy" (claim) |
| Strayos | AI blast design, 3D, fragmentation | Independent; ~$1.87M raised (CB Insights, FACT[U]); 2025 XPLOSMART alliance with BME (Omnia) (FACT[U]) | Drone models, blast designs, fragmentation | Integrations with drills (CR Digital Thunderbird) (FACT[U]) | 30% less secondary breakage, 25% lower opex at one site (vendor case, FACT[U]) |
| Orica (BlastIQ, 4D…), Dyno Nobel (digital), Austin Powder; WipWare (WipFrag), Split Engineering | Blasting digital / fragmentation analysis | Vendors (FACT[U]); WipFrag used as reference truth in Tosun 2014 (FACT) | Blast logs, loading, fragmentation | Vendor platforms | — |
| Caterpillar MineStar (Command for hauling, Edge) | Fleet management / autonomy | Caterpillar (FACT for Command at Bull Run) | Fleet telemetry, payload, cycles | Vendor platform | §2.14 |
| Komatsu Smart Quarry (Autonomous with Pronto); Volvo CE Co-Pilot / connected site; Epiroc (incl. Loadrite scales) | Fleet / autonomy / payload | Vendors (FACT[U]) | Payload, cycles | Vendor platforms | — |
| Pronto (incl. SafeAI) | Retrofit autonomous haulage | Independent; acquired SafeAI Jul 2025 (FACT[U]) | Autonomy logs | — | Heidelberg Bridgeport >2 Mt (FACT[U]) |
| Slabstack; BulkSource (BidSmart); PriceBee; INFORM; PROS (Tarmac UK) | Pricing / CRM / sourcing optimisation | Vendors (FACT[U]) | Quotes, win/loss, mix, sourcing | Command Alkon partner (Slabstack) (FACT[U]) | INFORM: a ready-mix producer's sourcing cost of $61M/yr was cited (FACT[U]) |
| GroundedAI (ex-RockMass, Toronto, 2016) | Rock-mass mapping AI | Independent; C$2.5M seed Dec 2020 (FACT[U]) | Structural mapping | — | Mining/tunnel focus, not aggregates |

**Where an evidence-native agent operating layer fits (DESIGN).**

1. **Systems of record stay where they are.** Tickets and orders live in Command Alkon or Libra-type systems. Financials live in ERP (SAP, Vista, JDE, Dynamics). Telemetry lives in OEM clouds (Metso Metrics, MineStar). Surfaces and volumes live in Propeller or DroneDeploy. Lab results live in LIMS or spreadsheets. Maintenance lives in the CMMS. FA's shadow mode reads them through **read-only connectors**, never writes, and never controls equipment.
2. **The gap FA fills is cross-system *reconciliation and counterfactual scoring*.** Specifically:
   - mass balance across belt scales, tickets, surveys and the stockpile model;
   - quality traceability from bench to test to ticket to customer;
   - delivered-cost market models (competitor cost estimates built only from public and own data, with no competitor price exchange — DR2:323);
   - decision logs scored against simulated counterfactuals.
   No vendor found does this, and incumbents optimise inside their own silo (HYPOTHESIS; see §4).
3. **Partners vs competitors.**
   - Likely *partners* (data sources): Command Alkon (CONNEX), OEMs with APIs, drone platforms.
   - Potential *competitors*: Command Alkon's own analytics and quoting, pricing vendors (Slabstack, BulkSource), and any OEM "digital twin".
   - FA's differentiator is the sealed-world gym: it can *prove* decision quality before advice touches a real company.

---

## 3. Implications for FrankenAggregates (DESIGN)

### 3.1 Fidelity ladder

| Level | Use | Plant | Blast | Market | Logistics | Speed target |
|---|---|---|---|---|---|---|
| L0 analytic | Unit tests, sanity checks, curriculum warm-up | Fixed yield slate per site | Fixed X50 | Salop/Hotelling closed form | Distance × rate | ≥10⁶ site-days/s (TARGET) |
| **L1 baseline (default gym)** | Sealed-world tournaments | Discrete-time ticks; precompiled Whiten matrices; Metso-factor screens; partition-curve washers; surge bins; Weibull failures | Kuz-Ram + Swebrec with learned A; PPV/airblast attenuation | Delivered-cost nested logit + capacity + qualification + freight absorption | Erlang-C/Allen–Cunneen queues; legal-payload tables; ATRI-anchored truck cost; URCS-like rail; contracts of affreightment | One site-year at 15-min ticks in ≤1 s on one core (TARGET; HYPOTHESIS to benchmark) |
| L2 high-fidelity | Calibration, validation, "hard mode" | Plitt cyclones, Kynch thickeners, segregation, moisture drain-down | Two-component fines; image-analysis observation bias | Structural spatial price discrimination (Miller–Osborne-style); dynamic entry (Ryan-style) | Embedded DES at scale houses; hauler-market clearing | Offline |
| L3 reference | Generating emulator tables | Evertsson / DEM / commercial simulators (outside FA) | — | — | — | Offline, not in the loop |

**Rule (DESIGN):** every L1 component must have a named L2/L3 reference and a published emulator error. An agent's score is always computed on hidden truth at the world's fidelity level. Observations pass through explicit observation models: belt-scale drift, lab-test precision, survey error, image-analysis fines bias.

### 3.2 State representation (DESIGN)

- **Material stream:** a mass vector over a fixed sieve series (20–30 classes, √2 spacing, 0.075–300 mm), plus per-class attribute channels:
  - flaky mass;
  - −75 µm clay vs rock-dust split;
  - moisture;
  - lithology tags (to carry LA, soundness, Micro-Deval, absorption and ASR class by mass weighting).
  Mixing is mass-weighted. Tests are noisy functionals of this state.
- **Site:** bench block model (true + estimated), plant graph, stockpiles (geometry-light), fleet, scale house, water system, permits (limits as constraints), and neighbours (receptor distances → blast-charge limits).
- **Market:** customers located on a road network with demand processes by end-use. Each has qualification requirements per product, plus competitors with hidden costs and capacities.
- **Regime objects:** silica-rule state, vibration limits, weight-law tables and federal funding cliffs (IIJA through FY2026, FACT via USGS) as stochastic regime processes.

### 3.3 What agents decide, and what the scorer must see (DESIGN)

- **Decisions.** Panel sequence; blast pattern and powder factor; CSS and stage configuration; wash settings; sampling effort; stockpile builds; maintenance and spares; dispatch and appointments; price/quote per customer and product (no competitor price exchange); logistics contracts; capex options (autonomy, conveyors, plant debottleneck); reserve drilling and disclosure.
- **Scoring channels.** Weighted by the Metso sensitivity evidence (yield and availability matter about 4–5× per point), plus:
  - cash contribution;
  - inventory-days and co-product imbalance (DR1:120);
  - reconciliation variance (DR1:124);
  - service (on-time delivered tons, queue minutes converted to paid hours, DR1:144);
  - quality failures and DOT status;
  - safety and regulatory incidents (heavily weighted, never traded for tons);
  - honesty of disclosures (reserve statements vs truth; S-K 1300 grammar).

### 3.4 Calibration and validation programme (DESIGN)

1. Build Whiten-emulator tables from published or simulated PSD data. Report emulator error per sieve.
2. Calibrate the screen-factor model to vendor sizing outputs.
3. Calibrate Kuz-Ram A per lithology to site fragmentation data in shadow mode, carrying the image-analysis bias explicitly.
4. Calibrate the market model so that (a) delivered-cost radii and (b) SSNIP-implied markets resemble DOJ case structures, and (c) per-capita intensity is about 5–7 t/person/yr nationally with regional dispersion.
5. Calibrate truck economics to ATRI with a vocational adjustment (OPEN until dump-truck rate data are obtained).
6. Validate rail costs against URCS Phase III outputs for representative aggregates moves.
7. Publish all calibration residuals as gym metadata, consistent with "scored honestly".

### 3.5 Connectors and shadow mode (DESIGN)

- **Read-only adapters, in priority order:**
  1. ticket/dispatch (Command Alkon / Libra / Ruckit, HaulHub for DOT jobs);
  2. ERP (SAP, Vista, JDE, Dynamics);
  3. drone surveys (Propeller, DroneDeploy, Stockpile Reports);
  4. OEM telemetry (Metso Metrics API, MineStar);
  5. lab / LIMS and DOT catalogs (TxDOT AQMP PDFs as a public feed);
  6. CMMS.
- Each adapter emits **evidence records** (source, time, hash, confidence) into FA's ledger. Disagreements between sources are first-class events, never silently resolved.
- Public feeds that can seed and validate worlds: USGS MCS and quarterly MIS, the STB Waybill (2024), URCS, ATRI annual, DOT rated-source catalogs, MSHA mine IDs (not tonnage; DR1:255), S-K 1300 10-K tables.

---

## 4. Risks, traps, and OPEN items

### 4.1 Modelling traps

1. **Treating nameplate tph as capacity.** Bottlenecks move with moisture, wear, screen load and the scale house (DR1:122; Metso load rules). Mitigation: discrete-time plant with buffers.
2. **Single "yield %".** Co-products are a slate; producing more premium product can bloat fines (DR1:120). Mitigation: per-product yield and inventory penalties.
3. **Uncalibrated empirical models.** Kuz-Ram can be 33–40% off (FACT), and Plitt needs site factors (FACT[U]). Mitigation: hidden site factors that agents must learn.
4. **Image-analysis "truth" is biased against fines.** Mitigation: an observation model separate from truth.
5. **Freight saving ≠ producer cash** (DR1:144). Mitigation: hauler-market clearing in L2 and explicit contract terms.
6. **Applying coal (SMCRA) blasting rules to quarries.** Mitigation: a jurisdiction table, with state values OPEN.
7. **Reserve tons treated as one homogeneous number.** Mitigation: reserves split by permit, quality and product (DR1:85; S-K 1300 grammar).
8. **Antitrust hazard in pricing agents.** Using competitor price exchange would be both unrealistic for compliance and dangerous (DR2:323). Mitigation: agents only see own data and public information; this is enforced in the sim API.
9. **Trusting vendor claims.** Propeller "97–99%", Strayos "30%/25%" and autonomy press releases are claims; none comes with audited methodology. Mitigation: priors with wide variance.
10. **Silica date drift.** DR1:95 is outdated. Regulatory facts must carry an "as-of" and a regime state.

### 4.2 OPEN items, with suggested tests

| ID | Open question | Suggested resolution / test |
|---|---|---|
| O1 | U.S. aggregates powder-factor ranges by rock type | Obtain ISEE Blasters' Handbook tables or shadow-site blast logs; fit distributions |
| O2 | Typical circulating loads and −#200 generation by lithology | Run JKSimMet/Bruno/AggFlow on canonical flowsheets; compare with shadow-site belt scales |
| O3 | Whole-plant kWh/t and diesel L/t for U.S. quarries | Read aggregates EPDs (NSSGA program) and the DOE bandwidth study; shadow-site utility bills |
| O4 | Vocational dump-truck $/h and $/ton-mile by region | State DOT rental-rate schedules, prevailing-wage hauling rates, shadow-site hauler invoices |
| O5 | State blasting PPV/airblast limits for non-coal quarries | Compile PA 25 Pa. Code 211, VA, GA, NC, OH, TX rules into a table |
| O6 | Current ASTM C33-23 / R80 thresholds and test precision (σr, σR) | Purchase standards or use DOT specs that restate them |
| O7 | CGS MS 52 (2018) statewide numbers; SAROS per-capita; USGS Front Range / Puget studies | Fetch the primary PDFs in a later pass (web-search quota exhausted this pass) |
| O8 | DOJ complaint market definitions verbatim (product × county × qualification) | Pull complaints and CISs from justice.gov via the case-search interface |
| O9 | Sandvik PlantDesigner status; Weir Synertrex, Haver Pulse, McLanahan monitoring specifics | Vendor primary pages |
| O10 | Ruckit acquisition date; Stockpile Reports ownership; Dynamics aggregates ISVs | Press releases / vendor sites |
| O11 | Aggregates-native AI start-ups 2020–2026 beyond those found | Systematic scan (Crunchbase / trade press) when search budget allows; HYPOTHESIS: none offers cross-system reconciliation + counterfactual scoring |
| O12 | Autonomy productivity and cost effect at Bull Run / Bridgeport | Not public. Treat as a prior; ask in shadow-mode partnerships |
| O13 | MSHA mobile-equipment safety-program compliance date and any 2025–26 changes | Federal Register lookup |
| O14 | STB 2024 demurrage billing rule details | STB docket lookup |
| O15 | Published cross-site validation errors for steady-state crushing simulators | Literature review; otherwise FA publishes its own |

### 4.3 Verification backlog (FACT[U] → FACT)

Highest-value re-verifications for the next pass:
- Plitt and Whiten equations (primary papers or JKMRC text);
- Cunningham n equation;
- Swebrec/KCO forms;
- RI 8507 curve breakpoints;
- C33-23 limits;
- R80 class bands;
- Cat Performance Handbook rolling-resistance table;
- ATRI 2025 per-hour figure (full PDF; the July 2026 PDF URL returned 404);
- Command Alkon acquisition dates;
- Pronto–Heidelberg figures (BusinessWire returned 403);
- Census population used for per-capita.

---

## 5. Evidence rows

| tmp-id | statement | anchor | label |
|---|---|---|---|
| R7-001 | The Eighth Circuit stayed compliance with MSHA's 2024 Silica Rule on 2025-04-11. | https://www.msha.gov/compliance-and-enforcement/compliance-assistance/program-information-bulletins/p26-01 | FACT |
| R7-002 | MSHA PIB P26-01 was issued 2026-04-09. | same as R7-001 | FACT |
| R7-003 | Under P26-01, MSHA continues to enforce existing MNM standards 30 CFR 56.5001, 56.5005, 57.5001, 57.5005. | same as R7-001 | FACT |
| R7-004 | The 2024 rule's MNM part 56/57 amendments had been scheduled to take effect 2026-04-08. | same as R7-001 | FACT |
| R7-005 | MSHA announced on 2026-11-10 a silica proposal retaining the 50 µg/m³ 8-h TWA PEL. | https://www.safetyandhealthmagazine.com/msha-set-to-publish-updated-proposed-rule-on-silica/ | FACT |
| R7-006 | The 2026-11 proposal would issue citations only on MSHA's own samples and remove periodic-evaluation sampling. | same as R7-005 | FACT |
| R7-007 | The 2026-11 proposal's comment period closes January 11, with a virtual hearing on December 15. | same as R7-005 | FACT |
| R7-008 | NSSGA's silica lawsuit in the 8th Circuit was pending with no reported ruling as of 2026-11-11. | same as R7-005 | FACT |
| R7-009 | DR1 states the MNM silica compliance date as 2026-04-08 without the court stay; it is outdated. | DR1:95 vs R7-001 | FACT |
| R7-010 | 30 CFR 56.23000 requires a written safety program for surface mobile equipment at surface MNM mines. | https://www.law.cornell.edu/cfr/text/30/56.23000 | FACT |
| R7-011 | 30 CFR 56.9300 requires berms at least mid-axle height of the largest self-propelled mobile equipment that usually travels the road. | https://www.law.cornell.edu/cfr/text/30/56.9300 | FACT |
| R7-012 | 30 CFR 816.67 limits PPV to 1.25 in/s at 0–300 ft, 1.00 at 301–5,000 ft, 0.75 beyond 5,000 ft. | https://www.law.cornell.edu/cfr/text/30/816.67 | FACT |
| R7-013 | 30 CFR 816.67 scaled-distance factors are 50, 55, 65 for those distance bands, with W = (D/Ds)² per 8 ms. | same as R7-012 | FACT |
| R7-014 | 30 CFR 816.67 airblast limits are 134/133/129 dB peak for 0.1/2/6 Hz flat systems and 105 dBC slow. | same as R7-012 | FACT |
| R7-015 | 30 CFR 816.67 bars flyrock beyond half the distance to the nearest dwelling or beyond the permit boundary. | same as R7-012 | FACT |
| R7-016 | USBM RI 8507 found threshold damage typically at ~2–3 in/s and never below 0.5 in/s. | Johnson Hannen summary (wje.com) via search; Siskind et al. 1980 | FACT[U] |
| R7-017 | In 12 limestone-quarry blasts, uncalibrated Kuz-Ram over-predicted X50 by 32.6–39.9% vs WipFrag. | Tosun et al. 2014, Arch. Min. Sci. 59(2):477–488, DOI 10.2478/amsc-2014-0034 | FACT |
| R7-018 | Tosun et al. recalibrated the Kuz-Ram rock-mass coefficient from 0.06 to 0.0383 for that quarry. | same as R7-017 | FACT |
| R7-019 | Kuznetsov's X50 uses the ANFO-strength term (S_ANFO/115)^(−19/30) and a 0.8 exponent on V0/Qe. | same as R7-017 | FACT |
| R7-020 | Lilly's rock factor is A = 0.06·(RMD + JF + RDI + HF); practical A is ~7/10/13 for medium-hard/fissured/low-fissure hard rock. | same as R7-017 | FACT |
| R7-021 | Kuz-Ram is known to under-predict fines. | Cunningham 2005 "Kuz-Ram 20 years on" via search | FACT[U] |
| R7-022 | The Swebrec function is P(x) = 1/{1 + [ln(x_max/x)/ln(x_max/x50)]^b}. | Ouchterlony 2005, Mining Technology 114(1):29–44 | FACT[U] |
| R7-023 | Typical F80/P80 reduction ratios: primary gyratory 6–8, jaw 3–5, HSI 5–8. | Metso CSH5 §6 (AusIMM PDF) | FACT |
| R7-024 | Typical F80/P80 reduction ratios: secondary cone 3–4, tertiary cone 2–3.5, VSI 1.5–2 (rock-on-rock) / 1.5–3 (rock-on-anvil). | Metso CSH5 §6 | FACT |
| R7-025 | Metso recommends no −5 mm feed and max 3% feed moisture for cone crushers. | Metso CSH5 §6 | FACT |
| R7-026 | Metso rule of thumb: final crushing stage at 100% load, secondary 80%, primary 70%. | Metso CSH5 §6 | FACT |
| R7-027 | Compressive crushers give best product shape at reduction ratio 1.5–2.5. | Metso CSH5 §6 | FACT |
| R7-028 | Choke (full-cavity) feed lowers nominal kWh/t and wear g/t and improves shape vs half-full feed. | Metso CSH5 §6 cavity-filling table | FACT |
| R7-029 | In Metso's granite example, 4–16 mm product flakiness was 29.3% vs 14.0% depending on which stages produced it. | Metso CSH5 §6 | FACT |
| R7-030 | EN 933-3 flakiness index 10% roughly equals BS 812 flakiness index 12%. | Metso CSH5 | FACT |
| R7-031 | Metso screen sizing: Area = Qu·S/Qspec with Qspec = A·B·C·D·E·F·G·H·I·J·K·L and S = 1–1.4. | Metso CSH5 §4 | FACT |
| R7-032 | Metso screen moisture factor L is 1.0 (≤3%), 0.85 (3–5%), 0.7 (6–8%). | Metso CSH5 §4 | FACT |
| R7-033 | Metso screen efficiency factor J is 1.4 at 70%, 1.0 at 90%, 0.9 at 96% efficiency. | Metso CSH5 §4 | FACT |
| R7-034 | Metso deck-position factor D is 1, 0.9, 0.8, 0.7 for decks 1–4. | Metso CSH5 §4 | FACT |
| R7-035 | In Metso's example, +1% yield raises profit 5.2% and +1 point availability raises profit 4.3%. | Metso CSH5 §6 | FACT |
| R7-036 | Metso states a ten-day stoppage can wipe out the entire annual profit (example plant). | Metso CSH5 §6 | FACT |
| R7-037 | Bond's law: E = 10·Wi·(1/√P80 − 1/√F80) with P80, F80 in µm. | Metso CSH5 §13 | FACT |
| R7-038 | Metso's Bond work-index test database: n = 1,432, mean 12.8, sd 5.6. | Metso CSH5 §13 histogram | FACT |
| R7-039 | Metso's five-case flowsheet example draws 279–389 kW of crusher power at 363,200–468,800 t over 1,600 h. | Metso CSH5 §6 | FACT |
| R7-040 | Implied crusher-only specific energy in that example is ~1.23–1.33 kWh/t. | derived from R7-039 | DESIGN |
| R7-041 | Metso's example cost pie: capital 39%, wear parts 21%, other 15% (energy the remainder). | Metso CSH5 §6 | FACT |
| R7-042 | A larger drill pattern lowers drilling/blasting cost but raises hammering, loading and crushing cost (Metso dependency table). | Metso CSH5 Table 1 | FACT |
| R7-043 | Whiten crusher model: p = (I − C)(I − BC)⁻¹f with classification parameters K1, K2, K3. | Whiten 1972; R. P. King crusher notes (911metallurgist) via search | FACT[U] |
| R7-044 | Andersen–Napier-Munn regress K1/K2 on CSS, throughput, F80, liner age and eccentric throw. | MDPI Minerals 14(9):919 abstract; SysCAD help via search | FACT[U] |
| R7-045 | Evertsson's 2000 Chalmers PhD "Cone Crusher Performance" models crushing events with selection and breakage functions. | https://research.chalmers.se/publication/759 | FACT[U] |
| R7-046 | Evertsson & Bearman 1997 report selection values 0.05 < S < 0.4 linked to stroke/bed-height. | Minerals Eng. 10:199–214 via search | FACT[U] |
| R7-047 | Asbjörnsson's 2015 Chalmers PhD "Crushing Plant Dynamics" models wear, conveyors and bins dynamically. | https://research.chalmers.se/publication/224408 | FACT[U] |
| R7-048 | AggFlow is supplied by BedRock Software (since 1993) and covers >2,500 equipment models. | aggflow.com; hub-4.com via search | FACT[U] |
| R7-049 | Metso's free My Plant Planner (2020) is based on Metso Outotec VPS and Bruno. | engineeringnews.co.za 2020-06-03 via search | FACT[U] |
| R7-050 | Limn is an Excel add-in steady-state flowsheet tool, not a dynamic simulator. | OneMine (Leroux & Hardie); Bennett MRes via search | FACT[U] |
| R7-051 | Plitt's 1976 hydrocyclone model gives empirical equations for cut size, flow split, throughput and sharpness. | CIM Bull. 69(776) (store.cim.org listing) | FACT[U] |
| R7-052 | FHWA estimates at least 159 Mt (175 Mst) of quarry by-products generated per year in the U.S. | https://www.fhwa.dot.gov/publications/research/infrastructure/structures/97148/qbp121.cfm via search | FACT[U] |
| R7-053 | Tertiary cone circuits run reduction ratios below 2:1 with generally high circulating loads. | Handbook text via 911metallurgist search snippet | FACT[U] |
| R7-054 | USGS: 2025 U.S. crushed stone 1.5 Gt worth $27B from ~3,500 quarries. | https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf | FACT |
| R7-055 | USGS: 72% of 2025 crushed stone went to construction aggregate, 17% cement, 6% lime. | same as R7-054 | FACT |
| R7-056 | USGS: 2025e average unit value of crushed stone $18.50/t vs $13.26/t in 2021. | same as R7-054 | FACT |
| R7-057 | USGS: 37 Mt of recycled material and 10 Mt of imports in 2025e for crushed stone. | same as R7-054 | FACT |
| R7-058 | USGS: crushed-stone import sources 2021–24 were Canada 42%, Mexico 23%, Bahamas 15%, Honduras 15%. | same as R7-054 | FACT |
| R7-059 | USGS: IIJA authorized $56.8B in FY2026 for Federal-aid highways, expiring at end of FY2026. | same as R7-054 | FACT |
| R7-060 | USGS expects urban aggregate shortages to continue due to zoning and land-development alternatives. | same as R7-054 | FACT |
| R7-061 | Derived U.S. 2025 construction-aggregate intensity is ≈5.7 t (≈6.3 st) per person per year. | R7-055, DR2:5, Census V2024 ≈340.1M | DESIGN |
| R7-062 | Vulcan states no individual mining property is individually material. | VMC-10K-2025 | FACT |
| R7-063 | Vulcan's 2025 reserves/resources use average price assumptions of ~$14.30–$28.10/t by market. | VMC-10K-2025 | FACT |
| R7-064 | Vulcan: 13.8 Bt (83%) of 16.6 Bt reserves are on production-stage properties. | VMC-10K-2025 | FACT |
| R7-065 | Vulcan: 10.5 Bt (63%) of reserves are on owned land and 6.1 Bt (37%) on leased land. | VMC-10K-2025 | FACT |
| R7-066 | Vulcan reports reserves only where zoning and permits are in place, estimated by internal experts with QP review. | VMC-10K-2025 | FACT |
| R7-067 | Martin Marietta states no individual quarry or mine is material; reserves average ~85 years at 2025 production. | MLM-10K-2025 | FACT |
| R7-068 | Martin Marietta reserve tons are net of mining and plant-processing losses and exclude setbacks and plant-configuration areas. | MLM-10K-2025 | FACT |
| R7-069 | Martin Marietta has drill samples tested by an accredited lab for soundness and abrasion resistance. | MLM-10K-2025 | FACT |
| R7-070 | S-K 1300 §229.1303 allows summary reserve tables by geographic areas including states or groups of states. | https://www.law.cornell.edu/cfr/text/17/229.1303 | FACT |
| R7-071 | §229.1303 tables must include properties with ≥10% of combined M&I resources or reserves. | same as R7-070 | FACT |
| R7-072 | §229.1302 requires a TRS for each material property when first disclosing reserves/resources or after material change. | https://www.law.cornell.edu/cfr/text/17/229.1302 | FACT |
| R7-073 | §229.1302 requires the reserve price to provide a reasonable basis and be current as of fiscal year-end. | same as R7-072 | FACT |
| R7-074 | Vulcan: a truck carries 20–25 t; a railcar holds 4–5 truckloads; a barge 65 truckloads; its ocean vessels 2,500 truckloads. | VMC-10K-2025 | FACT |
| R7-075 | Vulcan: ~80% of aggregates shipments go directly from producing location to customer by truck. | VMC-10K-2025 | FACT |
| R7-076 | Vulcan: Calica (Mexico) and Puerto Cortés (Honduras) production and sales are halted. | VMC-10K-2025 | FACT |
| R7-077 | Martin Marietta's Bahamas and Nova Scotia contracts of affreightment are take-or-pay with min/max volumes, expiring 2026 and 2027. | MLM-10K-2025 | FACT |
| R7-078 | Martin Marietta met its shipping-contract minimum requirements in 2025. | MLM-10K-2025 | FACT |
| R7-079 | Martin Marietta cites rail risks including congestion, crew, railcar and locomotive availability. | MLM-10K-2025 | FACT |
| R7-080 | ATRI: 2025 average truck operating cost was $2.336/mi, up 3.4% from $2.260. | https://truckingresearch.org/2026/07/new-atri-report-details-accelerating-costs-and-low-profitability-despite-cuts/ | FACT |
| R7-081 | ATRI: 2025 cost excluding fuel was $1.854/mi, up 4.2%. | same as R7-080 | FACT |
| R7-082 | ATRI: tolls (+13.2%), repair and maintenance (+8.6%) and tires (+6.4%) had the largest 2025 increases. | same as R7-080 | FACT |
| R7-083 | ATRI's 2026 update was released 2026-07-15; the 2025 update was released 2025-07-01. | R7-080; https://truckingresearch.org/2025/07/new-atri-report-shows-trucking-profitability-severly-squeezed-by-high-costs-low-rates/ | FACT |
| R7-084 | ATRI's 2024 per-hour operating cost was $90.89 with fuel and $71.57 without. | CDLLife summary via search | FACT[U] |
| R7-085 | Federal Interstate limits are 20,000 lb single axle, 34,000 lb tandem, 80,000 lb gross, including tolerances. | https://www.law.cornell.edu/uscode/text/23/127 | FACT |
| R7-086 | The Federal Bridge Formula is W = 500·(LN/(N−1) + 12N + 36). | same as R7-085 | FACT |
| R7-087 | 23 U.S.C. 127 allows New Hampshire dump-trailer combinations with ≥6 axles up to 99,000 lb. | same as R7-085 | FACT |
| R7-088 | 23 U.S.C. 127 lets certain Kentucky segments carry vehicles up to 120,000 lb gross. | same as R7-085 | FACT |
| R7-089 | STB URCS Phase III is an Excel workbook that costs individual rail shipments; latest data year 2024. | https://www.stb.gov/reports-data/uniform-rail-costing-system/ | FACT |
| R7-090 | The latest STB Public Use Waybill Sample is 2024, and its revenue field may be masked. | https://www.stb.gov/reports-data/waybill/ | FACT |
| R7-091 | Autonomous Cat trucks went live at Luck Stone's Bull Run in November 2024 and hauled >3.5 Mt by September 2026. | https://www.globalminingreview.com/mining/16092026/luck-stone-builds-on-autonomous-hauling-success-with-caterpillar/ | FACT |
| R7-092 | On 2026-09-16 Cat and Luck Stone announced two autonomous Cat 775 fleets at Boscobel and Bealeton, Cat's first 775 AHS deployment. | same as R7-091 | FACT |
| R7-093 | The Cat/Luck Stone 2026 announcement reported no productivity, safety or utilization figures for Bull Run. | same as R7-091 | FACT |
| R7-094 | Pronto acquired SafeAI in July 2025. | TechCrunch 2025-07-15; e-mj via search | FACT[U] |
| R7-095 | Heidelberg Materials' Lake Bridgeport, TX quarry hauled >2 Mt autonomously with a mixed Cat/Komatsu fleet using Pronto. | BusinessWire 2026-01-15 via search | FACT[U] |
| R7-096 | Komatsu and Pronto launched "Komatsu Smart Quarry Autonomous" for quarry-size trucks in August 2025. | BusinessWire 2025-08-07 via search | FACT[U] |
| R7-097 | Command Alkon's acquisition of Trimble's Construction Logistics business was completed around 2020-11-02. | thomabravo.com press release via search | FACT[U] |
| R7-098 | Libra Systems (Harleysville, PA) became a wholly owned Command Alkon subsidiary in December 2020. | equipmentworld.com; globenewswire 2020-11-20 via search | FACT[U] |
| R7-099 | Command Alkon acquired Marcotte Systems in July 2024. | thomabravo.com; cemnet via search | FACT[U] |
| R7-100 | Command Alkon announced a $20M investment (Sep 2024) to finish Aggregates and Asphalt Cloud Dispatch and Scale Ticketing. | theasphaltpro.com 2024-09-18 via search | FACT[U] |
| R7-101 | Metso Metrics Production Tracker reports conveyor mass flow and Metrics data can feed customer systems via an external API. | https://rockproducts.com/2024/05/06/metso-presents-innovations-technologies-at-agg1/ via search | FACT[U] |
| R7-102 | Weir's acquisition of Motion Metrics was announced in November 2021 for an initial ~CAD$150M. | e-mj; heavyequipmentguide.ca via search | FACT[U] |
| R7-103 | Propeller claims 1–3 cm vertical accuracy and 97–99% volumetric accuracy for stockpile measurement. | https://www.propelleraero.com/workflows/inventory-volume-measurements-workflow/ | FACT |
| R7-104 | A coal-stockpile study found UAV-vs-TLS volume deviations of −0.87% to −1.50% with 6 GCPs. | journal.ugm.ac.id (JGST) via search | FACT[U] |
| R7-105 | TxDOT AQMP rated sources are sampled and tested at least twice a year. | https://www.txdot.gov/content/dam/docs/division/mtd/mpl/crsqc.pdf via search | FACT[U] |
| R7-106 | TxDOT's AQMP does not exempt sources from project-level QA testing. | TxDOT Tex-499-A via search | FACT[U] |
| R7-107 | ASTM C33 (C33-01) class 4S coarse aggregate limits: LA abrasion ≤50% and MgSO₄ soundness ≤18%. | iteh C33-01 sample via search | FACT[U] |
| R7-108 | ASTM C33 fine aggregate −75 µm limits are 3.0% (abrasion exposure) and 5.0% (other concrete). | iteh C33 samples via search | FACT[U] |
| R7-109 | ASTM C1293 concrete-prism expansion limit is 0.04% at one year for aggregate reactivity. | NCHRP 1083D / FHWA ASR materials via search | FACT[U] |
| R7-110 | AASHTO T380 miniature concrete prism ≤0.030% at 56 days indicates non-deleteriously reactive aggregate. | https://onlinepubs.trb.org/onlinepubs/nchrp/nchrp_rpt_1083D.pdf via search | FACT[U] |
| R7-111 | Strayos reports a 30% reduction in secondary breakage and 25% lower operating cost at one site. | quarrymagazine.com via search (vendor case) | FACT[U] |
| R7-112 | Tread's e-ticketing integrates with Command Alkon CONNEX, Sage Intacct and QuickBooks. | forconstructionpros.com via search | FACT[U] |
| R7-113 | HaulHub Technologies has raised ~$35M through a Series B per CB Insights. | cbinsights.com via search | FACT[U] |
| R7-114 | Syverson (2008) describes ready-mix as facing greater transport barriers than almost any other manufacturing industry. | https://www.aeaweb.org/articles?id=10.1257/jep.22.1.217 | FACT |
| R7-115 | Miller & Osborne (2014) find spatial price discrimination (freight absorption) in U.S. cement. | RAND J. Econ. 45(2):221–247 | FACT[U] |
| R7-116 | Ryan (2012) finds the 1990 CAA Amendments raised sunk entry costs in U.S. cement. | Econometrica 80(3):1019–1061 | FACT[U] |
| R7-117 | Salop-circle free-entry firm count is n* = √(t/F) with markup t/n. | Salop 1979, Bell J. Econ. 10(1) | FACT[U] |
| R7-118 | Erlang-C mean wait in M/M/c is W_q = P_W/(cμ − λ). | Standard queueing texts (Gross & Harris) | FACT[U] |
| R7-119 | A one-lane-mile 12-ft lane with 8-inch base holds ~2,270 short tons at 1.45 st/yd³. | DR1:57–63 | FACT[U] |
| R7-120 | Knife River internally consumed ~35% of its 2025 aggregates. | DR1:15; DR2:56 | FACT[U] |

**Row count: 120.** FACT 78 · FACT[U] 40 · DESIGN 2.

