# R2: FrankenMining Part III subsystems (§11–§24) and their FrankenAggregates analogues

Research survey R2 for FrankenAggregates, compiled 2026-11-28.

**Pins.**

| Repository | Pin | Notes |
|---|---|---|
| franken_mining | `f3134cb2` | Plan file identical to the working tree (diff exit 0). Code read only via `git show f3134cb2:…` because the working tree has uncommitted edits in `fmine-projection` and `fmine-verify`. |
| frankensim | `1db0c11699` | 2026-11-28 11:46 −0500 |
| franken_accounting | `455fd0fd` | |
| asupersync | `22b64e628` | |
| franken_forestry | — | Not a git repo; working tree 2026-11-28. |

**Anchor shorthands.**

| Shorthand | Meaning |
|---|---|
| `FMP:L` | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:L @ f3134cb2` |
| `fm:<path>:L` | `franken_mining/<path>:L @ f3134cb2` |
| `fs:` | frankensim @ 1db0c11699 |
| `fa:` | franken_accounting @ 455fd0fd |
| `as:` | asupersync @ 22b64e628 |
| `FR2:L` | `franken_forestry/planning/research/R2_mining_domain_subsystems_and_forestry_analogues.md:L` (working tree 2026-11-28) |
| `FFP:L` | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:L` (working tree 2026-11-28) |
| `DR1:L` | `deep-research-results-chatgpt.md` |
| `DR2:L` | `deep-research-results-chatgpt-jeprompt.md` |
| `LOC` | A static count by a scratch script over `git ls-tree f3134cb2`: all `.rs` lines, inline test modules included. `#[test]` counts attribute occurrences. |

**Labels.**
- FACT = verified at the anchor.
- FACT[U] = cited, not verified against the primary source.
- DESIGN = a proposal.
- HYPOTHESIS = testable, with the test named.
- TARGET = acceptance aim.
- OPEN = unresolved.

**Units.** "st" is the short ton (2,000 lb) and "t" the metric tonne; 1 st = 0.90718474 t. DR figures keep their source unit. "Mst" means million st.

**The starting-point file.** `FR2` is accurate where I compared it with FMP §11–§24: I found no contradictions. It has three limits:
1. It is section-anchored only.
2. It describes the *plan*, not the code. For example, it lists the solvers `bz`, `lag`, `milp` and `stoch` (FR2:389), but none exists as a module under `fm:crates/fmine-optimize/src` at f3134cb2 (file listing).
3. Its maths verdicts are forestry-specific. Kuz-Ram, Swebrec, PPV and Bond are "No" for forestry (FR2:1126), but they are first-class for aggregates.

Everything below was re-derived from FMP, the code at the pins and DR1/DR2.

---

## 1. Executive summary

1. **The epistemic core transfers unchanged, and the physics chain transfers better than it did to forestry.** These carry over:
   - claims with evidence colour, and NL-1 "never exceeds the weakest input" (FMP:662);
   - the four INV-002 hard-false flags (FMP:602);
   - typed refusals, register-before-resolve, bitemporal as-of queries, and EFFECT-*/OB-*.

   Aggregates is a hard-rock drill–blast–crush business. So Kuz-Ram, Swebrec, PPV, Bond, match factor and Pollaczek–Khinchine (PK) queueing apply directly (FMP:2721–2738, 3131, 2813, 3042). Forestry rejected the first four (FR2:1126). (FACT for the anchors; DESIGN for the verdict.)

2. **Replace "grade" with "product yield by specification".**
   - In mining a block is worth grade × recovery × price.
   - In aggregates a ton has no grade. It is worth the co-product slate it yields under a crusher and screen setting, times each product's delivered price net of freight in each market, subject to specification qualification.
   - Strata's `Support::Bench(BenchId)` and `Additivity` enum (FMP:1705–1733, 1714) are the right carriers. But most specification properties are `NonAdditive` or `Ordinal`: LA abrasion, soundness, Micro-Deval, ASR class and polish.
   - Yield vectors are mass-additive only *within* one crusher setting. (DESIGN)

3. **Joint production invalidates per-product margin rankings.**
   - DR1's mass balance is 1,000,000 st feed → 33% premium coarse, 22% intermediate, 21% manufactured sand, 19% base/screenings, 5% loss (DR1:111–118).
   - DR2:327 says "a crusher cannot usually produce only the SKU that is short".
   - Together these make the plant a joint-product LP, and mining's blend LP plus the Lane–LP dual-consistency proof obligation is the template (FMP:2370–2379, 2449–2470; PO-PUSH-15, FMP:2553).
   - The decision unit is the **slate setting**: crusher closed-side setting (CSS) × deck apertures × wash on/off. It is ranked by its **contribution per constrained hour net of co-product overflow**. (DESIGN)

4. **The plant-hour dual and a premium ton's marginal value both depend on the regime.** In my worked two-setting, four-product LP (§2.17; DESIGN numbers, exact arithmetic FACT), the same plant has:

   | Regime | Plant-hour dual | Marginal value of a premium ton (unit contribution $12/st) |
   |---|---:|---:|
   | Market-limited (311 h idle) | $0/h | $10.92/st |
   | Plant-hour + premium-market balancing | $1,763.6/h | $5.43/st |
   | Pure plant-limited | $2,850/h | $12.00/st |

   DR1:394's "product contribution per constrained hour" is an LP dual, not an accounting ratio.

5. **The plant crate is the largest code gap.** `fmine-plant` (39,765 LOC; 245 `#[test]`):
   - has only `UnitKind {Mill, Classifier, Separator, Mixer, Storage}` (fm:crates/fmine-plant/src/flowsheet.rs:63–69);
   - has no crusher or screen unit;
   - restricts conserved channels to 1–2-character element symbols (flowsheet.rs:787–792), so size fractions cannot be channels.

   It is PATTERN-ONLY, plus a lift of the Bond kernel (grinding.rs:59). `fmine-flow` is LIFT because its keys are any non-empty trimmed string (fm:crates/fmine-flow/src/balance.rs:495–497). (FACT)

6. **Touchstone reconciliation is the most valuable lift.** In aggregates it reconciles four sources: belt scale, scale-house ticket, drone/LiDAR volume, and bulk density with moisture. This is FMP's WLS R1 and state-space R2 (FMP:4002–4004), and also what DR1:124 and DR2:331 prescribe.
   - `fmine-recon` with `fmine-numerics::reconciliation` already implements:
     - WLS, χ² and gross-error power with quarterly minimum detectable bias (MDB);
     - identifiability refusal (REF-104);
     - a stockpile Kalman smoother (fm:crates/fmine-recon/CONTRACT.md:4).
   - Limits: ≤ 128 observations and ≤ 64 constraints (fm:crates/fmine-numerics/src/reconciliation.rs:28–29).
   - Mining leaks: a `[tonnes, metal]` state and a troy-ounce constant (fm:crates/fmine-recon/src/stockpile.rs:19–37).
   - Verdict: LIFT, with the state generalized. (FACT; DESIGN)

7. **The σ registry is the reconciliation model.**
   - Worked WLS case (DESIGN; arithmetic FACT):
     - inputs: production 100,000 st (σ 1,500), tickets 92,000 st (σ 92), survey Δinventory 6,000 st (σ 3,000);
     - reconciled: 99,600 / 92,002 / 7,599 st;
     - χ² = 0.355 on 1 dof.
   - The survey absorbs 80% of the 2,000 st correction and the tickets barely move. Understate the survey σ and the belt scale is blamed instead.
   - The G-CRUC-6 analogue (FMP:3300) must refuse a precision claim whenever one belt scale supplies both production and stock change.

8. **Eleven named aggregates subsystems have no mining analogue:**
   - delivered-price spatial competition, D_i (DR1:71–75);
   - dispatch and load-out queues;
   - scale-house ticketing;
   - quote/bid win–loss (DR2:317);
   - DOT qualification by source, product and process (DR1:49);
   - product balance;
   - yards and terminals (DR1:154–156);
   - vertical integration with transfer elimination (DR1:180);
   - recycled materials (DR1:212);
   - an antitrust fence (DR2:323);
   - seasonality and workable days.

   Mining's market is a price deck with hard-coded `Commodity {Au, Cu, Ag, Sn}` (fm:crates/fmine-econ/src/price_deck.rs:14–19). The aggregates market is spatial, local and gated by qualification. (FACT; DESIGN)

9. **Headframe's "twin of record, not control" doctrine transfers unchanged** (FMP:2661–2685; INV-002). It matters *more* in aggregates, because dispatch and scale-house systems sit next to revenue recognition: Vulcan invoices on shipment or delivery (DR2:98). FrankenAggregates reads dispatch and ticket feeds and emits prepared effects. It never routes a truck and never writes a ticket. (DESIGN)

10. **G-HALL-4 must change, not be copied.**
    - G-HALL-4 refuses an S-K 1300 render without cut-off grade and price (FMP:5563).
    - Martin Marietta's FY2021 10-K mentions cut-off grade only as "a relevant factor". It prices reserves at "the 2021 average selling price per ton for that product category in that geographic division" (FACT[U], sec.gov, accessed 2026-11-28).
    - The aggregates guard must instead require a **specification basis per product category** and a **price basis per product category and division**.
    - DR1's seven reserve layers (DR1:83–85) form the register. (DESIGN; OPEN on SEC staff practice)

11. **Most of mining's 17 crates are pattern-only.** At f3134cb2 they total 269,367 LOC and 1,425 `#[test]`.
    - **LIFT or CONSUME:** flow, recon (+ numerics::reconciliation), lp, `optimize::pitflow`, `econ::npv`, io modules, `gen::seal`, `metrics::logarithmic_mean`, and geostat (low priority).
    - **PATTERN-ONLY:** plant (except Bond), materials, capital, decide, public, projection, drill and qaqc.
    - Every crate is `publish = false`, and none depends on frankensim or FA. "Consume" therefore means copying files with provenance, as `fm:registries/lifts.toml` does. (FACT; DESIGN)

12. **Frankensim matdb holds nothing on rock.** A case-insensitive word search across all of frankensim @1db0c11699 for these terms returns **zero** files: granite, limestone, basalt, dolomite, quartzite, traprock and "crushed stone". FMP:1910 said the same at its older pin. FrankenAggregates must author the first aggregate-property bundles as an upstream matdb expansion, with method = measurand (§3.7).

    The wear-liner analogue is `fs-tribo` (89,735 LOC; `ArchardLaw` at fs:crates/fs-tribo/src/lib.rs:1980). (FACT; DESIGN)

13. **FA can carry tons, but it has no mass unit.**
    - `fa-money` `UnitKind` is `{Currency, Commodity, Share, Time, Count, Custom}` (fa:crates/fa-money/src/unit.rs:23–30).
    - Commodity is balanced and Custom is single-sided (unit.rs:39–40).
    - The default unit table has no tonne or short ton (unit.rs:183–240).
    - DESIGN: register one `ST` commodity unit per SKU, so quantity and value move together. Treat freight gross/net as a *presentation basis*, not a second ledger. Mining's rule "Never fork FA, never build a GL" holds (FMP:4407).

14. **The data traps are concrete and should become guards or known-answer tests:**
    - **One figure, two meanings.** DR2:15 calls Vulcan's $9.46/st the Q3 2026 aggregate "gross profit". DR2:226 calls $9.46 the 2023 *cash* gross profit.
    - **Ownership vintage.** DR1:23 says CRH completed its acquisition of Arcosa on 23 Oct 2026. DR2:80 lists Arcosa as a standalone platform.
    - **Circular statistics.** MSHA collects no metal/non-metal (M/NM) tonnage, and USGS imputes nonrespondents from MSHA hours (DR1:255–257). So USGS and MSHA are not independent evidence.
    - **NPV arithmetic.** DR1:343's depleting-quarry NPV "≈ $114m" reproduces ($114.07m) only if the stated "$10m development today" is omitted; including it gives $104.07m.
    - **Reserve bridge convention.** DR1:89's 255 → 178.5 Mst bridge uses additive deductions. Applied multiplicatively, the same percentages give 186.8 Mst (+4.6%).
    - **Rounding.** DR2:142's "$12.70/st" at 40 mi recomputes to $12.77/st.

    (FACT, recomputed.)

15. **The short-ton trap is already known to mining.** Lane cut-offs at Cortez reproduce only with ×0.90718 (FMP:2461). DR1 states USGS figures in metric tons (DR1:9) and company figures in short tons. DESIGN: a `TonUnit {Short, Metric}` that the type system requires on every quantity. An undeclared unit is refused (FQ-REF-112).

16. **Naming and prefix.**
    - DESIGN: prefix `fquarry-*`. crates.io search returned 0 results for both "fquarry" and "fagg" (accessed 2026-11-28).
    - `fagg-*` is free, but it reads close to a slur. Mining's lesson L10 "check names" (FFP:560) argues for avoiding it.
    - Subsystem names and their crate homes are in §3.1: 14 names for the mining subsystems (Outcrop … Bedrock, counting Compass I and II separately) and 12 for new ones (the eleven of item 8, plus Conveyor for interop).

17. **Scope is the binding risk, not modelling.**
    - Mining planned 59 crates and built 42 with M0 still open (FFP:7320).
    - Adopt forestry's ADR-SCOPE-01/02: modules first, and at most 12 main crates through M1 (FFP:7329–7336).
    - TARGET M0 wedge: Tally + Slate + Haulshed on one site's tickets, belt scales and surveys.
    - This loop's kernels are liftable today, and it aligns with DR2's top-ranked sequence "plant uptime → dispatch/queue → SKU demand/inventory" (DR2:373).

18. **Fines are the most economically sensitive quantity, and the worst measured.** Three facts combine:
    - image methods under-count fines (FMP:2724–2725);
    - Kuz-Ram under-predicts the fines tail, which Swebrec fixes (FMP:2723);
    - unsold fines carry negative value: DR1:333 shows a premium order worth $1.20m drops to $1.13m with $2/st fines handling, and to $0.92m at $8/st disposal.

    So the minus-#4 and minus-#200 yield per bench and setting needs its own error model and registered forecasts. (FACT; HYPOTHESIS: fines yield carries the largest forecast error of any yield component; test by scoring registered weekly yield forecasts against belt-cut samples over 12 weeks.)

---

## 2. Detailed findings

### 2.0 Shared machinery (transfers unchanged)

