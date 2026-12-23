## Appendix D — Mathematical compendium

Each formula names its variables, units and basis. DESIGN rows are the plan's choices. Standard rows are textbook
relations used as stated. Numerical examples are recomputed in `python3 -I`, and §41.3 gives their anchors.

### D.1 Mass, moisture and basis

- Standard. Wet basis: w = M_water / M_wet, so M_dry = M_wet (1 − w). Dry basis: u = M_water / M_dry, so
  M_dry = M_wet / (1 + u). Example: 24 st dry + 1 st water = 25 st wet, w = 4.00 %, u = 4.17 % (GATE-CORE-01).
  The basis is a typed field and is never inferred (PM-9).
- DESIGN. Conservation (INV-P9) holds on dry solids and on water separately: for every node and period,
  Σ in − Σ out − ΔI = 0 for each of the two components. *Why:* an apparent wet-mass balance can hide an offsetting
  solids error when moisture changes.
- Standard. Survey mass M = V ρ_bulk, with volume and bulk density on matching support and moisture basis. To
  first order, Var(M) = ρ_bulk² σ_V² + V² σ_ρ² + 2 V ρ_bulk Cov(V, ρ_bulk). Under independence the exact product
  variance adds σ_V² σ_ρ². X5's 1.5 % volume and 5 % density relative SDs give 5.2202 % first-order and 5.2207 %
  exact under independence; an illustrative correlation of +0.60 raises the first-order figure to 6.0208 %. Shared
  scale or density assumptions are exactly such correlations, so they enter Σ (D.2).
- DESIGN (ADJ-E1-10). Custody quantities are exact integer mass quanta, so conservation on them is exact and needs no
  tolerance. Physics solvers keep floating-point arithmetic and carry a signed `NumericalConservationAccount` per
  component, path and episode. Its global bound is closed before any custody promotion. A tolerated residual is
  never sellable stock and never a reconciliation adjustment. Counterexample: a local allowance of
  max(0.001 kg, 1e−8 × 10⁶ kg) = 0.01 kg admits 100,000 accepted +0.009 kg residuals, which sum to 900 kg
  (PX-AGG-23). *Why:* a per-event tolerance is an error allowance, not a proof of conservation under composition.
- DESIGN (ADJ-E1-03). Each property key declares a `MixtureLaw` and its support. Measured component mass on a
  compatible dry denominator is extensive: 60 dry st at 20 % C117 fines plus 40 dry st at 5 % gives
  (12 + 2)/100 = 14.0 % (KA-AGG-15). Response indices (Sand Equivalent, plasticity, MBV, abrasion, reactivity) are
  non-additive by default. They are predicted only by an admitted blend-response model inside its witnessed envelope,
  or measured on the blend. A matching method establishes comparability, not additivity.
- DESIGN (ADJ-E1-05). Site water is a coupled network. A storm adds V = P · A · c_runoff:
  0.050 m × 100,000 m² × 0.8 = 4,000 m³. Against 2,000 m³ of pond headroom that is infeasible, however exactly the
  process recipe closes (KA-AGG-20). Withdrawal, recirculation and dewatering are metered separately.

### D.2 Stockpile reconciliation

- Standard (linear, Gaussian, regular). For measurements m with covariance Σ and linear constraints A m̂ = 0, let
  S = A Σ Aᵀ; drop redundant constraint rows, or use a rank-aware inverse on the estimable subspace. Then
  m̂ = m − Σ Aᵀ S⁻¹ A m. Under the stated centred Gaussian model the residual quadratic (A m)ᵀ S⁻¹ (A m) is χ² with
  rank(S) degrees of freedom; it is the gross-error test. Report the rank and any unidentified modes (§17).
- DESIGN (ADJ-X5-3). Minimise (z − m)ᵀ Σ⁻¹ (z − m) subject to h(z) = 0 and I(z) ≥ 0, with the full shared-bias
  covariance in Σ. h holds the non-linear transformations actually measured: M_dry = M_wet (1 − w) and M = V ρ. At
  iterate z₀, solve the constrained weighted least-squares step under h(z₀) + H (z − z₀) = 0, with H the constraint
  Jacobian and the inventory bounds as inequality constraints. Evaluate the original nonlinear residual at every
  iterate and require original-basis dry-solids, water and inventory tolerances before accepting the final state.
  Unresolved rank, support or convergence returns a conflict (§17). *Why:* linearized steps can leave a nonlinear
  residual, and clipping an unconstrained negative inventory can break conservation. With an active bound the χ²
  reference no longer applies: calibrate the boundary statistic under the registered constrained generator, with
  its operating characteristic and a dead-detector control (§17.8). In X5's regular two-SKU fixture the
  opposite-sign residual tests at p ≈ 0.0022 with the shared covariance and p ≈ 0.13 with the off-diagonal removed.
  That supports carrying full covariance; it does not identify which shared source caused the bias.