| Mining mechanism | Anchor | Aggregates use | Verdict |
|---|---|---|---|
| Claim, evidence class and colour; NL-1, a derived colour never exceeds the weakest input | FMP:662 | Tonnage, quality, price, qualification and haul claims | Unchanged |
| INV-002: `reserve_disclosure_claim`, `execution_authorized`, `geotechnical_signoff`, `regulatory_compliance_claim` are false in every envelope | FMP:602 | All four reused. `regulatory_compliance_claim` covers MSHA, NPDES/SWPPP, air permits and blasting | Unchanged. DESIGN: add a fifth flag, `source_qualification_claim` (§2.20.5) |
| Typed refusals FMINE-REF-1xx–5xx (101 no plug, 104 non-identifiable, 201 no claim in domain, 203 out of validity, 404 stale instrument) | FMP:4085; FR2:31, FR2:302 | FQ-REF-* in the same families | Unchanged |
| Register-before-resolve forecast ledger, proper scores, anytime-valid monitors | FMP Part II | SKU demand, quote P(win), dispatch cycle times, approval-loss risk, yield | Unchanged |
| EFFECT-* prepared effects, never actuated; OB-* obligations | FMP:2657 (real-time dispatch rejected by INV-002 / G-HEAD-1) | Dispatch suggestions, quotes, blast designs, crusher settings | Unchanged |
| Bitemporal "as known at" queries | FMP §12, §20 | Ticket voids and corrections, DOT status changes, permit amendments | Unchanged |
| Lifts with provenance headers and `lifts.toml` | fm:registries/lifts.toml:1–8 | Every file taken from mining or frankensim | Unchanged. Copy from the frankensim origin, never from mining's copies (FFP ADR-LIFT-01) |

### 2.1 Lodestar (§11) → **Outcrop**: prospecting and siting

**What mining has (FMP:1100–1481).**
- A thinned Cox process with existence λ and detection q.
- The rule "Cover enters detection (q) and economics, never existence (λ)" (FMP:1199).
- Absence classes A0–A4 (FMP:1151–1159).
- P(N ≥ 1) with the expectation taken outside (FMP:1225–1226), and a limiting ingredient (FMP:1235).
- VOI and search modes (FMP:1250–1279), and a CELF portfolio certificate (FMP:1281–1308).
- A hindcast refusal when there are "fewer than about 15" positives (FMP:1328); MNPI controls (FMP:1339–1362); KILL-LODE (FMP:1476–1481).
- North-Star scenarios NS-08 (hindcast honesty) and NS-09 (dry holes) (FMP:475–481).

**The aggregates question is different.** It covers greenfield siting, lateral land acquisition and "where is the next qualified source in this market".
- Existence of a carbonate or igneous body is rarely in doubt, because state geological maps show it.
- The binding uncertainties are:
  - whether the rock passes specification;
  - product yield and overburden ratio;
  - permit probability;
  - delivered-cost position.
- DR1:79 says scarcity migrates: in rural areas the deposit is scarce; at the metro fringe, zoning and truck access; in coastal cities, terminal land; on DOT jobs, qualification.

**Transfers unchanged.**
- The thinned-process structure.
- Absence classes as typed evidence.
- The small-count hindcast refusal.
- VOI ranking of the next test (core hole, petrography or test blast).
- NS-09's lesson that a negative result is evidence about detectability as well as existence.

**Must change.**
- **The thinning chain.** Existence λ × quality-pass q_spec (per product family) × accessibility a (zoning, setbacks, rights stack) × economic thinning e (delivered cost against incumbents).
- **The rule** (DESIGN, mirroring FMP:1199): "zoning, setbacks and permit status enter accessibility and economics, never existence or quality."
- **Absence classes, re-typed:**
  - A0: not tested.
  - A1: tested by a method insensitive to the failure mode; surface mapping cannot see clay seams or reactive chert.
  - A2: tested and failed specification.
  - A3: passed only for low-value uses (fill, riprap).
  - A4: historical, unrecorded; an old pit with no logs.
- **The limiting ingredient** becomes the limiting layer of the seven-layer stack (DR1:85).

**New.**
- Option value of unpermitted acreage: PV_option = p_approve·PV(success) + (1 − p_approve)·PV(failure) − sunk permitting cost (DR1:203).
- Permit timelines measured in years. Vulcan's Comal County air permit traces to 2017 and specifies an 800 tph crusher (DR1:97).
- MNPI is a weaker concern because most operators are private. Antitrust is stronger (§2.20.10).

**North Star (TARGET).**
- NS-Q08: "would we have flagged the sites later permitted, with what was known in 2015?"
- NS-Q09: "three failed LA-abrasion cores cut P(qualified coarse) from 0.40 to 0.15 *if* they sampled the ledge that would be quarried."

### 2.2 Corebox (§12) → **Sieve**: drilling and quality testing

**What mining has (FMP:1493–1643).**
- Records (FMP:1500–1513):
  - `AssayResult` with "**method = measurand** … Different methods measure different things" (FMP:1507);
  - GeometTest with Bond indices and abrasion index (FMP:1511);
  - ordinal GeotechLog (FMP:1512).
- Censoring guard G-CENS (FMP:1526).
- Gy fundamental sampling error (FMP:1540–1545) and CV_AVR (FMP:1555).
- Certified reference material (CRM) rules on a named SD basis (FMP:1571–1577).
- Dispersion-collapse and e-process monitors (FMP:1583–1588), and a failure cascade (FMP:1590).
- The measurement table (FMP:1615–1623). It already lists the belt weightometer with a drift e-process, and drone/LiDAR surveys with "registration accuracy; bulking factor; base-surface uncertainty" routed to Touchstone (FMP:1621).
- G-CORE-1/2 (FMP:1629–1630).

**Aggregates stage: exploration core and production QC.** DR1:47 lists the specification properties: gradation, particle shape, fines/plasticity, absorption, abrasion resistance, soundness, freeze–thaw durability and polishing/skid resistance. AASHTO T96 is named there; the remaining designations are FACT[U].

| Property | Test methods |
|---|---|
| Gradation | sieve analysis; −75 µm by washing |
| LA abrasion | AASHTO T96 / ASTM C131, C535 |
| Sulfate soundness | Na₂SO₄ vs MgSO₄; AASHTO T104 / ASTM C88 |
| Micro-Deval | AASHTO T327 / ASTM D6928 |
| Specific gravity and absorption | AASHTO T85 / T84 |
| ASR | ASTM C1260 accelerated mortar bar vs C1293 concrete prism; AASHTO T380 |
| ACR | — (DR1:45) |
| Polish | PSV/BPN |
| Other | flat-and-elongated, sand equivalent, plasticity index, deleterious content |

**Transfers unchanged.**
- **Method = measurand, with more force than in gold.** Two examples:
  - sodium- and magnesium-sulfate losses differ systematically for the same rock;
  - a 14-day mortar-bar result and a 1–2-year concrete-prism result answer different questions (FACT[U]).
- Censoring, e.g. "< 0.5% loss".
- CRM rules become reference-sample and proficiency round-robin rules.
- **Dispersion-collapse monitors** target copied or fabricated QC results. HYPOTHESIS: an e-process on duplicate variance against the method's published repeatability detects copied results. Test: plant copied duplicates in a synthetic lab stream and measure the detection delay.
- The failure cascade quarantines a lot's results.

**Must change.**
- **Three sample streams:**
  - producer QC;
  - agency verification and independent-assurance samples;
  - acceptance at delivery. Under TxDOT's Aggregate Quality Monitoring Program (AQMP), rated sources are sampled at least semiannually, and "delivered material can be rejected" (DR1:49).
- **Precision.** Use test-method repeatability and reproducibility (C670-style d2s; FACT[U]) instead of Gy for most tests.
- **Gy still governs coarse stockpile gradation sampling.** Minimum sample mass scales with top size cubed (FACT[U]).

**New.**
- Every test result is also a *qualification event* that can move a DOT rating (§2.20.5).
- ASR tests take up to 2 years, so register the forecast at sampling and score it on resolution.

**North Star (TARGET).** NS-Q-QC: "Lot #57 gradation passed. A verification sample is pending. Two technicians' duplicates sit outside d2s. Approval-risk card attached."

### 2.3 Strata (§13) → **Ledge**: bench quality and product-yield model

**What mining has (FMP:1645–2022).**
- The L0–L5 belief ledger (FMP:1687–1694).
- `Support` including `Bench(BenchId)` (FMP:1705–1733).
- `Additivity { Extensive, MassWeighted, VolumeWeighted, NonAdditive { blend }, Ordinal, Categorical }` (FMP:1714). "Naive averaging is refused" for non-additive variables (FMP:1768).
- Change of support (FMP:1746–1777).
- Conditional bias and regenerate-don't-store with common random numbers (GB-10/11/12).
- F1/F2 (FMP:1864–1868).
- The frankensim disposition table, including "no rock, ore, soil or tailings bundles" (FMP:1910).
- G-STRATA-1..11 (FMP:1987–1999) and gates G0–G5 (FMP:2015–2022).

**Aggregates stage.** DR1:91: "drilling density, core recovery, stratigraphic continuity, petrography, chemical testing and bench-by-bench quality matter because a reserve model is a commercial forecast". Ledges vary in several ways:
- clay seams, shale partings, chert and dolomitization in carbonates;
- weathering and fracture spacing with depth in granite.

Rock type changes both yield and eligibility. USGS 2025: limestone/dolomite 70%, granite 14%, traprock 6%, miscellaneous 6%, sandstone/quartzite 3% (DR1:45).

**Transfers unchanged.**
- The ledger, `Support::Bench` and `Additivity`.
- Refusal of naive averaging.
- Regenerate-don't-store.
- Conditional-bias checks.
- An F-factor analogue: model yield against Tally-reconciled yield, per bench and month.

**Must change: the attribute catalogue (DESIGN).**

| Attribute | Additivity | Note |
|---|---|---|
| In-situ density (st/bank yd³) | MassWeighted / VolumeWeighted | DR1:89 uses 2.55 st/yd³ |
| Clay / shale / deleterious fraction | MassWeighted | Drives the plant, base/fill or waste route |
| Gradation-yield vector y_j(s) | MassWeighted **conditional on setting s** | Store per (bench, s); never average across settings |
| LA abrasion, Micro-Deval and soundness loss | `NonAdditive{blend}` | A blend's loss is not the mass average; use a blend card or refuse |
| Absorption, Gsb | MassWeighted via water mass / NonAdditive | Additive only through a declared transform |
| ASR class, polish class | Ordinal / Categorical | DESIGN: `NonAdditive{blend: WorstOf}`, where the worst component governs |
| Bond impact Wi, abrasion index | Additive proxy only under a declared transform (FMP:1768–1773) | Liner wear, crushing energy |
| Fracture spacing, RQD | Ordinal (FMP:1846) | Feeds the Kuz-Ram rock factor A |

**New.**
- Yield is a *joint* function of rock and process. Ledge therefore exposes `y(bench, setting)` as a card that Slate queries, not as a block attribute.
- DR1:89's bridge is a deterministic version of this model; Ledge turns each deduction into a posterior.

**North Star (TARGET).** NS-Q18: next week's bench mix as a distribution of premium-coarse and minus-#200 yield, with last month's forecast scored beside it.

### 2.4 Highwall (§14) → **Highwall** (name kept): slopes and groundwater

**What mining has (FMP:2049–2213).**
- `geotechnical_signoff` never true (FMP:2053).
- "Water counted once" (FMP:2071–2074).
- Model currency, illustrated by the Carlin GQ7CN failure of 11 Feb 2024, about 1 Mt (FMP:2080–2083).
- Three-valued TARP triggers where Indeterminate escalates (FMP:2117–2128).
- Inverse velocity (FMP:2129) and J_u pore-pressure sensitivity (FMP:2144–2155).
- G-HIGH-1..5 (FMP:2171–2179), PO-HIGH-4 (FMP:2188) and GB-39 (FMP:2192–2213).

**Aggregates stage.**
- Quarry walls are lower than metal-pit walls but often close to property lines, roads and homes.
- Hazards: face rockfall, berm loss, and dewatering on deepening. DR1:91 notes that deepening adds pumping, haul and wall risk.
- Florida's Lake Belt limestone is mined below the water table (DR1:99).

**Transfers unchanged.**
- The doctrine:
  - FoS/PoF as claims;
  - three-valued TARP;
  - `geotechnical_signoff = false`;
  - model currency;
  - water counted once.
- A stale instrument is `not_observable`, never "stable" (FR2:302).

**Must change.**
- Fewer instruments and more examination records. U.S. surface M/NM sites fall under 30 CFR Part 56 (DR2:208).
- Groundwater becomes a permit and community constraint, covering neighbours' wells and discharge limits, as much as a stability input.

**New.** Dewatering cost and permit headroom per bench of deepening, fed into Faceline (DESIGN).

### 2.5 Pushback (§15) → **Faceline**: phase planning (deepening vs lateral)

**What mining has (FMP:2218–2640).**
- The three-gap PlanCertificate (FMP:2244–2274) and planning hierarchy (FMP:2282–2296).
- A solver table: MILP ≤ 10⁴ variables and ≤ 500 binaries (FMP:2314). UntrustedCandidate (FMP:2335–2343).
- "Haul distances are a function of the schedule" (FMP:2357).
- The blend LP (FMP:2370–2379) and Lane (FMP:2449–2470).
- AISC is never the objective (FMP:2472–2478).
- Expected-loss dig lines (FMP:2480–2497) and a compliance kernel (FMP:2499–2517).
- G-PUSH-1: "a safety constraint would be priced" → refuse (FMP:2523).
- PO-PUSH-14 metamorphic laws and PO-PUSH-15 Lane–LP (FMP:2552–2553).
- KILL-PUSH (FMP:2629–2640).

**Code.**
- `fmine-optimize` (18,349 LOC; 193 `#[test]`) has `pitflow` (pseudoflow; ClosureProblem), CPIT/PCPSP toposort with a fractional LP, and `cutoff/{blend,routing}`. It has no `bz`, `lag`, `milp` or `stoch` module.
- `fmine-lp` says "No QP, MILP or decomposition" (fm:crates/fmine-lp/CONTRACT.md:274).

**Aggregates stage: deepen the existing pit or expand laterally.**
- Deepening means more haul and pumping but no new land.
- Lateral expansion means rezoning, setbacks and overburden.
- Worked example (DR1:338): extraction goes from $9 to $11.50/st, with $25m development and 20 Mst recoverable. The incremental burden is 25/20 + 2.50 = **$3.75/st** before time value (recomputed, FACT).

**Transfers unchanged.**
- The three-gap certificate.
- Untrusted candidates.
- Haul as a function of schedule.
- Metamorphic laws (price ↑ ⇒ reserve ⊇; capacity ↑ ⇒ value non-decreasing).
- No pricing of safety.
- `pitflow` for the ultimate quarry limit, with block value = Σ_j y_j·μ_j − mining − processing.

**Must change.**
- There is no cut-off grade. The dig line becomes a **routing line**: plant feed, base/fill, or waste.
- The schedule is mostly market-limited. Vulcan has 16.56 bn st of reserves against 227.7 Mst of 2025 production (DR1:87), about 73 years (derived).
- PermitGates sit inside the phase graph.
- The reserve is "a real option on local growth" (DR2:381).

**New.**
- Blasting-vibration and setback constraints to neighbours as geometry.
- Concurrent reclamation as phase obligations.
- Post-mining land use as an option. Thornton became a 7.9-billion-gallon reservoir (DR1:208).

### 2.6 Headframe (§16) → **Muckpile**: drill–blast–load–haul twin

**What mining has (FMP:2651–3056).**
- "Twin of record, not control" (FMP:2661–2685).
- As-built records (FMP:2689–2695) and MWD (FMP:2712).
- Fragmentation and blasting:
  - Kuz-Ram and Swebrec as "cards with per-domain learned parameters", with the warning that "image methods under-count fines" (FMP:2721–2725);
  - blast movement and mixing (FMP:2728–2731);
  - PPV = k·(D/√W)^−β fitted per monitor, with USBM RI 8507 as a regulatory pack (FMP:2735–2738).
- Fleet and dispatch:
  - fleet-management system (FMS) ingest (FMP:2777–2782);
  - "a fleet can show 95.7% availability with 28.1% utilization" (FMP:2786; FACT[U] in plan);
  - match factor, finite-source queue and max-plus (FMP:2813–2815);
  - dispatch offline only (FMP:2819–2824).
- Reliability and maintenance:
  - Weibull/NHPP (FMP:2857–2865) and Archard wear (FMP:2867);
  - maintenance valued at the bottleneck dual (FMP:2877–2880);
  - vendor prediction scoring (FMP:2884–2892).
- G-HEAD-1..7 (FMP:2976–2984), GB-17 (FMP:3003) and GB-40 (FMP:3038–3056).

**Aggregates stage: a direct fit.**
- Haul trucks of 40–100 st feed a primary crusher. Luck Stone's Bull Run uses autonomous Cat 777s (DR1:249).
- DR2:287 rates blast optimization "High" at large hard-rock sites.
- DR2:343–347 sets the KPI as "total cost per saleable ton".
- DR1:130 ranks maintenance by expected lost contribution.

**Transfers unchanged.**
- Kuz-Ram, Swebrec and PPV cards.
- Time usage, match factor and queue bounds.
- Weibull/NHPP and Archard.
- Maintenance at the bottleneck dual.
- Vendor scoring.
- Offline dispatch.
- NS-17, which becomes "blast to crusher to saleable slate".

**Must change.**
- **Fragmentation's value is the slate shift.** Finer blasting can lift primary tph while raising screenings and minus-#200 fines, which can be unsaleable (DR1:333). The mine-to-mill card becomes a **mine-to-slate card** f(x50, b) → Δy_j(s), and the KPI is contribution per constrained hour, not tph.
- **PPV receptors are houses.** Limits come from state blasting rules and complaints (FACT[U]).

**New at the twin level: none.** Customer trucks beyond the gate live in Loadout and Haulshed.

### 2.7 Crucible (§17) → **Grizzly**: the plant as joint production

**What mining has (FMP:3064–3379).**
- Flowsheet units, including crushers, HPGR, cyclones and screens (FMP:3097–3111).
- PSD-carrying streams (FMP:3112–3118), and "one graph, three purposes" (FMP:3119–3122).
- Process cards:
  - Bond W = 10·Wi·(1/√P80 − 1/√F80), with the caveat that Wi depends on the closing screen (FMP:3131);
  - Plitt-type partition curves (FMP:3133);
  - validity boxes, where out-of-domain is highlighted and priced as a flip margin (FMP:3144–3146).
- RTD (FMP:3170–3180) and the P754 reconciliation framework (FMP:3206–3236).
- "Capacity is two numbers", nameplate and demonstrated (FMP:3233–3234).
- G-CRUC-6, a tautological tonnage MCF (FMP:3300).

**Code.**
- `fmine-plant` has five unit kinds (flowsheet.rs:63–69) and element-symbol channels (flowsheet.rs:787–792).
- It includes recovery cards (preg-rob, Cu speciation), RTD forward and inverse, Bond (grinding.rs:59) and custody.
- Its contract lists gaps: "process-model prediction … plant error-model calibration and full P754 reconciliation remain" (fm:crates/fmine-plant/CONTRACT.md:158–166).

**Aggregates stage.**
- The process chain (DR1:105): strip/dewater → drill → blast → load → haul → primary → secondary/tertiary → screen → recirculate oversize → wash/classify → stockpile → reclaim → scale/load-out.
- The plant "co-produces a slate" (DR1:120).
- "The bottleneck therefore changes with conditions" (DR1:122): the primary crusher; wet feed at the screens; summer scales and customer trucks; deepening-phase haul.
- **Debottlenecking the wrong unit (DR1:336).** A primary upgrade from 600 to 750 tph, with the screen fixed at 520 tph and the line running 500 tph, gains ≤ 20 tph. At 1,800 h that is about 36,000 st/yr (recomputed, FACT).

**Transfers unchanged.**
- One graph for balance, simulation and reconciliation.
- Validity-boxed cards.
- Nameplate vs demonstrated capacity.
- G-CRUC-6, applied when a belt scale feeds both production and stock change.
- RTD for wash circuits and surge piles.

**Must change.**
- **Units:** jaw, gyratory, cone, VSI and HSI crushers; multi-deck screens; grizzly feeders; log washers; sand screws; cyclones; thickeners and filter presses; belt scales; surge piles.
- **Streams:** carry ≥ 12 PSD classes and moisture as conserved channels. Use `fmine-flow` keys, not `fmine-plant` element symbols.
- **Models:** the Whiten crusher matrix, screen partition and efficiency curves, circulating load, VSI shape and fines cards, and the Bond *impact* crushing index instead of ball-mill Wi (§2.16).

**New: joint-production economics (Slate, §2.17).**
- A setting yields a vector of products, and unsold co-products accumulate.
- Fixed-cost allocation to co-products is arbitrary for decisions. DR1:132's first error is "allocating all fixed plant cost to a low-value coproduct and then refusing cash-positive sales".
- DESIGN G-SLATE-2: refuse a per-product full cost used as a decision threshold (FQ-REF-120).

### 2.8 Freeboard (§18) → **Sump**: water, ponds, fines and reclamation

**What mining has (FMP:3387–3703).**
- Never "safe" (G-FREE-1; FMP:3396).
- GISTM, 77 requirements (FMP:3428).
- RequirementSet and EsCommitment states (FMP:3465–3474).
- "Position unknown" for gates and valves (FMP:3493).
- Water-balance conservation (FMP:3543), and limits typed by basis and averaging time (FMP:3554).
- ARD (FMP:3567–3588) and three closure numbers (FMP:3607–3613).
- G-FREE-1..11 (FMP:3622–3634).

**Aggregates stage.**
- Wash water, settling ponds, fines disposal and recycle.
- EPA mineral-mining effluent guidelines cover construction sand and gravel; industrial stormwater falls under Sector J (DR2:206).
- Reclamation and bonds; post-mining use (DR1:208).

**Transfers unchanged.**
- Evidence states, in the "4 of 11 monitored" style of NS-13.
- "Never safe".
- Basis- and averaging-typed limits.
- Water-balance conservation.
- Three closure numbers: provision, bond and engineering estimate.

**Must change.**
- Ponds instead of GISTM-class TSFs.
- ARD only where pyritic shale is present (FACT[U]).

**New.**
- **Pond capacity is a plant constraint.** At washed-sand plants, "pond-limited" is a fourth Lane regime (§2.17).
- Fines are either a product (manufactured sand, mineral filler) or a waste with a pond dual. Which one is a Slate decision.

### 2.9 Muster (§19) → **Hardhat**: workforce and MSHA

**What mining has (FMP:3714–3920).**
- `fmine-workforce` (FMP:3724).
- `StatutoryAppointment`, which already lists "quarry manager" (FMP:3754).
- Critical-control verification (FMP:3819–3826).
- "Hard constraints never priced" (G-MUST-*, FMP:3876–3883).
- NS-19, roster risk (FMP:505).

**Aggregates stage.**
- MSHA M/NM rules under 30 CFR Part 56 (DR2:208); Part 46 training (FACT[U]).
- The respirable crystalline silica rule took effect 17 Jun 2024, with M/NM compliance from 8 Apr 2026 (DR1:95).
- Contractor truck drivers on site, and seasonal crews.

**Transfers unchanged.**
- StatutoryAppointment and CCV with evidence.
- Roster-gap probability per critical role per shift.
- Fatigue rules.
- Never priced.

**Must change.**
- A U.S. jurisdiction pack.
- Different critical controls: mobile-equipment interaction at load-out, conveyor guarding and lock-out, berms and highwall, drowning at ponds (FACT[U]).

**New: MSHA is also an industry data source, and a trap.**
- Form 7000-2 reports employment and hours, not M/NM tonnage (DR1:255).
- USGS estimates nonrespondents from MSHA hours (DR1:257).
- Tonnage inferred from hours is therefore `Derived` via an hours-to-tons card, never `Measured`.
- USGS and MSHA must not be combined as independent evidence (DESIGN G-HARD-3).

### 2.10 Touchstone (§20) → **Tally**: reconciliation

**What mining has (FMP:3944–4251).**
- The material-flow graph (FMP:3957–3966) and time alignment (FMP:3968–3973).
- Conservation of extensive quantities only (FMP:3977–3995).
- R0–R3 (FMP:4002–4004):
  - R1 is WLS, x̂ = x − ΣAᵀ(AΣAᵀ)⁻¹Ax, with posterior Σ − ΣAᵀ(AΣAᵀ)⁻¹AΣ and χ²;
  - R2 is a hierarchical state-space model with bias per node and period.
- The F-factor registry (FMP:4018–4040) and compensation detector (FMP:4042–4052).
- Bias posteriors, not multipliers (FMP:4074–4079).
- REF-104 when |corr| > 0.8 and the split is prior-dominated (FMP:4085).
- "Surveys reset tonnage, not grade" (FMP:4111), and a latent cone with a mixing model (FMP:4118–4121).
- GATE-TOUCH-02: 85–95% coverage over ≥ 200 replicates, with a kill outside 80–97% (FMP:4182).
- NS-10: "tonnage is admitted only when the three agree within tolerance. Otherwise its state is `conflicted`" (FMP:482–484).

**Code (FACT).**
- `fmine-recon` is 10,171 LOC with 17 `#[test]`, plus the known-answer suites `recon_known_answers.rs` and `stockpile_known_answers.rs` (CONTRACT.md:78–95).
- Coverage: R1 WLS, partial observability, gross-error power with quarterly MDB, bilinear tonnes × grade, hierarchical bias with SBC, identifiability and VOI, and a certificate (CONTRACT.md:4).
- Caps:
  - ≤ 128 variables/observations and ≤ 64 constraints (numerics reconciliation.rs:28–29);
  - ≤ 128 hierarchical bias parameters (bias.rs:32);
  - ≤ 48 stockpile periods (stockpile.rs:22).
- Mining leaks:
  - `MiningSourceKind` (bias.rs:78);
  - `GRAMS_PER_TROY_OZ` (stockpile.rs:19);
  - a state of `[dry_tonnes, contained_metal]` (stockpile.rs:24–37).
- Observation: `VolumetricSurvey` (H = [1, 0]) "updates tonnage uncertainty while preserving conditional grade uncertainty" (stockpile.rs:41–47).

**Aggregates stage: a four-source loop.**
- Belt-scale production.
- Scale-house tickets: legal-for-trade, lowest σ.
- Drone or LiDAR volume × bulk density. "Drone volume × assumed bulk density is not a weight observation", and "shrinkage is not a plug" (DR1:124).
- Moisture.

DR2:331 asks for physical inventory reconciled with belt-scale output and scale-ticket shipments, with unexplained variances flagged. DR2:288 rates the stockpile twin "High".

**Transfers unchanged.**
- WLS, χ², per-measurement tests and quarterly MDB.
- Bias posteriors per scale.
- REF-104.
- Survey resets tonnage only.
- NS-10 almost verbatim.
- No plug.

**Must change.**
- **State per product pile:** `[dry_st, water_st]`, or `[dry_st]` with a latent bulk density ρ_b per product.
- **Belt-scale bias against density bias.** With one survey a month, the two are probably not separately identifiable. HYPOTHESIS. Test: the observation-operator rank on a 12-month synthetic site using the lifted `analyze_identifiability`.
- **Size against the caps.** A 30-product site with belt, ticket and survey per period has about 90 observations, which fits one period. A multi-period joint run does not fit. HYPOTHESIS. Test: count observations on a real site schema before lifting.
- **Ticket gross errors are categorical:** wrong product code, an internal transfer coded as external, a void. DESIGN: a Scalehouse ticket audit runs before WLS.

**Worked example (DESIGN numbers; arithmetic FACT).** One product, one month; the constraint is P − S − ΔI = 0.

| Source | Raw (st) | σ (st) | Reconciled (st) |
|---|---:|---:|---:|
| Belt-scale production P | 100,000 | 1,500 | 99,600.3 |
| Scale-ticket shipments S | 92,000 | 92 | 92,001.5 |
| Survey ΔI | 6,000 | 3,000 | 7,598.8 |

- The residual r is 2,000 st, and AΣAᵀ = 11,258,464 st².
- χ² = 0.355 on 1 dof, p ≈ 0.55, so the closure is admitted.
- The survey takes 1,598.8 st of the 2,000 st (80%), and the tickets move 1.5 st.

The σ registry *is* the model. FMP:4053 notes that there is no published industry benchmark for F-factor tolerance bands, so σ values tend to become lore.