### D.3 Crushing and screening

- Standard (Whiten crusher model). Let f be fresh dry feed by size bin, C the diagonal classification matrix (the
  probability that a particle in each bin enters breakage) and B the mass-conserving breakage matrix (columns sum to
  one over the admitted bins). The breakage-zone feed x solves x = C f + C B x, and the discharge is
  p = (I − C) f + (I − C) B x. The first term is the fresh-feed bypass, which the implementation keeps visible. The
  closed form p = (I − C)(I − B C)⁻¹ f is the oracle (the two agree by the push-through identity).
- DESIGN (ordering, ADJ-E1-01). `SizeGridSpec` is ascending externally. Breakage goes only to equal or smaller
  classes (B_ij = 0 when daughter i is coarser than parent j), so B is **upper** triangular in that order. Column
  sums run over pan and overflow as well as the named bins. The solver either back-substitutes from the coarsest
  class down, or applies a recorded decreasing-diameter permutation (its digest stored), solves, and maps back.
  FrankenSim's `circuit.rs` sorts by decreasing diameter the same way (EXT1 P01). Exact fixture KA-AGG-14 in
  ascending order [fine, coarse]: B = [[1, ½], [0, ½]], C = diag(¼, ⅘), f = (0, 100).
  - Solving coarse first gives x = (200/9, 400/3) and p = (200/3, 100/3), which conserves 100.
  - An ascending forward recurrence sets the unsolved coarse term to zero. It gives x = (0, 400/3) and emits 250/3,
    so a mutation that flips the direction must fail.
  The solver refuses trapped or out-of-envelope classes (§16). DESIGN: a candidate T1 at M2 (ADJ-P-12,
  ADJ-X1-6), with mass tested at the adapter boundary. The FrankenSim adapter's 28.28 % / 21.34 % mass loss means
  FrankenSim's `ClosedGrindingCircuit` is not used for this (ADJ-X1-6, B1).
- DESIGN (T0). For regime k at setting θ, s_{j,k}(θ) is the fraction of dry feed reporting to output class j, with
  its uncertainty. Output is q_{j,k} = s_{j,k} F_k in dry st, where F_k is the dry feed in regime k. Fines, rejects
  and losses are explicit destinations, so Σ_j s_{j,k} = 1. Water is tracked separately, and qualified-product
  demand stays out of the physical yield equation (§§16–18). *Why:* a change in sales cannot change the crusher's
  physical slate for the same feed and operating regime.

### D.4 Campaign LP

DESIGN. Index campaigns k, output classes j, lots l, sale SKUs a and ordered periods t. All tonnages are dry st.

- Plant time and feed. h_{k,t} ≥ 0 is plant time in hours, r_k the dry feed rate in st/h, F_{k,t} = r_k h_{k,t},
  and Σ_k h_{k,t} ≤ H_t.
- Production, allocated once. q_{j,k,t} = s_{j,k} F_{k,t}. Each output stream goes to provenance-compatible lots
  through fixed nonnegative shares a_{l,j,k,t} with Σ_l a_{l,j,k,t} = 1, so q_{l,k,t} = Σ_j a_{l,j,k,t}
  q_{j,k,t}. (Assigning a whole stream to each of two eligible lots would create mass.)
- Shipments and disposal. x_{l→a,t} ≥ 0 is shipped from lot l to sale SKU a; z_{l,t} ≥ 0 goes to an explicit
  overflow or disposal node. Sales are x_{a,t} = Σ_l x_{l→a,t} ≤ D_{a,t}. Shipments from a lot in period t use only
  stock released by the relevant cut, including only production available by then. Set z to zero for a lot with
  no eligible destination, and apply the named receiving capacity and permit bounds at that cut (§16).
- Lot balance. I_{l,t+1} = I_{l,t} + Σ_k q_{l,k,t} − Σ_a x_{l→a,t} − z_{l,t} ≥ 0. A lot can serve several SKUs from
  its one balance. All other transfers, and water, reconcile at the custody boundary.
- Eligibility. §18's method and approval predicates apply to each lot-to-SKU use. Additive blend bounds are linear
  only on compatible measured material on the same basis.
- Objective. Maximise Σ_{t,a} p_{a,t} x_{a,t} − Σ_{t,k} c_{k,t} h_{k,t} − Σ_{t,l} d_{l,t} z_{l,t}, where p is the
  shipment contribution before plant and disposal costs ($/dry st), c the incremental campaign cost ($/h) and d the
  disposal cost ($/dry st). Terminal lot values and capacities are registered where used (§16). *Why:* one lot
  balance and an explicitly constrained sink keep sales, storage and disposal competing for the same dry mass.

- Realizability (ADJ-E1-06). LP hours are a relaxation until a mode-transition automaton binds them. The automaton
  has an initial configuration, legal transitions with time and resource occupancy, transient product disposition
  and minimum campaign sizes. At M1 the solver enumerates a small legal sequence family and solves the continuous
  allocation inside each. It then replays the winning sequence independently. Toy KA-AGG-17: an 8-hour shift makes A
  or B at 100 dry st/h with 400 st demanded of each. The relaxation returns 800 st. A mandatory 2-hour A→B changeover
  leaves 6 production hours if both are made, so 600 st is the realizable maximum.
- Reclaimable stock (ADJ-E1-07). At each dispatch cut, total shipments across all uses of a lot obey
  Σ_a x_{l→a,t} ≤ R_{l,t} ≤ I_{l,t}, with inventory and flows measured through the same cut. Derive R from
  `ReclaimableInventoryView` on one feasible calendar across lots. Count rehandled stock only after its access,
  loader time, destination and hold predicates are witnessed. KA-AGG-18: 50 dry st of cover at 50 dry st/h
  leaves zero buried stock available in 1 h. In 3 h that same calendar can also reclaim the buried 100 dry st.
  Mutation: with 120 dry st physical and 100 reclaimable, reject two concurrent 60-dry-st uses of the same lot.
- Future production (ADJ-E1-08). Production in a future period backs only a `ConditionalPromise` against
  `ProductionCapabilityCertificate` capacity. Two promises cannot consume the same capacity. Shipment flow
  x_{l→a,t} needs a `LotReleaseCertificate` at cut t. A late or failed assay consumes the real delay and triggers
  the recorded fallback (KA-AGG-19).

The plan reports separate demand-cap and supply-balance duals in $/dry st, and the plant-hour dual in $/h. Each dual
is labelled "of the relaxation" or "of the fixed admitted sequence". Neither is a marginal value across discrete
schedule changes. At
degeneracy it reports the one-sided duals for raising and for lowering the hour cap, never a single number: Case E
gives π_H⁺ = $0/h and π_H⁻ = $1,950/h (ADJ-X5-4). Case D uses a negative overflow value to test a negative marginal
value of production.

### D.5 Haul and delivered cost

- Standard (symmetric truck cycle). T_hours = t_load + t_queue + 2d/v̄ + t_dump, with d the one-way distance in
  miles, v̄ in mph and the other terms in hours. Haul cost per payable st is C_hr · T_hours / payable_st. Producer
  freight cost is added to the FOB comparator on the same price basis. Quoted customer freight and observed carrier
  cost are kept separate. Asymmetric routes use their own loaded and return times and payable mass (§§20–21).
  Truck-hour cost is a registered sensitivity (App. J.3), never one rate.
- Standard (federal Interstate group weight). W_raw = 500 [L N/(N − 1) + 12 N + 36] lb, with N consecutive axles and
  L their outer spacing in ft. §20 parity uses the dated agency table rows. FHWA's table rounds W_raw to the nearest
  500 lb, with exact ties rounded down: (3 axles, 9 ft) raw 42,750 → 42,500 lb; (4 axles, 20 ft) raw 55,333⅓ →
  55,500 lb. Under 23 CFR 658.17(e), two consecutive tandems whose span is at least 36 ft may each carry 34,000 lb
  (68,000 lb), although the raw (4, 36 ft) value is 66,000 lb. Other groups, gross weight, restrictions and
  exception predicates are checked independently (ADJ-X4-1, ADJ-R1-1).

### D.6 Decisions under uncertainty

- DESIGN (ADJ-X7-6). Compare policies on a common cut, cash basis and horizon after checking feasibility and
  authority. Each policy uses only its admitted observations and includes a feasible fallback in every world s.
  With A_s the eligible comparisons on that information basis, R(a, s) = max_{b∈A_s} V(b, s) − V(a, s).
  Report argmin_a max_s R(a, s), the regret and the smallest supported change in a named input that flips the
  selection. Withhold advice on unresolved feasibility. *Why:* lawful comparable policies can be ranked by regret
  when neither dominates, without giving the candidate foresight; §31 still governs directional public claims.