**New.**
- **Ticket → invoice → FA completeness.** DR1:342 puts revenue leakage at 0.2% of $100m billed, about $0.20m a year. Mining has no revenue-side analogue, because it makes few and large metal sales.
- **Terminals as Tally nodes** whose inbound tons replace extraction (DR1:367).

### 2.11 Bullion (§21) → **Quarrybook**: accounting

**What mining has (FMP:4260–4800).**
- FA facts pinned at 53c6e953 (FMP:4291–4303).
- The bridge:
  - idempotency-key grammar (FMP:4343) and posting-slot automaton (FMP:4350–4361);
  - evidence triple (FMP:4363) and FA-ACC asks (FMP:4382–4398);
  - "Never fork FA, never build a GL" (FMP:4407).
- Dimensions (FMP:4428–4437), a 17-part pack (FMP:4443–4461) and NRV (FMP:4463).
- The metric engine: one function per KPI with a rules_version, a sustaining-capex test (FMP:4487), CostDriverCard (FMP:4516) and LMDI.
- NS-01 (AISC waterfall) and NS-14 (auditor replay).

**Code.**
- `fmine-metrics` (33,610 LOC; 176 `#[test]`): the LMDI is fixed to the six-factor AISC identity (lmdi.rs:19–31); `logarithmic_mean` (lmdi.rs:128); a USD/oz closure refusal at 1e-9 (lmdi.rs:160).
- `fmine-public` (27,459 LOC) is a Barrick gold-AISC lane. PATTERN-ONLY.

**Aggregates stage.**
- **Freight is part of the product (DR1:19).** Vulcan's shipments are about 80% truck direct, about 15% via yards, and under 5% rail or water direct.
- **Price measures.**
  - Vulcan Q3 2026 freight-adjusted ASP was $22.84/st (DR2:15).
  - ΔASP = like-for-like + mix + geography + freight + acquisition (DR1:164–166).
  - Reported price rose about $0.82/st while freight-adjusted price rose 5% mix-adjusted (DR1:168).
  - MLM Q3 2026 headline ASP was −3.6%, organic +1.0%, organic mix-adjusted +2.7% (DR2:100).
- **Absorption.** "Producing ahead of sales absorbs fixed manufacturing costs into inventory" (DR1:192). Overproducing to lower the absorbed cost per ton is error 2 (DR1:132).
- **Returns** on four bases (DR1:194), plus cash gross profit per dollar of replacement-cost asset (DR2:271).
- **Sustaining spend.** Vulcan spent about $703m in 2025 replacing or improving PP&E (DR2:269).

**Transfers unchanged.**
- The FA bridge.
- Monthly summaries rather than per-ticket postings, following mining's granularity rule (FMP:4326–4335).
- Metric engine and rules_version.
- `logarithmic_mean`.
- Sustaining test.
- Auditor replay.

**Must change.**
- **The identity.** DESIGN: CGP per st shipped = Σ_j m_j·(p_j − f_j − c_j), with mix m_j, net price p_j, freight f_j and cash cost c_j. LMDI splits this into price, mix, freight, cost and volume.
- **Every per-ton KPI carries a `TonDenominator`** (DR1:365): extracted, feed, saleable produced, shipped external, internal use, or total consumed.
- **Internal use is eliminated before ASP.** CRH volumes include internal use (DR1:15), and Knife River uses about 35% internally (DR1:33).

**New.**
- `FreightBasis {Gross, Net, FreightAdjusted}`.
- Delivered-sale revenue recognition (DR2:98).
- Royalty bases from the rights stack (DR1:93).
- The inventory identity, with shrinkage as a reconciled latent (DR1:124).

### 2.12 Helm I (§22) → **Compass I**: DecisionCards

**What mining has (FMP:4800–4948).**
- A schema with do-nothing and buy-information alternatives, flips and EVSI, which can be Indeterminate (FMP:4824–4863).
- Robustness (FMP:4882) and retrospective review (FMP:4895).
- G-HELM-1: "A safety or hard constraint would be priced … Refuse; route to a human; no card" (FMP:4907).
- Built on `franken_decision`: `LossMatrix` at as:franken_decision/src/lib.rs:247 and `DecisionAuditEntry` at :731.
- Code: `fmine-decide` (16,169 LOC; 124 `#[test]`) has `DecisionCard` (lib.rs:244) and is USD-only (lib.rs:51–56). PATTERN-ONLY.

**Aggregates stage: cards and their worked numbers.**
- **Price increase with volume loss (DR1:334).** A +8% price with −10% volume takes EBITDA from $5.0m to $5.34m, computed as 0.9 × (21.60 − 9) − 6 = 5.34. If the volume loss strands a $0.8m shift, EBITDA is $4.54m.
- **Large temporary project (DR1:335).** Expected benefit is $1.62m, computed as 3.2 − (0.9 + 0.6 + 0.2 × 0.4) (recomputed, FACT).
- **Other cards:** a second shift, a CSS change, and buying outside stone for an affiliate asphalt plant.

**Transfers unchanged.** Schema, alternatives, flips, EVSI, retrospective review and G-HELM-1.

**Must change.** The inputs become Slate duals, Haulshed cards, Bidroom P(win) and Pedigree risk.

**New.** Decision locality. Face sequencing, service recovery, quality response, dispatch and maintenance priority "should remain local" (DR1:218). DESIGN: `CardScope {Site, Region, Network}`, with Site as the default.

### 2.13 Helm II (§23) → **Compass II**: capital program

**What mining has (FMP:4949–5353).**
- CapitalCandidate, StageGate and PermitGate with `statutory_clock`, `deemed_rule` and `reopen_thresholds`.
- CVaR on joint draws, and ScenarioIndex (FMP:5030–5046).
- Reference-class priors: Bertisen & Davis, 63 projects, +14% mean overrun, about half outside ±15% (FMP:5155; FACT[U]).
- The M-HELM-8 Goodhart alarm at 5% of programme E[NAV] (FMP:5210).
- GATE-CAP-02 (FMP:5281), NS-06 and NS-20.

**Code.**
- `fmine-capital` (28,647 LOC; 187 `#[test]`) enumerates exactly: ≤ 8 candidates, ≤ 256 states and ≤ 16 cash periods (lib.rs:38–40).
- KPI metrics are limited to `gold_aisc | copper_aisc | roce | geo` (fm:crates/fmine-capital/src/model/kpi.rs:37–44).
- Selection enumerates declared static subsets (CONTRACT.md:4). Its known gaps list no general optimizer (CONTRACT.md:828–840). PATTERN-ONLY.

**Aggregates stage.**
- **DR1:339 compares three routes:**

  | Route | Capex or price | Timing | EBITDA |
  |---|---|---|---|
  | Greenfield | $100m capex | 7-yr delay, 60% permit probability | $18m |
  | Acquisition | $220m | Immediate | $20m |
  | Terminal | $35m | 3-yr ramp | $7m |

- **Acquisition effective yield:** 10.5% vs an advertised 12.5% (DR1:341).
- **Multiples:** Stavola was bought for $1.2bn at 12.0× / 10.7× (DR2:196, 263).
- **Asset exchanges:** MLM–QUIKRETE (DR1:23).

**Transfers unchanged.** PermitGate, reference-class priors, CVaR, Goodhart alarm, ScenarioIndex and per-share framing.

**Must change.**
- **Reference classes for quarry plant projects.** None found (OPEN-AGG-8).
- **Antitrust clearance as a gate.** The divestiture outcome is a distribution: DOJ required divestitures in Vulcan/Florida Rock, Vulcan/Aggregates USA and MLM/Bluegrass (DR1:224; DR2:194).
- **The KPI list:** replacement-cost return, CGP per replacement dollar, and reserve life per qualified product.
- **Candidate scale.** Twenty to sixty candidates exceed exact enumeration, which needs a MILP that does not exist (fm:crates/fmine-lp/CONTRACT.md:274).

**New.** Yards and terminals as a "second virtual quarry gate" (DR2:132). MLM's yards went from 78 to 89 (DR2:130).

### 2.14 Hallmark (§24) → **Bedrock**: reserves (S-K 1300)

**What mining has (FMP:5356–5603).**
- Store once, render many (FMP:5360–5373).
- The S-K 1300 row: in force for fiscal years from 1 Jan 2021, and "cut-off grade and price must be disclosed" (FMP:5383).
- `StatementRow.point_of_reference`, `ModifyingFactorClaim::Tenure` and `CompetentPersonAct` (FMP:5391–5432).
- The "±15% at 90%" heuristic (FMP:5480), and "never a class label" (FMP:5490).
- `render::sk1300` (FMP:5523) and the statement waterfall (FMP:5532–5546).
- G-HALL-4 (FMP:5563) and GB-33 n_eff.

**Aggregates stage: majors' reserve figures.**

| Company | Reserves | Facilities | Reserve life |
|---|---|---|---|
| Vulcan | 16.6 bn st P&P | 425 facilities | — (DR1:29) |
| MLM | — | — | about 85 years average (DR2:77) |
| Knife River | 1.3 bn st | 208 sites | — (DR1:33) |
| CRH Americas | — | 736 quarries/pits | about 88 years (DR2:78) |

**MLM FY2021 10-K disclosure (FACT[U]; sec.gov, accessed 2026-11-28; read through a summarizing fetch).**
- Price basis: "the 2021 average selling price per ton for that product category in that geographic division".
- Quality: "routine quality control testing is performed to ensure the quality grade of aggregate continues to meet specifications".
- Cut-off grade appears only in "taking into account relevant factors such as cut-off grade".

**Transfers unchanged.** Store once/render many, point of reference, the QP act, tenure, the waterfall, "never a class label" and n_eff.

**Must change (DESIGN).**
- **G-BED-4 replaces G-HALL-4.** It refuses an S-K 1300 render unless three things are present:
  1. a specification basis per product category;
  2. a price basis per product category and division;
  3. a point of reference (in place vs saleable).
- **`ReserveLayer`** carries DR1:85's seven layers: `{OwnedOrLeased, GeologicalResource, Permitted, PhysicallyAccessible, EconomicFeed, SpecSaleable, MarketAbsorbable}`.
- **Known-answer test:** DR1:89's bridge, 255 → 178.5 Mst. The additive convention must be declared, because multiplicative gives 186.8 Mst.

**New.**
- Reserve life *per qualified product* (DR2:381–395).
- The rights stack (DR1:93): fee, mineral, surface, lease, permit, easement, rail siding, water, discharge and reclamation. It is a richer tenure claim.

### 2.15 Interop (`fmine-io`, `-projection`, `-drill`) → **Conveyor**

**Code.**
- `fmine-io` (31,059 LOC; 191 `#[test]`): std-only zip inflate, xlsx, LAS, DXF and quarantine. LAS refuses LAZ and caps input at 64 MiB and 2,000,000 points (las.rs:11–12, 27–29).
- `fmine-projection` is the only asupersync and fsqlite path.
- `fmine-drill` is a supersession store with `as_of`.

**Aggregates inputs.**
- Drone point clouds, usually LAZ and usually larger than 2M points.
- Ticket exports, dispatch/telematics feeds and PLC historians for belt scales.
- LIMS and ERP. CRH has about 15 ERPs and about 30 legacy applications (DR1:247).
- **Facility DB:** keyed by physical site with time-varying legal attributes. One `site_id` spans many MSHA IDs; confidence is graded A/B/C (DR1:283–306).

**Verdict.**
- LIFT xlsx, zip, dxf and quarantine.
- Write new code for LAZ and streaming.
- Stockpile volume = `fmine-geom::volcert`, a certified closed-mesh divergence-theorem volume (fm:crates/fmine-geom/src/lib.rs:15–16), plus a base-surface posterior.

### 2.16 Equations with validity domains