- Standard (exact Bayes for a binary test). For prior π = P(H): P(+) = sens·π + (1 − spec)(1 − π) and
  P(−) = 1 − P(+). For signals of positive probability, P(H | +) = sens·π / P(+) and P(H | −) = (1 − sens)·π / P(−).
  For separable result branches with common prior decisions fixed, costless, no-delay gross EVSI is
  Σ_signal P(signal) max_a E[V(a) | signal] − max_a E[V(a)], over feasible actions at each observed result cut.
  With shared constraints optimize complete policies jointly (§27.4). Net value accounts for lag and cost.
  Register the prior interval, likelihood and result timing, or return `EvsiIndeterminate`. "EVSI" names only this
  Bayesian case (`EvidenceValueCriterion::BayesExpected`). *Why:* a test may inform
  an eligible choice while leaving a binding permit or expiry unresolved. In the X7 fixture (prior .30,
  sensitivity and specificity .80, investment +$12M / −$8M), P(+) = .38. Exact gross EVSI is $1.76M;
  substituting test accuracy for the posterior and weighting by the prior gives $2.40M, 36.4 % high (ADJ-X7-5).
- DESIGN (prior-free regret reduction, ADJ-E1-18). Under `MinimaxExpectedRegret` nature picks the state before the
  test's sampling noise. The policy optimized is a complete observation-and-action rule, including cost, delay and
  fallback. Under uncertain test accuracy the outer worst case runs over the admitted diagnostic family.
  `WorstRealization` lets the adversary pick the test error as well, and reports a different number. KA-AGG-26:
  - Setup: act for +$200 in H or −$1,200 in L; the fallback pays $0; a symmetric 95 % test costs $50.
  - Deterministic: act only on a positive. Expected regret is .05 × 200 = $10 in H and .05 × 1,200 = $60 in L, so the
    worst state costs $60 + $50 = $110, against $200 for not acting.
  - Randomized: untested, acting with probability 1/7 equalizes regret at $171.4286. Tested, acting with probability
    .8 on a positive and 0 on a negative gives $48 before cost and $98 after, an improvement of $73.4286.
  The result is called regret reduction, never EVSI. A test whose cost exceeds the improvement has zero or negative
  net value. A full-support likelihood can lower expected regret although no world is eliminated.
- DESIGN (coherent histories, ADJ-E1-19). Robust and multistage optimizers register `AmbiguitySemantics`:
  persistent latents, allowed transitions, conditioning, and precommitment versus reoptimization. KA-AGG-27: an
  option whose only admitted cost paths are (0, 10) and (10, 0) has worst total cost 10, so it beats a guaranteed 15.
  Taking the worst period independently pastes together (10, 10) = 20 and wrongly prefers 15. A rectangular
  extension is allowed only when declared, with its value penalty and its added witnesses. Long-horizon worlds carry
  one `RegimePathSpec` shared by every affected site, cell, water constraint and node, never resampled at annual
  close.
- Standard. For dated external cash in common periods, NPV = Σ_t CF_t / (1 + r)^t. For n years of a replicable
  alternative, the equivalent annual amount is EAA = NPV · r / [1 − (1 + r)^−n], with limit NPV/n at r = 0.
  Unequal-life options are compared by EAA only when repeatability and end conditions are comparable; otherwise
  on a common horizon with replacement and closure cash (§26).

### D.7 Depletion and reserves

- DESIGN (book units of production). The book rate is the approved property or asset book basis divided by the
  opening recoverable units, applied to the approved production numerator. Production cost is carried through
  inventory to sale or other disposition. A supported Layer-5 (economic) reserve change updates the book rate
  prospectively and can trigger a §26 impairment review (ADJ-X7-7, §25). *Why:* book depletion follows physical
  production and inventory carrying cost while tax eligibility follows the property's tax method and cut.
- FACT (U.S. federal cost depletion, [26 CFR 1.611-2(a)](https://www.ecfr.gov/current/title-26/section-1.611-2),
  accessed 2026-11-28; `planning/review/R1_cod_4_on_P01-P7-P8-PD.md:1122@a597fdf`). For a mineral property, the
  taxable year's depletion basis is divided by the units remaining as of the taxable year: the recoverable units at
  year end, including units recovered but not sold, plus the units sold within the year. The quotient is multiplied by
  the units sold within the year under the taxpayer's method of accounting, excluding units for which depletion was
  previously allowed or allowable. Cash-method units follow receipt of payment. Accrual-method units follow
  physical-quantity inventory accounting. Unsold material can carry book depletion with zero
  taxable units sold in the same cut. §25's tax pack keeps its own units, property and dates, with separate
  percentage-depletion and other tax-rule gates.
- DESIGN (joint reserve bridge, ADJ-E1-11). Layers 5–7 of `ReserveBridgeSnapshot` (recoverable feed, qualified
  products, market-absorbable) are projections of the same `FeasibleScheduleRef` used by capital valuation, never
  independent percentage deductions. Two complementary sources can each fail a spec and pass as a blend. Two quarries
  that could each sell 100 units into one 100-unit market count 100 jointly, not 200 (KA-AGG-21). A royalty or route
  change revises economic layers without changing bank mass.
- FACT (royalty denominator, ADJ-E1-12; Vulcan FY2025 10-K, Item 2 and Note 12). $128.6M of royalty expense over
  226.8M shipped st is $0.5670 per shipped st company-wide. The 37 % leased figure is a share of in-ground reserves,
  not of shipments. A leased-ton rate needs the matched royalty-bearing shipment share s: $0.5670/s is a sensitivity
  only ($2.835 at s = .20; $0.945 at s = .60). The converter rejects a reserve share where a flow share is required.

### D.8 Statistics for gates

- For n independent Bernoulli draws with failure rate p, P(X ≤ c) = Σ_{i=0}^{c} C(n, i) pⁱ (1 − p)^(n − i). With
  zero failures the one-sided 95 % upper bound is 1 − 0.05^(1/n). Apply it per case and draw family.
- Superiority request i uses α_i = 0.05/[i(i + 1)]; the total through K requests is 0.05 K/(K + 1). Requiring every
  required stress to clear is an intersection-union test; register joint power at the actual request index (§32).
  The index i is keyed by `ClaimFamilyId` alone. A changed policy digest, alias, author, checkpoint, comparator or
  analysis is the next request in the same family. For 100 independent exact-size resets, the false-promotion
  probability is 1 − .975¹⁰⁰ = .92048. The family bound is .05 × 100/101 = .049505 without independence
  (ADJ-E1-13, PX-AGG-22).
- Coverage composition (ADJ-E1-14). k independent marginal (1 − β) intervals intersect to joint coverage (1 − β)^k:
  .95¹⁰⁰ = .0059205 (KA-AGG-31). A `SetCoverageReceipt` needs a simultaneous construction, an explicit allocation
  (Bonferroni β/k) or a validated joint model, or else it records `ConditionalOnly`. A selection test spending α on
  the same claim composes conservatively as α + β. Exact physical bounds need no β.
- Orthogonal bound statuses (ADJ-E1-14, KA-AGG-32). Routing is derived from feasibility, direction, materiality,
  coverage and numerical proof (§8.4). With `PairedThroughout`, qualified coverage, `VerifiedOuter` and m = $3,
  [1, 4] USD has `Positive` direction and `Unresolved` materiality (`EnclosureUnresolved`). Material superiority
  requires L > m. [1, 2] and [−2, −1] preserve direction with `WithinMargin` materiality (routing `BelowMateriality`).
  [0, 0] is `ExactZero`. An enclosure crossing zero needs opposite-sign feasible witnesses for `FeasibleReversal`.
- Null scope (ADJ-E1-15). For a generator mixture with weights w_r and regime alarm rates a_r, a pooled panel
  estimates Σ w_r a_r. With w = (.98, .02) and a = (.01, .90) that is .0278, and P(X ≤ 80 | n = 2,000, p = .0278) =
  .999309 (KA-AGG-34). The panel earns `AverageUnderGenerator` only. `UniformOverRegisteredRegimes` needs every
  regime to clear on its own. Repeated looks compound: 1 − (1 − a)^n, so 1 − .97¹⁰⁰ = .95245.
- For independent equal clusters of size m with exchangeable within-cluster correlation ρ, N_eff = N/[1 + (m − 1)ρ].
  Use the registered block model when those premises fail. *Why:* more loads in a shared shock add less
  information than the same number of independent loads.
- Paired block inference uses day or shared-shock differences. Freeze the estimand, tail and carryover model or
  washout design before observing outcomes (ADJ-P-7).