| # | Equation | Validity domain and failure mode | Label | Role |
|---|---|---|---|---|
| E1 | **Kuz-Ram** x50 [cm] = A·K^−0.8·Q^(1/6)·(115/RWS)^(19/30). A = rock factor; K = powder factor [kg/m³]; Q = charge per hole [kg]; RWS with ANFO = 100 | Bench blasting with ANFO-class explosives. Under-predicts fines. A is fitted per domain. Example: A = 7, K = 0.6, Q = 100, RWS = 100 gives x50 = 24.8 cm (computed, illustrative) | FACT[U] (FMP:2721) | Muckpile → Slate |
| E2 | **Swebrec** P(x) = 1/{1 + [ln(x_max/x)/ln(x_max/x50)]^b} | 0 < x < x_max. Better fines tail than Rosin–Rammler. Example: x_max = 100 cm, b = 2, x50 = 24.8 → P(12.4) = 0.309, P(49.6) = 0.798 (computed). Image measurement under-counts fines (FMP:2724–2725) | FACT[U] (FMP:2723) | Fines prediction |
| E3 | **PPV** = k·(D/√W)^−β | Site law with Bayesian fit per monitor. Valid only inside the fitted scaled-distance range; extrapolation refused | FACT[U] (FMP:2735) | Setbacks, charge per delay |
| E4 | **Bond** W = 10·Wi·(1/√P80 − 1/√F80) [kWh/t, µm] | Ball-mill Wi is calibrated for grinding. For crushing, use the impact crushing Wi. Wi depends on the closing screen (FMP:3131). Example: Wi = 14, F80 = 150 mm, P80 = 25 mm gives 0.52 kWh/t (computed), so energy is rarely binding in crushing | FACT[U] | Grizzly energy and liner cards |
| E5 | **Whiten crusher** p = (I − C)(I − B·C)⁻¹f. Classification C(d) = 0 for d < K1; 1 − ((K2 − d)/(K2 − K1))^K3 for K1 ≤ d ≤ K2; 1 for d > K2. K1, K2 are functions of CSS, feed size and throughput | Fitted per crusher model and liner state. Outside the fitted CSS range: refuse (FQ-REF-203) | FACT[U] (Whiten 1972; Napier-Munn et al. 1996) | Grizzly |
| E6 | **Screen efficiency** (Whiten form), fraction to undersize at x = d/d50: E(x) = (e^{αx} − 1)/(e^{αx} + e^α − 2), with E(1) = 0.5 | Below the deck-load capacity. Fails under moisture and clay blinding, a real wet-feed constraint (DR1:122). Capacity-factor (VSMA/Karra-type) models are the alternative | FACT[U] | Grizzly |
| E7 | **Circulating load**, closed crusher–screen circuit: CL = R/F = 1/(a·E) − 1, where a = crusher-product fraction passing the aperture and E = undersize efficiency. Example: a = 0.60, E = 0.90 → 85% (computed) | Assumes the crusher product PSD does not depend on the recycled feed. That is false in practice, so iterate E5 to a fixed point | DESIGN | Grizzly → Slate hours |
| E8 | **WLS** x̂ = x − ΣAᵀ(AΣAᵀ)⁻¹Ax; posterior Σ − ΣAᵀ(AΣAᵀ)⁻¹AΣ; χ² = rᵀ(AΣAᵀ)⁻¹r with dof = rank A | Linear constraints on extensive quantities only (FMP:3977). Gaussian errors with known Σ; run gross-error tests first. Caps: 128 / 64 | FACT[U] (FMP:4002) | Tally |
| E9 | **M/G/1 Pollaczek–Khinchine** W_q = ρs(1 + C_s²)/(2(1 − ρ)), ρ = λs < 1 | Poisson arrivals, steady state, one server. Fails at shift-start waves; then use Kingman's G/G/1, W_q ≈ s·ρ/(1 − ρ)·(C_a² + C_s²)/2, or DES. Example below | FACT (FMP:3042) | Scalehouse, Loadout |
| E10 | **Little's law** L = λW | Any stable system with consistent boundaries | FACT[U] | Yard dwell, queue length |
| E11 | **Finite-source (machine-repair) M/M/1//N** | A closed truck–loader loop with exponential times; an analytic bound only (FMP:2814) | FACT | Muckpile fleet |
| E12 | **Match factor** MF = (N_trucks × loader cycle)/(N_loaders × truck cycle) | Deterministic cycles. MF < 1 means the loader idles; MF > 1 means trucks queue (FMP:2813) | FACT | Muckpile |
| E13 | **Delivered cost** D_i = P_i + (C_truck·T_i + Tolls_i + Detention_i)/Payload_i + Terminal_i | Truck-delivered markets, with T_i as the full loaded and empty cycle on truck-legal routes. Distance circles are invalid (DR1:77) | FACT[U] (DR1:71–75) | Haulshed |
| E14 | **Quote expected contribution** = P(win) × (net price − marginal production cost − incremental logistics − opportunity cost of constrained capacity) × E[tons] | P(win) must be a registered, calibrated forecast. The opportunity-cost term is π_H × hours per st (E15) | FACT[U] (DR2:317); DESIGN for the π_H bridge | Bidroom |
| E15 | **Product-balance LP and adapted Lane** (§2.17) | Linear yields within a setting; the setting set is finite; demonstrated rather than nameplate rates | DESIGN | Slate |
| E16 | **LMDI** ΔV = Σ_k L(V_t, V_0)·ln(x_k,t/x_k,0), with L(x, y) = (x − y)/(ln x − ln y) | Strictly positive factors. Zeros need the limiting treatment (FACT[U], Ang 2005) | FACT (lmdi.rs:128) | Quarrybook waterfall |
| E17 | **PV_option** = p·PV(success) + (1 − p)·PV(failure) − sunk | p comes from a PermitGate posterior, not a point estimate | FACT[U] (DR1:203) | Outcrop, Compass II |
| E18 | **Reserve bridge** G·(1 − Σ shares): 255 → 178.5 Mst | Only when all shares are defined on gross. Multiplicative gives 186.8 Mst | FACT (recomputed DR1:89) | Bedrock |
| E19 | **Expected lost contribution** = P(failure) × constrained st lost × contribution per st | Requires the constraint dual, not average contribution. DR2:309: 5 d × 8,000 st/d at $10/st ≈ $400k | FACT[U] (DR1:130) | Muckpile, Grizzly maintenance |
| E20 | **Inventory identity** I_end = I_begin + production − external − internal − shrink | Shrink is a reconciled latent, not a plug (FQ-REF-101) | FACT[U] (DR1:124) | Tally |
| E21 | **n_eff** = N/(1 + (N − 1)ρ̄) | Equicorrelated samples (GB-33) | FACT | Sieve, Bedrock spacing claims |
| E22 | **Hotelling charge** per reserve st ≈ e^{−δT} × marginal end-of-life contribution | Applies when the reserve is the binding life constraint. δ = 10%: T = 10 yr → 0.368; 30 → 0.050; 80 → 0.0003 (computed) | DESIGN | Faceline routing, §2.17 |

**Scale-house example for E9 (DESIGN numbers; arithmetic FACT).** Service time s = 1.5 min and C_s² = 0.25.

| Arrivals | ρ | W_q |
|---|---:|---:|
| 30 trucks/h | 0.75 | 2.81 min |
| 36 trucks/h | 0.90 | 8.44 min |

- The extra 5.63 min × $2/min ($120/h) is $11.25 per load, about $0.45/st at 25 st.
- DR1:138–142's rule, "$0.80/st per 10 minutes at $120/h and 25 st", is the same arithmetic.
- Savings count only if they convert into paid hours or extra cycles (DR1:144).

### 2.17 Lane-style limiting-constraint analysis for product balance

**Mining's version (FMP:2449–2470).**
- Mine-limited cut-off: g_m = h/((p − k)y).
- Mill-limited cut-off: g_h = (h + (f + F)/H)/((p − k)y), with F = δV.
- Market-limited cut-off: g_k = h/((p − k − (f + F)/K)y).
- Balancing cut-offs; and PO-PUSH-15, "the mill-hour dual equals (f+F)/H" (FMP:2553).

**The aggregates translation (DESIGN).** There is no grade. The plant chooses *settings* s with:
- demonstrated rate r_s (st feed/h);
- yield vector y_{s,j}, where Σ_j y_{s,j} + loss = 1.

The other quantities:
- products j with contribution c_j = p_j − f_j − v_j (price net of freight and load-out);
- feed cost m (st feed);
- overflow cost d_j for unsold product (holding or disposal);
- capacities: plant hours H, extraction M, markets K_j and pond W.

The LP:

```
max  Σ_j c_j·x_j − Σ_s m·r_s·t_s − Σ_j d_j·w_j
s.t. Σ_s t_s ≤ H                                [π_H  plant-hour dual = contribution per constrained hour]
     Σ_s r_s·t_s ≤ M                            [π_M  extraction dual]
     x_j + w_j = Σ_s r_s·y_{s,j}·t_s   ∀j       [μ_j  plant-gate value of product j; may be −d_j]
     x_j ≤ K_j                         ∀j       [κ_j  market dual]
     Σ_{j∈fines} w_j ≤ W                         [π_W  pond dual]
     t, x, w ≥ 0
```

In the multi-period form, inventory and seasonality from Almanac add `I_{j,t}`.

**The regimes, in Lane's terms:**

| Regime | Binding constraints | Rule |
|---|---|---|
| Extraction-limited | π_M > 0 | Choose s to maximize Σ_j μ_j·y_{s,j} − m per st of feed |
| Plant-limited | π_H > 0 | Maximize r_s(Σ_j μ_j·y_{s,j} − m), i.e. contribution per constrained hour |
| Market-limited | some κ_j > 0 | Unconstrained co-products fall to their overflow value. Run slates that shift yield toward the scarce product even at lower tph |
| Pond-limited | π_W > 0 | Charge π_W per st of unsold fines |
| Balancing | two constraints bind | The basis mixes two settings; the analogue of Lane's balancing cut-off |

**Lane's F term.** F = δV for the life-limiting capacity. For a reserve that far outlasts the discount horizon, the time cost of an hour equals the hour's normal contribution, so it is already in π_H. The reserve-scarcity charge (E22) matters only for short-life reserves. Selling premium-capable rock as fill at a 10-year metro quarry forgoes about 37% of the future premium contribution; at an 80-year quarry it forgoes about 0.03%.

- DESIGN PO-SLATE-1: in a one-setting, one-product toy with endogenous life, the LP plant-hour dual equals (f + F)/H. This is the PO-PUSH-15 analogue.
- DESIGN PO-SLATE-2: routing a ledge to fill is accepted only if its plant-route value r_b·(v_b − v_b^fill) falls below π_H plus the Hotelling charge.

**Worked known answer (DESIGN numbers; exact arithmetic FACT, closed form checked by grid search).**

Two settings:
- s1, "coarse": 500 st/h; yields premium 0.40, intermediate 0.20, sand 0.15, base 0.20, loss 0.05.
- s2, "VSI on": 420 st/h; yields 0.28, 0.22, 0.30, 0.15, loss 0.05.

Parameters:
- contribution c = (12, 8, 10, 4) $/st;
- feed cost m = $3/st;
- overflow d = (0.5, 0.5, 2.0, 1.0) $/st;
- H = 2,000 h.

Without market limits, s1 is worth $5.70/st feed = $2,850/h and s2 is worth $5.72/st feed = $2,402/h. Per ton they are equal; per hour s1 wins.

| Case | Market caps K (kst: prem, int, sand, base) | Optimum (h on s1 / s2) | Value | π_H | κ_premium | κ_sand | Regime |
|---|---|---|---:|---:|---:|---:|---|
| A | 300 / 250 / 150 / 300 | 1,230.8 / 457.9 (311 h idle) | $4.608m | **$0/h** | $10.92/st | $8.87/st | Market-limited balancing (premium + sand) |
| B | 300 / 250 / 300 / 300 | 786.4 / 1,213.6 | $5.157m | **$1,763.6/h** | **$5.43/st** | 0 | Plant + premium-market balancing |
| C | unlimited | 2,000 / 0 | $5.700m | **$2,850/h** | 0 (μ = $12) | 0 | Plant-limited |

Reading the table:
- **A crusher upgrade is worth nothing in case A.** The plant-hour dual is zero, the DR1:336 trap in dual form.
- **A premium st is worth $5.43, not $12, in case B.** Making it pulls plant hours from s2's sand-rich slate.
- **An accounting margin ranking mis-ranks orders in both A and B.**
- GATE-SLATE-01 (DESIGN) should reproduce these duals exactly in rational arithmetic, with a certified dual bound from the lifted PDLP and an exact check from the rational simplex.

### 2.18 Crate inventory at f3134cb2 (LOC and test counts FACT; verdict DESIGN)

| Crate | .rs files | LOC | Test-file LOC | `#[test]` | Implemented (anchor) | Mining leaks / blockers | Verdict |
|---|---:|---:|---:|---:|---|---|---|
| fmine-flow | 8 | 4,748 | 539 | 15 | FlowGraph (graph.rs:156, std-only); `verify_period_balance` (balance.rs:271); `conservation_commit_law` (balance.rs:1047) | `ffactors`, `verbatim_table` (gold); CONTRACT.md:49 stale (FACT[U]) | **LIFT** (keys are free strings, balance.rs:495–497) |
| fmine-recon | 12 | 10,171 | 2,405 | 17 (+ known-answer suites) | WLS (linear.rs:560, 790, 891); gross error (gross_error.rs:272, 420); identifiability and VOI (identifiability.rs:500, 929); stockpile smoother (stockpile.rs:484) | `MiningSourceKind`; troy ounce; `[t, metal]` state; caps 128/64/48 | **LIFT** (generalize state and source kinds) |
| fmine-plant | 68 | 39,765 | 11,523 | 245 | Flowsheet accounting and reconciliation (flowsheet.rs:994; reconciliation.rs:634); RTD; recovery cards; `BondModel` (grinding.rs:59) | Five unit kinds; element-symbol channels (flowsheet.rs:787–792); no crusher, screen or PSD | **PATTERN-ONLY**, plus a LIFT of the Bond kernel |
| fmine-materials | 3 | 1,006 | 0 | 2 | Sealed corpus in `frankensim.matdb-manifest.v1` (corpus.rs:21); UCS(Is50)/BWi/CuAS cards; ValidityBox | Classes are liners, reagents, TSF zones and explosives; does not link frankensim | **PATTERN-ONLY** (the schema pattern is valuable) |
| fmine-geostat | 8 | 3,196 | 970 | 18 | Variograms only; "No kriging" (CONTRACT.md:62) | — | LIFT, low priority |
| fmine-optimize | 32 | 18,349 | 3,522 | 193 | `pitflow` (pitflow.rs:52, 214, 279); `certify_ultimate_pit` (plan_cert.rs:254); CPIT/PCPSP | Cut-off and blend are metal-specific | **LIFT pitflow** |
| fmine-lp | 10 | 5,233 | 1,577 | 37 | PDLP with certified dual bound and Farkas ray; MPS I/O (pdlp.rs:84, 297; bound.rs:368; mps.rs:404, 569) | No QP/MILP (CONTRACT.md:274); default ε = 1e-4; netlib and MineLib tests ignored in CI | **CONSUME** (copy with provenance) |
| fmine-econ | 6 | 6,010 | 0 | 21 | npv.rs (`npv_interval` 335; `solve_irr_bracketed` 626) | `Commodity {Au, Cu, Ag, Sn}` (price_deck.rs:14–19) | LIFT npv.rs only |
| fmine-capital | 47 | 28,647 | 11,118 | 187 | Enumeration ≤ 8 candidates / 256 states (lib.rs:38–39); `permit::review`; recourse | gold_aisc/copper_aisc KPIs (kpi.rs:37–44); no MILP | **PATTERN-ONLY** |
| fmine-decide | 31 | 16,169 | 2,704 | 124 | DecisionCard (lib.rs:244); `card::evaluate` | USD-only (lib.rs:51–56); mining claims | PATTERN-ONLY |
| fmine-public | 39 | 27,459 | 10 | 10 (real tests in xtask/tests/public_*.rs) | Barrick public lane | Gold AISC | PATTERN-ONLY |
| fmine-projection | 8 | 5,250 | 2,593 | 24 | Projector, HighWaterMark; the only asupersync + fsqlite path | Working tree has uncommitted edits | PATTERN-ONLY |
| fmine-io | 44 | 31,059 | 5,755 | 191 | zip_inflate, xlsx, LAS, DXF, quarantine | LAZ refused; 2M-point cap (las.rs:12, 29) | **LIFT modules** |
| fmine-gen | 22 | 15,958 | 893 | 75 | `SealKey`/`SealedTruth::open` (seal.rs:50, 123); `ScoringHarness`; world conditions | Barred from production (CONTRACT.md:31) | LIFT seal.rs + pattern |
| fmine-drill | 24 | 13,379 | 6,434 | 61 | Supersession store with `as_of`; LabBook | Assay-centric | PATTERN-ONLY |
| fmine-qaqc | 16 | 9,358 | 2,835 | 29 | `evaluate_crm_batch`, Gy FSE, censored ROS, CRM sequential monitor | Assay-centric | PATTERN-ONLY (Gy and ROS liftable later) |
| fmine-metrics | 61 | 33,610 | 4,701 | 176 | LMDI and waterfall; `logarithmic_mean` (lmdi.rs:128) | Six-factor AISC identity (lmdi.rs:19–31) | LIFT `logarithmic_mean` |
| **Total (17)** | 439 | **269,367** | | **1,425** | | | |

Anchors in the "Implemented" column come from a read-only subagent survey at f3134cb2. I re-checked these myself: flowsheet.rs:63 and 787–792, grinding.rs:59, balance.rs:495–497, linear.rs:560, stockpile.rs:19–47, bias.rs:32 and 78, price_deck.rs:14–19, capital lib.rs:38–40, kpi.rs:37–44, decide lib.rs:51–56, seal.rs:50 and 123, las.rs:11–29, lmdi.rs:19–31 and 128, geom lib.rs:15–16, corpus.rs:21, lp CONTRACT.md:274 and geostat CONTRACT.md:62. Treat the other line anchors in the table as FACT[U].

**Workspace facts.**
- edition 2024; rust-version 1.100 (Cargo.toml:55).
- `unsafe_code = "forbid"` (Cargo.toml:62); `unwrap_used = "deny"` (Cargo.toml:70).
- `asupersync_pin = "=0.6.2"` (Cargo.toml:77), against asupersync 0.7.0 at 22b64e628 (as:Cargo.toml:24).
- `license = "MIT"` (Cargo.toml:56), but LICENSE:1 reads "MIT License (with OpenAI/Anthropic Rider)".
- Rider acceptability is RISK-17 (lifts.toml:5–6).
- The only external crates are lz4_flex and fsqlite (FACT[U] via survey).
- The plan's "no external crate built" claims are the subject of FFP §6 L5.

**Frankensim crates worth tracking (LOC at 1db0c11699, FACT):** fs-sparse 14,316 (origin of mining's sparse lift); fs-eproc 6,729 (e-processes); fs-voi 2,748; fs-robust 1,038 (`weakest_color`); fs-tropical 1,018 (max-plus); fs-rand 12,053 (Philox); fs-asbuilt 16,392; fs-tribo 89,735 (Archard); fs-matdb 38 tracked files. FFP ADR-LIFT-03 notes that fs-evidence drags in fs-qty, so treat it as an analogue rather than a lift.

### 2.19 North-Star translation (mining NS-01..20, FMP:451–512 → aggregates; TARGET)

| Mining | Aggregates North Star |
|---|---|
| NS-01 AISC waterfall | NS-Q01 **CGP/st waterfall**: price, mix, freight, cost, volume, acquisition. Each bar has its denominator and freight basis, with no residual plug |
| NS-02 Reserve-replacement bridge | NS-Q02 **Seven-layer reserve bridge** per qualified product, from one roll-forward |
| NS-03 / NS-10 Reconciliation, stockpile truth | NS-Q03 **Month-end in hours.** Belt, ticket and survey are admitted only within tolerance, otherwise `conflicted`. Gross error localized, e.g. "belt scale 3 reads +2.1% since the 14 Oct belt change" |
| NS-04 Guidance | NS-Q04 **Shipment and price guidance** scored against the track record |
| NS-05 QP support | NS-Q05 **Reserve QP pack**: spacing, test history, spec pass rates, reconciliation |
| NS-06 / NS-20 Expansion card, capital program | NS-Q06 **Expand / acquire / greenfield / terminal** on shared scenarios, with PermitGate and antitrust gate distributions |
| NS-09 Dry holes | NS-Q09 **Failed cores as detectability-aware evidence** |
| NS-13 TSF evidence state | NS-Q13 **Pond and discharge evidence state**, never "compliant" |
| NS-15 Agent query | NS-Q15 "**#57 stone shipped last week**": a certified figure, or `FQ-REF-201 belt scale 2 offline 3 days` |
| NS-16 Plan with gaps | NS-Q16 **Phase plan** with its dual bound and calibration note |
| NS-17 Blast to mill | NS-Q17 **Blast to slate**: shot, as-drilled record, fragmentation, slate and contribution per hour in one lineage |
| NS-18 Feed forecast | NS-Q18 **Weekly yield forecast** by product, scored |
| NS-19 Roster risk | NS-Q19 **Load-out and plant crew risk per shift** under MSHA |
| — (new) | NS-Q21 **Quote card**: P(win), expected contribution with π_H, margin to the next-best qualified source |
| — (new) | NS-Q22 **Approval risk**: P(DOT rating loss in 12 months) per source and product, with the QC evidence |
| — (new) | NS-Q23 **Internal vs external**: the Captive rule per order (DR1:180), with consolidated value |
| — (new) | NS-Q24 **Scale-house queue**: predicted vs observed wait, and $/st at stake |

### 2.20 New subsystems with no mining analogue

**2.20.1 Haulshed: delivered-price spatial competition.**
- Model: D_i (E13) on truck-legal routes, because distance circles are invalid (DR1:77).
- Worked example (DR1:332, recomputed, FACT): at $120/h and 25 st, quarry A ($18 gate, 1.40 h cycle) delivers at $24.72/st. Quarry B ($16 gate, 2.00 h cycle) delivers at $25.60/st.
- DR2 haul model (DR2:142): $20 FOB, 24 st, $110/h, 35 mph, 15 + 15 min. It gives $4.91, $7.53 and $12.77/st at 10, 20 and 40 mi; DR2 prints $4.90, $7.50 and ~$12.70.
- Rule of thumb: $0.15–0.25 per ton-mile (DR2:144).
- Price is set against the next-best approved source (DR2:102). Elasticity is local, from $1/st switching to a large premium on an urgent bridge job (DR1:170).
- DESIGN: `HaulshedCard {source, product, node, cycle_time_dist, D_dist, next_best_qualified_source, margin_to_next_best}`. A source's haulshed is the set of demand nodes where its D is lowest among **qualified** sources.

**2.20.2 Loadout: dispatch and load-out queues.**
- Count productive cycles (DR1:136). Dispatch choices are quarry, terminal, truck and time (DR2:335).
- Pilot success: ≥ 8% fewer producer-paid truck-hours per ton, and ≥ 2× benefit over software cost (DR1:251).
- DR1:342's pilot nets $0.48m/yr, with a 2.5-year payback (0.88 + 0.20 − 0.60 = 0.48; 1.20/0.48 = 2.5; recomputed).
- Headframe's offline-only doctrine applies.

**2.20.3 Scalehouse: ticketing.**
- DESIGN: `ScaleTicket {ticket_id, scale_id, scale_cert_ref, gross, tare, net_st, product_id, truck_id, customer_id, job_id, price_basis, freight_basis, internal_flag, dot_lot_ref, issued_at}`.
- `TicketCorrection` supersedes a ticket bitemporally.
- A legal-for-trade scale needs NTEP-type certification and calibration provenance (FACT[U]).
- Feeds Tally, Quarrybook, Pedigree and Captive.

**2.20.4 Bidroom: quotes and bids.**
- E14 with π_H from Slate.
- Inputs: customer, project, specification, distance, competitor-source distance, season, capacity and inventory (DR2:319).
- POs carry no firm quantities (DR2:98), so E[tons] is a forecast.
- P(win) is registered and scored, with Brier/log scores and calibration by segment.

**2.20.5 Pedigree: DOT source qualification.**
- Qualification attaches to source, product and process (DR1:49).
- DOJ's southern West Virginia market had three DOT-qualified sources (DR1:17).
- Source approval is a switching cost (DR2:118), and quality excursions put it at risk (DR2:361).
- DESIGN: `SourceQualification {agency, source_id, spec_ref, process_ref, status, valid_from, valid_to, evidence_tests[], next_sampling_due}`, bitemporal, plus an approval-loss forecast.
- DESIGN: a fifth hard-false flag, `source_qualification_claim`. The system reports the agency's published status with its as-of date. It never asserts that the status holds.

**2.20.6 Slate: product balance.** §2.17.
- `SlateCard {setting_id, feed_mix, tph_demonstrated, yield_vector, validity_box}`.
- `ProductBalanceCertificate {primal, certified_dual_bound, duals: {π_H, π_M, π_W, κ_j}, regime: LaneRegime}`.

**2.20.7 Railhead: yards and terminals.**
- The landed-cost stack (DR1:154).
- A terminal with $3m fixed cost needs 750,000 st/yr to absorb $4/st (DR1:156).
- Rail at $30.40/st beats remote truck at $35/st but loses to a local quarry at $28/st (DR1:337).
- STB waybill data are a stratified, masked sample (DR1:150, 259).

**2.20.8 Captive: vertical integration.**
- The rule (DR1:180), with the affiliate example worth +$3/st (DR1:340; 14 − 11).
- "A transfer price is irrelevant to consolidated value" (DR1:340).
- Channel conflict and antitrust risk (DR1:184).
- Eliminates intercompany flows in the network LP (DR1:369) and in FA consolidation (OPEN-AGG-6).

**2.20.9 Rubble: recycled materials.**
- Recycled concrete aggregate (RCA) has higher absorption, lower specific gravity and different abrasion behaviour (DR1:212). It suits base and some specification uses (DR2:385).
- A mobile crusher can enter a market in months (DR1:210).
- Rubble is a feedstock-limited source in Haulshed and a product family in Pedigree.

**2.20.10 Fence: the antitrust guard.**
- Software must use the company's own data and must not facilitate exchange of competitor information (DR2:323).
- Local concentration can be high even when national concentration is low (DR2:214).
- DESIGN G-FENCE-1: refuse to ingest non-public competitor price or capacity data. Refuse to pool models across independent producers. Refuse any coordinated-pricing output.
- Public competitor-source *location and qualification* is allowed.

**2.20.11 Almanac: seasonality and workable days.**
- Demand drivers include weather (DR2:68), and the demand lag runs from site preparation to paving (DR1:65). The summer scale queue is a recurring bottleneck (DR1:122).
- "Average annual capacity obscures peak constraint" (DR1:335).
- DESIGN: a stochastic `WorkableDayCalendar` per region, covering freeze, rain, DOT paving season and asphalt plant shutdowns. It feeds Slate's inventory build and Bidroom's peak capacity.

---

## 3. Implications for FrankenAggregates (DESIGN)

### 3.1 Naming scheme

The name style follows mining: one concrete trade word per subsystem. The prefix is `fquarry-*`.

| Subsystem | Mining analogue | Value-chain stage | M0–M1 home (`crate::module`) | Later crate |
|---|---|---|---|---|
| **Outcrop** | Lodestar §11 | Prospecting, siting, land | `fquarry-market::outcrop` | `fquarry-outcrop` (M4) |
| **Sieve** | Corebox §12 | Drilling and quality testing | `fquarry-claim::measurand` + `fquarry-tally::sieve` | `fquarry-sieve` (M2) |
| **Ledge** | Strata §13 | Bench quality and yield | `fquarry-plant::ledge` | `fquarry-ledge` (M2) |
| **Highwall** | Highwall §14 | Slopes, groundwater | — | `fquarry-highwall` (M3) |
| **Faceline** | Pushback §15 | Phase planning | — | `fquarry-faceline` (M3) |
| **Muckpile** | Headframe §16 | Drill–blast–load–haul twin | `fquarry-plant::muckpile` (cards only) | `fquarry-muckpile` (M2) |
| **Grizzly** | Crucible §17 | Plant flowsheet, cards | `fquarry-plant::grizzly` | — |
| **Slate** | (Pushback blend LP + Lane) | Product balance | `fquarry-plant::slate` | `fquarry-slate` (M2) |
| **Sump** | Freeboard §18 | Water, ponds, fines, reclamation | — | `fquarry-sump` (M3) |
| **Hardhat** | Muster §19 | Workforce, MSHA | — | `fquarry-hardhat` (M3) |
| **Tally** | Touchstone §20 | Reconciliation | `fquarry-tally::{recon, stockpile}` | — |
| **Scalehouse** | — | Ticketing | `fquarry-tally::ticket` | `fquarry-scalehouse` (M2) |
| **Railhead** | — | Yards and terminals | `fquarry-tally::node` + `fquarry-market::landed` | — |
| **Quarrybook** | Bullion §21 | Accounting, FA bridge, metrics | `fquarry-tally::metrics` | `fquarry-book` (M4) |
| **Compass I** | Helm I §22 | DecisionCards | `fquarry-market::card` | `fquarry-compass` (M3) |
| **Compass II** | Helm II §23 | Capital program | — | `fquarry-compass` (M4) |
| **Bedrock** | Hallmark §24 | Reserves, S-K 1300 | — | `fquarry-bedrock` (M3) |
| **Haulshed** | — | Delivered-price competition | `fquarry-market::haulshed` | — |
| **Loadout** | (Headframe queues) | Dispatch, queues | `fquarry-market::loadout` | `fquarry-loadout` (M2) |
| **Bidroom** | — | Quote/bid win–loss | `fquarry-market::bid` | — |
| **Pedigree** | — | DOT qualification | `fquarry-claim::qualification` | `fquarry-pedigree` (M2) |
| **Captive** | — | Vertical integration | `fquarry-market::captive` | — |
| **Rubble** | — | Recycled materials | `fquarry-market::rubble` | — |
| **Fence** | (MNPI controls §11) | Antitrust guard | `fquarry-claim::guards::fence` | — |
| **Almanac** | — | Seasonality, workable days | `fquarry-market::almanac` | — |
| **Conveyor** | fmine-io | Interop, ingest | `fquarry-ingest` | — |

The M0–M1 main workspace has 10 crates, within forestry's ≤ 12 rule (FFP:7333):
- `xtask`;
- `fquarry-core` (ids; units incl. `TonUnit`; money; refusal; registry; lift);
- `fquarry-claim`;
- `fquarry-ledger`;
- `fquarry-runtime`, the sole asupersync owner at `=0.7.0`;
- `fquarry-tally`;
- `fquarry-plant`;
- `fquarry-market`;
- `fquarry-verify`;
- `fquarry-cli`.

The ingest workspace adds `fquarry-ingest` and `fquarry-geo` (LAS/LAZ, DXF, CRS). A gym crate (`fquarry-gym`, sealed worlds via the lifted `seal.rs`) is the eleventh main crate if M1 needs it.

### 3.2 Registries

| Registry | Content |
|---|---|
| `registries/products.toml` | ProductId; spec family; gradation band; AASHTO/ASTM/state designation; `TonUnit` |
| `registries/measurands.toml` | One row per test method (method = measurand); repeatability/reproducibility; `Additivity` |
| `registries/sigma.toml` | σ per instrument class (belt scale, truck scale, survey method, density test); its provenance; review date. The Tally model. Changes are DecisionCards |
| `registries/qualifications.toml` | Snapshots of agency rated-source catalogues: agency, edition, as-of date |
| `registries/denominators.toml` | `TonDenominator` per KPI, which `xtask` checks |
| `registries/fence.toml` | Allow and deny lists of data sources and fields for antitrust. CI fails on an unregistered competitor field |
| `registries/calendars.toml` | Workable-day models per region |
| `registries/lifts.toml` | Provenance, as in mining; copy from the frankensim origin (FFP ADR-LIFT-01) |
| `registries/refusals.toml` | FQ-REF-* codes (below) |

### 3.3 Core types

- **Quantities and bases:** `TonUnit {Short, Metric}`; `TonDenominator {Extracted, PlantFeed, SaleableProduced, ShippedExternal, InternalUse, TotalConsumed}`; `FreightBasis {Gross, Net, FreightAdjusted}`.
- **Specification:** `SpecRef {agency, spec, edition, item}`; `SourceQualification`.
- **Plant:** `SlateSetting`, `YieldVector`, `SlateCard`, `ProductBalanceProblem`, `ProductBalanceCertificate`; `LaneRegime {ExtractionLimited, PlantLimited, MarketLimited{products}, PondLimited, Balancing{a, b}}`.
- **Transactions and market:** `ScaleTicket`, `TicketCorrection`, `HaulshedCard`, `QuoteRecord {quote_id, …, p_win_forecast_id}`, `BidOutcome`.
- **Reserves:** `ReserveLayer`; `RightsStack {fee, mineral, surface, lease, permit, easement, rail, water, discharge, reclamation}`.
- **Decisions and calendar:** `CardScope {Site, Region, Network}`; `WorkableDayCalendar`.
- **Hard-false flags:** the four INV-002 flags plus `source_qualification_claim`.

### 3.4 Guards and refusal codes

| Code | Fires on | Mining parent |
|---|---|---|
| FQ-REF-101 | Shrinkage or "other" used as a balancing plug | REF-101 |
| FQ-REF-102 | Support mismatch, e.g. bench attribute applied to pile | REF-102 |
| FQ-REF-104 | Belt-scale bias and density bias (or two scales) not separately identifiable | REF-104 |
| FQ-REF-105 | One belt scale feeds both production and stock change (tautological) | G-CRUC-6 |
| FQ-REF-110 | Per-ton KPI without a `TonDenominator` | new |
| FQ-REF-111 | Price without a `FreightBasis` | new |
| FQ-REF-112 | Quantity without a `TonUnit` | Cortez ×0.90718 trap (FMP:2461) |
| FQ-REF-120 | Per-co-product full cost used as a decision threshold | new (DR1:132) |
| FQ-REF-130 | Non-additive spec property averaged (LA, soundness, ASR) | FMP:1768 |
| FQ-REF-203 | Card used outside its validity box (CSS, moisture, feed size) | REF-203 |
| FQ-REF-301 | Fence violation: competitor non-public data, pooled pricing, or coordination output | new |
| FQ-REF-302 | Output would assert a DOT qualification | new (hard-false flag) |
| FQ-REF-303 | USGS and MSHA-hours estimate combined as independent | new (DR1:257) |
| FQ-REF-404 | Stale instrument reported as stable | REF-404 |

Further guards:
- G-SLATE-1: a safety or permit limit would be priced.
- G-SLATE-3: a nameplate rate is used where a demonstrated rate exists.
- G-BED-4: §2.14.
- G-HAUL-1: a distance circle is used as delivered cost.
- G-BOOK-1: internal transfers are not eliminated before ASP or consolidation.

### 3.5 Gates and kill criteria (TARGET)

**Tally.**
- **GATE-TALLY-01:** ≥ 200 synthetic replicates; 90% intervals on injected scale and density biases cover 85–95%. Kill if outside 80–97% after one fix cycle, mirroring FMP:4182.
- **GATE-TALLY-02:** the §2.10 worked example reproduces to 0.1 st, and χ² to 1e-3.

**Slate.**
- **GATE-SLATE-01:** the §2.17 cases A, B and C reproduce exactly: π_H ∈ {0, 1,763.6, 2,850} $/h and κ_premium ∈ {10.92, 5.43, 0}. The PDLP certified bound must fall within 1e-6 relative.
- **GATE-SLATE-02:** PO-SLATE-1 holds. Kill Slate's Lane explanation card if it fails after one fix cycle; the LP remains the arbiter.

**Known-answer reproductions.**
- **GATE-HAUL-01:** reproduce DR1:332 and DR2:142. The test records DR2's rounding.
- **GATE-BED-01:** the reserve bridge gives 178.5 Mst additive and refuses an undeclared convention.
- **GATE-BOOK-01:** a known-answer for DR1:343 under both conventions ($104.07m and $114.07m).

**Fence and queue.**
- **GATE-FENCE-01:** a planted competitor price file is refused at ingest, and a planted pooled-model request is refused.
- **GATE-QUEUE-01:** PK and Kingman predictions against DES on scale-house traces, with the error reported and Poisson validity flagged.

### 3.6 Lift order (DESIGN; each lift is a copy with provenance, never a path dependency)

1. **Reconciliation.** `fmine-numerics::reconciliation` and `fmine-recon::{linear, gross_error, identifiability}`, re-copied from mining's own files. These are mining originals, not frankensim lifts, except `sparse`. That one should be lifted from `fs-sparse` at 1db0c11699 under ADR-LIFT-01.
2. **Stockpile smoother.** `fmine-recon::stockpile`, generalized to `[dry_st, water_st]` and N products.
3. **LP.** `fmine-lp` (PDLP, certified bound, MPS) and `fmine-numerics::exact_feas` for small exact checks.
4. **Flow.** `fmine-flow::{graph, balance}`, minus `ffactors` and `verbatim_table`.
5. **IO.** `fmine-io::{xlsx, zip_inflate, dxf, quarantine}`; then `fmine-geom::volcert`.
6. **Small kernels.** `fmine-gen::seal`, `fmine-econ::npv` and `fmine-metrics::logarithmic_mean`.
7. **Bond.** `fmine-plant::grinding::BondModel`, re-carded for the impact crushing index.

**Precondition:** the owner resolves RISK-17 (the OpenAI/Anthropic rider) first.

### 3.7 matdb expansion (DESIGN)

Author `frankensim.matdb-manifest.v1` bundles for aggregate rock types. The first are limestone/dolomite, granite, traprock and sandstone/quartzite, matching DR1:45's 70/14/6/3% split.

Each property is a claim keyed by measurand:
- LA abrasion (T96 grading);
- Micro-Deval;
- Na and Mg soundness (separately);
- Gsb (OD and SSD) and absorption;
- PSV;
- ASR (C1260 and C1293, separately);
- Bond impact Wi;
- abrasion index.

The schema follows `fmine-materials::cards::ValidityBox`, and the bundles go upstream through the frankensim upstream-ask register (FFP §34). RCA and RAP are separate product families (Rubble).

---

## 4. Risks, traps and OPEN questions

**Risks.**

| ID | Risk | Evidence | Mitigation |
|---|---|---|---|
| R-1 | Licence rider on lifted code (RISK-17) | fm:LICENSE:1 vs Cargo.toml:56; lifts.toml:5–6 | Owner and counsel decide before the first lift |
| R-2 | Scope sprawl: this report names 26 subsystems | FFP:7320 (59 planned, 42 built, M0 open) | Milestone allowlists; M0 wedge = Tally + Slate + Haulshed |
| R-3 | Reconciliation caps (128 obs / 64 constraints / 48 periods) bind on multi-product sites | numerics reconciliation.rs:28–29; stockpile.rs:22 | HYPOTHESIS test on a real site schema; block-diagonal decomposition by product |
| R-4 | Element-symbol channels block size fractions | flowsheet.rs:787–792 | Build Grizzly on `fmine-flow` keys; do not lift `fmine-plant` flowsheet |
| R-5 | The σ registry becomes folklore and drives the attribution of reconciliation errors | §2.10 example; FMP:4053 | `sigma.toml` with provenance; changes are DecisionCards; calibration gate |
| R-6 | USGS–MSHA circularity | DR1:255–257 | FQ-REF-303 |
| R-7 | Short vs metric tons | DR1:9 (metric) vs company st; FMP:2461 | `TonUnit` mandatory (FQ-REF-112) |
| R-8 | Vintage conflicts between DR1 and DR2 | DR1:23 vs DR2:80; DR2:15 vs DR2:226 | Every market fact carries an as-of date; conflicts become `conflicted` claims, never averages |
| R-9 | Arithmetic errors in source research | DR1:343 NPV; DR2:142 rounding | Known-answer gates (GATE-BOOK-01, GATE-HAUL-01) |
| R-10 | Antitrust exposure from pricing tools | DR2:323; DR2:214; DR1:224 | Fence registry and guard; counsel review (OPEN-AGG-5) |
| R-11 | Over-claiming DOT qualification | DR1:49; DR2:361 | `source_qualification_claim` hard-false |
| R-12 | Writing into revenue systems (tickets, dispatch) | DR2:98; FMP:2819–2824 | Read-only ingest; prepared effects only |
| R-13 | Drone point clouds exceed the LAS caps; LAZ unsupported | las.rs:12, 29 | New LAZ streaming reader in `fquarry-geo` |
| R-14 | No reference class for quarry capex | FMP:5155 is mining/smelting | OPEN-AGG-8; elicit with wide priors and register the outcomes |
| R-15 | S-K 1300 practice for aggregates is unclear | FMP:5383 vs MLM 10-K (FACT[U]) | OPEN-AGG-2; read the Vulcan, MLM and Knife River 10-K Item 2 verbatim |
| R-16 | Prefix `fagg-*` reads as a slur | — | `fquarry-*` (0 crates.io hits, 2026-11-28) |
| R-17 | Fines are the worst-measured, highest-stakes yield | FMP:2723–2725; DR1:333 | A dedicated fines error model; registered yield forecasts |
| R-18 | Card validity: Kuz-Ram, Whiten and screen curves extrapolated across CSS, moisture or rock change | FMP:3144 | Validity boxes; FQ-REF-203 |

**OPEN.**
- **OPEN-AGG-1.** Is `fquarry-*` the final prefix, given that sand-and-gravel "pits" are not quarries? `faggr-*` and `fstone-*` are the alternatives. Test: owner decision and a crates.io check.
- **OPEN-AGG-2.** How do Vulcan, MLM and Knife River state the "cut-off grade" and price under S-K 1300 for aggregates? I read only MLM FY2021, through a summarizing fetch. Test: verbatim Item 2 extraction from three FY2025 10-Ks.
- **OPEN-AGG-3.** Are belt-scale bias and bulk-density bias jointly identifiable with monthly surveys? HYPOTHESIS: no. Test: rank and nullspace on a synthetic 12-month site.
- **OPEN-AGG-4.** Does a real multi-product site fit the 128/64 reconciliation caps per period? Test: count observations on one site's schema.
- **OPEN-AGG-5.** Where is the antitrust information-exchange boundary for public competitor-source data? Test: counsel review. I have no current DOJ guidance source in hand.
- **OPEN-AGG-6.** Does FA at 455fd0fd have an intercompany-elimination primitive for Captive? This was not inspected. Test: a grep of fa-* for elimination/consolidation types.
- **OPEN-AGG-7.** Should tons be FA `Commodity` (balanced) or `Custom` (single-sided statistical)? Balanced units keep inventory quantity honest, but they need every movement posted. Test: prototype one month of tickets both ways.
- **OPEN-AGG-8.** Is there a reference class for quarry plant capex overruns? None found.
- **OPEN-AGG-9.** What are the Whiten and screen card parameters for common crushers? This needs vendor or site data, and no public source is in hand.
- **OPEN-AGG-10.** Is `source_qualification_claim` a fifth hard-false flag or a G-* guard? Test: owner decision.
- **OPEN-AGG-11.** Is the DR1 NPV discrepancy a convention difference, such as development treated as already sunk? Test: ask the DR author or rebuild from DR1:198's cash-flow definition.

---

## 5. Evidence rows

| tmp-id | Statement | Anchor | Label |
|---|---|---|---|
| R2A-001 | The Lodestar rule reads "Cover enters detection (q) and economics, never existence (λ)." | FMP:1199 | FACT |
| R2A-002 | Corebox `AssayResult` defines "method = measurand" and says different methods measure different things. | FMP:1507 | FACT |
| R2A-003 | The Corebox measurement table lists drone/LiDAR stockpile surveys with registration accuracy, bulking factor and base-surface uncertainty, routed to Touchstone. | FMP:1621 | FACT |
| R2A-004 | Strata's `Additivity` enum has six variants: Extensive, MassWeighted, VolumeWeighted, NonAdditive{blend}, Ordinal, Categorical. | FMP:1714 | FACT |
| R2A-005 | Strata refuses naive averaging of non-additive variables. | FMP:1768 | FACT |
| R2A-006 | The mining plan states that the matdb seed corpus has no rock, ore, soil or tailings bundles. | FMP:1910 | FACT |
| R2A-007 | INV-002 fixes four flags (`reserve_disclosure_claim`, `execution_authorized`, `geotechnical_signoff`, `regulatory_compliance_claim`) to false in every envelope. | FMP:602 | FACT |
| R2A-008 | NL-1 says a derived claim's colour never exceeds its weakest input. | FMP:662 | FACT |
| R2A-009 | Highwall states that `geotechnical_signoff` never appears as true. | FMP:2053 | FACT |
| R2A-010 | The plan gives Lane's mine-, mill- and market-limited cut-off formulas with F = δ·V. | FMP:2451–2454 | FACT |
| R2A-011 | Cortez cut-offs reproduce only with the ×0.90718 $/t-to-$/st conversion. | FMP:2461 | FACT |
| R2A-012 | PO-PUSH-15 requires the LP mill-hour dual to equal (f+F)/H in a single-mill toy with endogenous life. | FMP:2553 | FACT |
| R2A-013 | G-PUSH-1 refuses when a safety constraint would be priced. | FMP:2523 | FACT |
| R2A-014 | The plan's Kuz-Ram form is x50 = A·K^−0.8·Q^(1/6)·(115/RWS)^(19/30). | FMP:2721 | FACT |
| R2A-015 | The plan's Swebrec form is P(x) = 1/{1+[ln(x_max/x)/ln(x_max/x50)]^b}. | FMP:2723 | FACT |
| R2A-016 | The plan states that image-based fragmentation methods under-count fines. | FMP:2724–2725 | FACT |
| R2A-017 | The plan states the PPV site law PPV = k·(D/√W)^−β, fitted per monitoring location. | FMP:2735 | FACT |
| R2A-018 | A fleet can show 95.7% availability with 28.1% utilization (plan's R7 citation). | FMP:2786 | FACT[U] |
| R2A-019 | The plan defines match factor as (N_trucks × loader cycle)/(N_loaders × truck cycle). | FMP:2813 | FACT |
| R2A-020 | The plan gives the PK wait W = ρs(1 + C_s²)/(2(1 − ρ)) with ρ = λs. | FMP:3042 | FACT |
| R2A-021 | The plan's Bond card is W = 10·Wi·(1/√P80 − 1/√F80) kWh/t and notes that Wi depends on the closing screen. | FMP:3131 | FACT |
| R2A-022 | Crucible stores nameplate and demonstrated capacity as two numbers. | FMP:3233 | FACT |
| R2A-023 | G-CRUC-6 refuses a precision claim when one weightometer stream is both numerator and denominator. | FMP:3300 | FACT |
| R2A-024 | Touchstone R1 is WLS x̂ = x − ΣAᵀ(AΣAᵀ)⁻¹Ax with posterior covariance and χ². | FMP:4002 | FACT |
| R2A-025 | FMINE-REF-104 fires when two biases have posterior abs(corr) > 0.8 and the split is prior-dominated. | FMP:4085 | FACT |
| R2A-026 | GATE-TOUCH-02 targets 85–95% coverage over ≥ 200 replicates and kills outside 80–97%. | FMP:4182 | FACT |
| R2A-027 | NS-10 admits stockpile tonnage only when survey, dispatch and weightometer agree within tolerance; otherwise the state is `conflicted`. | FMP:482–484 | FACT |
| R2A-028 | Bullion's doctrine says "Never fork FA, never build a GL." | FMP:4407 | FACT |
| R2A-029 | The plan cites Bertisen & Davis: 63 projects, mean overrun +14%, about half outside ±15%. | FMP:5155 | FACT[U] |
| R2A-030 | M-HELM-8 fires when a KPI's shadow price exceeds 5% of programme E[NAV]. | FMP:5210 | FACT |
| R2A-031 | G-HELM-1 refuses a card when a safety or hard constraint would be priced. | FMP:4907 | FACT |
| R2A-032 | The plan's S-K 1300 row says cut-off grade and price must be disclosed. | FMP:5383 | FACT |
| R2A-033 | G-HALL-4 refuses an S-K 1300 render without cut-off grade and price. | FMP:5563 | FACT |
| R2A-034 | Muster's StatutoryAppointment examples include "quarry manager". | FMP:3754 | FACT |
| R2A-035 | `fmine-plant` UnitKind has exactly five variants: Mill, Classifier, Separator, Mixer, Storage. | fm:crates/fmine-plant/src/flowsheet.rs:63–69 @ f3134cb2 | FACT |
| R2A-036 | `fmine-plant` refuses a channel symbol unless it is 1–2 bytes with an uppercase first letter. | fm:crates/fmine-plant/src/flowsheet.rs:787–792 @ f3134cb2 | FACT |
| R2A-037 | `fmine-flow` accepts any non-empty, trimmed element key up to MAX_ID_BYTES. | fm:crates/fmine-flow/src/balance.rs:495–497 @ f3134cb2 | FACT |
| R2A-038 | `fmine-numerics` reconciliation caps are MAX_OBSERVATIONS = 128 and MAX_CONSTRAINTS = 64. | fm:crates/fmine-numerics/src/reconciliation.rs:28–29 @ f3134cb2 | FACT |
| R2A-039 | `fmine-recon` stockpile defines GRAMS_PER_TROY_OZ = 31.1034768. | fm:crates/fmine-recon/src/stockpile.rs:19 @ f3134cb2 | FACT |
| R2A-040 | `fmine-recon` caps one stockpile trajectory at 48 periods. | fm:crates/fmine-recon/src/stockpile.rs:22 @ f3134cb2 | FACT |
| R2A-041 | The `fmine-recon` stockpile prior state is [dry_tonnes, contained_metal]. | fm:crates/fmine-recon/src/stockpile.rs:24–37 @ f3134cb2 | FACT |
| R2A-042 | `VolumetricSurvey` (H = [1,0]) updates tonnage uncertainty while preserving conditional grade uncertainty. | fm:crates/fmine-recon/src/stockpile.rs:41–47 @ f3134cb2 | FACT |
| R2A-043 | `fmine-recon` defines a `MiningSourceKind` enum for bias sources. | fm:crates/fmine-recon/src/bias.rs:78 @ f3134cb2 | FACT |
| R2A-044 | The `fmine-lp` contract states "No QP, MILP or decomposition". | fm:crates/fmine-lp/CONTRACT.md:274 @ f3134cb2 | FACT |
| R2A-045 | `fmine-econ` hard-codes `Commodity {Au, Cu, Ag, Sn}`. | fm:crates/fmine-econ/src/price_deck.rs:14–19 @ f3134cb2 | FACT |
| R2A-046 | `fmine-capital` caps exact enumeration at 8 candidates and 256 states. | fm:crates/fmine-capital/src/lib.rs:38–39 @ f3134cb2 | FACT |
| R2A-047 | `fmine-capital` KPI metrics accept only gold_aisc, copper_aisc, roce or geo. | fm:crates/fmine-capital/src/model/kpi.rs:37–44 @ f3134cb2 | FACT |
| R2A-048 | `fmine-decide` requires USD for both NPV amounts. | fm:crates/fmine-decide/src/lib.rs:51–56 @ f3134cb2 | FACT |
| R2A-049 | The `fmine-metrics` LMDI is defined on the six-factor AISC identity. | fm:crates/fmine-metrics/src/lmdi.rs:19–31 @ f3134cb2 | FACT |
| R2A-050 | `fmine-metrics` exposes `logarithmic_mean(a, b)`. | fm:crates/fmine-metrics/src/lmdi.rs:128 @ f3134cb2 | FACT |
| R2A-051 | `fmine-io` LAS refuses compressed LAZ and caps input at 2,000,000 points. | fm:crates/fmine-io/src/las.rs:11–12, 29 @ f3134cb2 | FACT |
| R2A-052 | `fmine-geom` `volcert` computes an exact divergence-theorem volume of a certified closed mesh, rounded outward. | fm:crates/fmine-geom/src/lib.rs:15–16 @ f3134cb2 | FACT |
| R2A-053 | `fmine-materials` emits the `frankensim.matdb-manifest.v1` schema. | fm:crates/fmine-materials/src/corpus.rs:21 @ f3134cb2 | FACT |
| R2A-054 | `fmine-gen` defines `SealKey` and `SealedTruth::open`. | fm:crates/fmine-gen/src/seal.rs:50, 123 @ f3134cb2 | FACT |
| R2A-055 | `fmine-optimize/src` contains no module named bz, lag, milp or stoch. | `git ls-tree f3134cb2 crates/fmine-optimize/src` | FACT |
| R2A-056 | The `fmine-plant` contract lists process-model prediction, plant error-model calibration and full P754 reconciliation as remaining gaps. | fm:crates/fmine-plant/CONTRACT.md:158–166 @ f3134cb2 | FACT |
| R2A-057 | The 17 surveyed fmine crates total 269,367 .rs LOC and 1,425 `#[test]` attributes. | loc.py over git ls-tree @ f3134cb2 | FACT |
| R2A-058 | `fmine-plant` has 39,765 .rs LOC and 245 `#[test]` attributes. | loc.py @ f3134cb2 | FACT |
| R2A-059 | `fmine-recon` has 10,171 .rs LOC and 17 `#[test]` attributes. | loc.py @ f3134cb2 | FACT |
| R2A-060 | franken_mining pins `asupersync_pin = "=0.6.2"`. | fm:Cargo.toml:77 @ f3134cb2 | FACT |
| R2A-061 | franken_mining's manifest says `license = "MIT"` while LICENSE line 1 reads "MIT License (with OpenAI/Anthropic Rider)". | fm:Cargo.toml:56; fm:LICENSE:1 @ f3134cb2 | FACT |
| R2A-062 | Mining's lifts registry marks rider acceptability as RISK-17. | fm:registries/lifts.toml:5–6 @ f3134cb2 | FACT |
| R2A-063 | `fmine-numerics/src/sparse.rs` is a lift of frankensim `fs-sparse/src/lib.rs` @ 20463525d. | fm:registries/lifts.toml:65–70 @ f3134cb2 | FACT |
| R2A-064 | No file in frankensim matches granite, limestone, basalt, dolomite, quartzite, traprock or "crushed stone" (case-insensitive word grep). | `git grep` @ 1db0c11699 | FACT |
| R2A-065 | fs-tribo defines `pub struct ArchardLaw`. | fs:crates/fs-tribo/src/lib.rs:1980 @ 1db0c11699 | FACT |
| R2A-066 | frankensim has 195 crate directories under `crates/`. | `git ls-tree -d` @ 1db0c11699 | FACT |
| R2A-067 | FA `UnitKind` has six variants: Currency{iso4217}, Commodity, Share, Time, Count, Custom. | fa:crates/fa-money/src/unit.rs:23–30 @ 455fd0fd | FACT |
| R2A-068 | FA treats Commodity units as balanced and Custom units as single-sided. | fa:crates/fa-money/src/unit.rs:39–40 @ 455fd0fd | FACT |
| R2A-069 | FA's default unit table registers no mass unit (currencies, BTC, ETH, SHARE, HOUR, EACH only). | fa:crates/fa-money/src/unit.rs:183–240 @ 455fd0fd | FACT |
| R2A-070 | asupersync is version 0.7.0. | as:Cargo.toml:24 @ 22b64e628 | FACT |
| R2A-071 | franken_decision defines `LossMatrix`. | as:franken_decision/src/lib.rs:247 @ 22b64e628 | FACT |
| R2A-072 | USGS estimates 2025 U.S. crushed-stone production at 1.50 billion metric tons. | DR1:9 | FACT[U] |
| R2A-073 | DR1's illustrative plant balance splits 1,000,000 st of feed into 33% premium coarse, 22% intermediate, 21% manufactured sand, 19% base/screenings and 5% loss. | DR1:111–118 | FACT[U] |
| R2A-074 | DR1 states that drone volume × assumed bulk density is not a weight observation. | DR1:124 | FACT[U] |
| R2A-075 | DR1 gives delivered cost D_i = P_i + (C_truck·T_i + Tolls_i + Detention_i)/Payload_i + Terminal_i. | DR1:71–75 | FACT[U] |
| R2A-076 | DR1's two-quarry example reproduces exactly: A = $24.72/st, B = $25.60/st. | DR1:332 (recomputed) | FACT |
| R2A-077 | DR2's 40-mile haul cost recomputes to $12.77/st against the printed "~$12.70". | DR2:142 (recomputed) | FACT |
| R2A-078 | DR1's integration rule: sell internally when downstream incremental contribution plus avoided outside cost exceeds the external contribution forgone. | DR1:180 | FACT[U] |
| R2A-079 | DR1 decomposes reserves into seven layers, from owned/leased mineral to product absorbable by the market. | DR1:83–85 | FACT[U] |
| R2A-080 | DR1's reserve bridge gives 178.5 Mst with additive deductions; the same percentages applied multiplicatively give 186.8 Mst. | DR1:89 (recomputed) | FACT |
| R2A-081 | DR1's depleting-quarry NPV ≈ $114m reproduces ($114.07m) only without the stated $10m day-0 development; with it, NPV is $104.07m. | DR1:343 (recomputed, end-year, growth from year 2) | FACT |
| R2A-082 | DR1 states that MSHA Form 7000-2 does not publish quarry-level M/NM tonnage. | DR1:255 | FACT[U] |
| R2A-083 | DR1 states that USGS estimates nonrespondent production using MSHA hours. | DR1:257 | FACT[U] |
| R2A-084 | DR2 labels Vulcan's $9.46/st as Q3 2026 aggregate gross profit in one place and as 2023 cash gross profit in another. | DR2:15; DR2:226 | FACT |
| R2A-085 | DR1 says CRH completed its Arcosa acquisition on 23 Oct 2026, while DR2 lists Arcosa as a standalone platform. | DR1:23; DR2:80 | FACT |
| R2A-086 | DR2 defines quote expected contribution as P(win) × (net price − marginal cost − logistics − opportunity cost of constrained capacity) × tons. | DR2:317 | FACT[U] |
| R2A-087 | DR2 says pricing software should use the company's own data and not facilitate competitor information exchange. | DR2:323 | FACT[U] |
| R2A-088 | DR2 states that a crusher cannot usually produce only the SKU that is short. | DR2:327 | FACT[U] |
| R2A-089 | DR1 says TxDOT samples rated sources at least semiannually and that delivered material can be rejected. | DR1:49 | FACT[U] |
| R2A-090 | DR1's crusher example: a 600→750 tph primary upgrade behind a 520 tph screen gains ≤ 20 tph, ≈ 36,000 st/yr at 1,800 h. | DR1:336 (recomputed) | FACT |
| R2A-091 | DR1's terminal example needs 750,000 st/yr to absorb $3m fixed cost at $4/st. | DR1:156 (recomputed) | FACT |
| R2A-092 | MLM's FY2021 10-K prices reserves at the 2021 average selling price per ton by product category and geographic division. | https://sec.gov/Archives/edgar/data/916076/000156459022005965/mlm-10k_20211231.htm (accessed 2026-11-28) | FACT[U] |
| R2A-093 | A crates.io search for "fquarry" and for "fagg" each returned 0 crates. | https://crates.io/api/v1/crates?q=fquarry ; ?q=fagg (accessed 2026-11-28) | FACT |
| R2A-094 | Forestry R2 marks Kuz-Ram, Swebrec, PPV and Bond as "No" for forestry. | FR2:1126 (working tree 2026-11-28) | FACT |
| R2A-095 | The forestry plan caps the main workspace at ≤ 12 crates through M1 (ADR-SCOPE-02). | FFP:7333 (working tree 2026-11-28) | FACT |
