# ADJ — Lead adjudication of cross-examinations X1–X8

Adjudicator: lead operator (Claude; not a pane). Method: read each X disposition table and its decisive premises;
re-run the premises that change a verdict; record the ruling the plan follows. **Rulings override the B-pass text
where they conflict.** Ruling ids `ADJ-X<n>-<k>`; program rulings `ADJ-P-<k>` (§9) amend PLAN_SPINE §S7–§S10.
X5 (B2) and X7 (B8) rulings are at §10 and §11; review-round rulings at §12.

## 0. Premises re-checked by the adjudicator (2026-11-28, ~21:05Z)

| # | Premise | Command / source | Result |
|---|---|---|---|
| R1 | fsci 0.5.1 forces nightly | `git -C frankenscipy show v0.5.1:crates/<c>/src/lib.rs` line 1 | **VERIFIED**: `#![feature(portable_simd)]` unconditional in fsci-stats, fsci-spatial, fsci-linalg; absent in fsci-interpolate and fsci-opt (but interpolate pulls linalg+spatial, X8) |
| R2 | asupersync 0.7.0 itself forces nightly | `git -C asupersync grep '#!\[' v0.7.0 -- src/lib.rs`; `rust-toolchain.toml` | **NOT FORCED**: `src/lib.rs:98` is `cfg_attr(feature = "simd-intrinsics", feature(portable_simd))`; repo pins `nightly-2026-08-31` (lint reproducibility). Stable build of slim+process **[U]** until witnessed |
| R3 | matdb v2+ rejects `constitutive-v1` | `frankensim@1db0c11699 matdb_pack.rs` ≈1485–1505 | **VERIFIED**: mixed profiles refused; v≥2 accepts only material/interface profiles |
| R4 | fnx 0.4.1 lacks safety commit | `git -C franken_networkx merge-base --is-ancestor 23519093f v0.4.1` | **VERIFIED** (exit 1): lift `network_simplex_int.rs @ 16d42659c`, not the crates.io release |
| R5 | FA intake buffer | `franken_accounting@455fd0fd crates/fa-cli/src/intake.rs:19` | **VERIFIED** `BUFFER_BYTES = 8192`; the 128-row/9,409-byte overflow (B8) is accepted as DERIVATION pending a measured fixture at the pin |
| R6 | DOT lane volume | m/(1+(m−1)ρ), ρ = .05 | **VERIFIED**: 25/mo → 11.36 eff/mo (204.5 @18 mo, 272.7 @24 mo); 50/mo → 260.9 / 347.8; 341 in 24 mo needs ≥ 47 qualifying items every month |
| R7 | Market gate power | exact binomial | **VERIFIED**: P(Bin(24, .75) ≥ 20) = 0.2466; P(Bin(8, .6) ≥ 6) = 0.3154 |
| R8 | Exploit-battery bounds | 1 − 0.05^(1/n) | **VERIFIED**: 0/20 → 13.91 % per-case upper bound; 0/59 → 4.95 % |
| R9 | Bridge formula | W = 500[LN/(N−1) + 12N + 36] | **VERIFIED**: (3, 9 ft) = 42,750 lb, FHWA table 42,500 (table truncates), B4 rounds to 43,000 (false legal); (4, 36 ft) = 66,000 lb but 23 CFR 658.17(e) permits 68,000 for two consecutive tandems ≥ 36 ft apart |
| R10 | Licence rider scope | `git -C asupersync show v0.7.0:LICENSE` lines 18–39 | **VERIFIED**: no rights to Restricted Parties (OpenAI, Anthropic, affiliates and anyone acting on their behalf) absent the licensor's express prior written permission; "use" includes executing, benchmarking, testing and incorporation into an "evaluation harness" |
| R11 | Whiten mass error | three independent reruns (X1, X2, X8) of `b1_whiten_circuit_test.py` | **VERIFIED** 28.2799 % / 21.3351 % missing mass at the adapter boundary; explicit bypass restores parity (≤ 2.9e−14 tph) |
| R12 | TxDOT CRSQC vs BRSQC divergence | X1 corrected probe (program-appropriate columns, Tables 1–9 only) | **CORRECTED**: 57/65 RSLA, 50/65 RSMD, **54/65** RSAI, 64/65 differ on any (B1's probe let Table 11 overwrite two keys; B1 printed 55) |

## X1 (cod_1, Codex) on B1 — substrate, FrankenSim, naming

Dispositions accepted: H-B1-A UPHOLD (KILL); H-B1-B UPHOLD (KILL); **H-B1-C RESURRECT (local-first subcase)** — a local
typed aggdb pack plus compiled oracle surveys carry the early analog while rights, TSV and native qualification
are open; the upstream feeder stays a separate, owner-routed path. H-B1-D AMEND (candidate until runtime and format
witnesses pass). H-B1-E UPHOLD (KILL; out-of-process oracle preserved).

- **ADJ-X1-1 (format).** aggdb ships as a v3 `material-tsv-v1` pack **plus** a separate v1 `constitutive-v1` pack,
  linked by a bundle manifest (R3). One lawful positive pack and wrong-program / missing-axis negatives are compiled
  and read back (claim ids, values, units, refusals) before any bulk authoring (GATE-MATDB-01).
- **ADJ-X1-2 (catalogue identity).** Every TxDOT-derived card carries issuer, program, table, column, method
  edition, string producer and material codes, publication/validity date and the per-property project flag. The
  `agency_catalog_program` axis is mandatory (R12). Method precision is never lot uncertainty. CoTE stays refused for
  numeric use until its reporting unit is confirmed (OPEN-MATDB-1, FQUARRY-REF-204).
- **ADJ-X1-3 (admission witness).** INT-AS-001 is strengthened: a normal command reaches `Cx` and records a
  cancellation/obligation outcome; the lab worker asserts effect order, root-last journal and exactly one durable
  event through retry; a native process timeout/reap and a lost-ack-after-commit exact retry are exercised. A lexical
  call site alone never admits a Consume row.
- **ADJ-X1-4 (wire integrity).** A digest-valid object is not enough: exchange objects bind schema, length, purpose,
  evidence cutoff, parent head, producer and source access; promotion is compare-and-set or single-writer root-last;
  decoders refuse a `true` no-claim flag and ambiguous records.
- **ADJ-X1-5 (lifts).** Lifts are registered as complete dependency closures at exact pins with hashes and rights
  (e.g. `fs-ivl/src/expansion.rs` needs `fs_math::eft`), re-tested on every pin change.
- **ADJ-X1-6 (Whiten).** The own Whiten adapter (explicit fresh-feed bypass, `circuit.rs` escape trick, finite
  nonnegative ordered inputs, operating-envelope checks) is a **candidate T1 at M2**, promoted only on a supported
  decision or feasibility flip within a paired compute budget. Mass closure never proves capacity.
- **ADJ-X1-7 (geo).** M0–M1 compile one bounded external-producer case through the oracle lane; no native GIS crate
  before a qualified use. Vehicle legality is never encoded as a gross-weight integer (axle/span, turn, posting,
  permit scope and validity are separate facts).

## X2 (cod_2, Codex) on B5 — wedge, data lane, pre-mortem

Dispositions accepted: H-B5-A UPHOLD (DOWNGRADE → M2 target); H-B5-B UPHOLD (KILL spatial twin first; keep a thin tabular
source spine); H-B5-C AMEND (synthetic core is the fallback, with an independent mirror and clock); H-B5-D UPHOLD
(KILL forecast-first); **H-B5-E AMEND** (seam-first synthetic loop with dated evidence milestones).

- **ADJ-X2-1 (one trace first).** The M1 wedge exit is one frozen, signed, end-to-end trace — Tally reconciliation →
  slate LP → feasible load reservation → dispatch fulfilment → receipt → independent verifier — through the sealer
  process identity with an active `Cx` call site. Product and decision paths are added only as each is witnessed.
- **ADJ-X2-2 (analog grounding).** PA DEP's 15.3 st per reported work-hour is a labour-productivity ratio on annual
  output, not a plant rate (1.5 Mst/yr at that ratio needs ≈ 98,000 labour-hours). `Analog-Limestone-01` is
  specified as a joint plant / labour / dispatch envelope (plant hours, staffing, payload 24–25 st, dry basis); PA
  and VA/OK figures are weak conditional priors (multiple families), never calibrated site truth. The 6.8× limestone
  p90/p10 spread stands as FACT under its grouping (n = 123), and kills point-estimate site twins.
- **ADJ-X2-3 (known answers).** Each `KA-AGG-nn` is re-derived from its source line (KA-01…07 inputs mismatch DR1;
  KA-04's source is decided from DR1:335 before freezing), mutated, and asserted on conservation and effect. DR1's
  quarry NPV is **$104.07M** with day-zero development (E020); $114.07M is a labelled diagnostic.
- **ADJ-X2-4 (mirror).** Week-1 mirror is a thin priority list with explicit `live`, `archived-substitute` and
  `unavailable` statuses and schema/retrieval receipts (three B5 routes returned 404). Raw fetch stays outside the
  agent CLI (`fquarry-mirror`, own account).
- **ADJ-X2-5 (export differencing).** Confidentiality checks run on joint releases and derived outputs: two
  aggregates that both pass a ≥ 3-operation floor can reveal a fourth by subtraction. Tier manifests are per artifact
  and operation, checked transitively.
- **ADJ-X2-6 (gates).** BL-01's power is reported for the actual request index under α spending (0.807 at request one,
  0.31 at request ten for 200 clusters, δ = 0.20); CAL reruns draw on a reserved lifetime error budget; PX states its
  denominator; ROBOT/AGENT gates release each measured criterion separately; VALIDITY-01 (N = 12) is **exploratory**
  (Pearson vs Spearman and target mismatch); M2–M4 flagship promotions are evidence-contingent, not date-guaranteed.
- **ADJ-X2-7 (kills).** KILL-FCST-1's 150–340 band gets a rule (claim held `pending` against the registered target;
  the lane is dropped only when its information trajectory fails); KILL-FRANCHISE-1 adds a registered rank/feasibility
  flip rule; KILL-GYM-SEAL stops affected promotions immediately.

## X3 (agy_1, Gemini) on B3 — gym

Dispositions accepted: H-B3-A UPHOLD (KILL; cite the mining `seed_root()` exposure and multi-clock probing, drop the
strawman); H-B3-B AMEND; H-B3-C UPHOLD; H-B3-D AMEND (see ADJ-P-6 for the lane ruling, which **rejects** X3's claim
that the DOT lane is the sole powered lane); H-B3-E AMEND.

- **ADJ-X3-1 (joint power budget).** M1 confirmation carries at most **5–7 active required stresses** (an IUT over
  k = 17 needs 7,684–28,322 arms, 19–242 CPU-h, per X3 `[A2]`); requests declare arms and CPU caps from B2's measured
  ms/day; one-sided α_i = 0.05/[i(i+1)] for superiority, fixed denominators.
- **ADJ-X3-2 (evidence value).** DecisionCards report prior-free minimax regret and flip margins; EVSI is reported
  only with a registered prior interval and test accuracy, else `EvsiIndeterminate` (an imperfect test can have zero
  value: EVSI = $0 at accuracy ≤ 85.7 % or prior ≤ 0.24 on the §3.5 fixture). GATE-EVIDENCE is stratified (≥ 3
  ambiguous cards resolved).
- **ADJ-X3-3 (market wall in the gym).** **One agent-controlled firm per run.** Cross-firm live production or
  dispatch seats are killed (tacit output-withholding path). Rivals are frozen synthetic policies; multi-agent mode
  exists only for desks inside one firm.
- **ADJ-X3-4 (exploit battery).** PX is 0/20 at M0 (regression; ≤ 13.9 % per-case bound) and **0/59** for any M1+
  confirmation claim (≤ 4.95 %), R8.
- **ADJ-X3-5 (Franchise season).** Franchise-horizon marks (two-fold spreads, E658) are DecisionCard content, never a
  scored season result, until a registered terminal-mark rule survives KILL-FRANCHISE-1.
- **ADJ-X3-6 (dispatch estimand).** The primary dispatch estimand is physical (minutes per load and offered load
  served); cash is secondary at a registered truck-hour rate with $50 / $71.57 (ATRI, E679) / $120 sensitivity.
- **ADJ-X3-7 (sealer custody).** The sealer custody rule names both platforms: Linux CI (separate uid, no shared
  group, sealed directory 0700) and macOS (`launchd` daemon under its own user); GATE-SEAL-01 attacks both.
- Not adopted: X3's "7-flag NoClaimFlags" (no source for the two extra flags; see ADJ-P-10).

## X4 (agy_2, Gemini) on B4 — markets, pricing, logistics

Dispositions accepted: H-B4-A UPHOLD (DOWNGRADE; reachability is the baseline after bridge-formula parity); H-B4-B AMEND;
H-B4-C UPHOLD (KILL local elasticity/rival strategy from public aggregates); **H-B4-D split** — D1 SURVIVE
(feasibility, routing, dispatch, cost-floor screening) and **D2 DOWNGRADE** (above-floor pricing: bounds and abstention
until controlled own-price variation exists); DES-B4-8a **KILL** (M2 eight-quarter gate: infeasible by month 12, no
free metro-quarter volume series, 31.5 % false-pass, R7).

- **ADJ-X4-1 (legal payload oracle).** Bridge-formula code matches the FHWA Bridge Table (truncate, R9) and the 23 CFR
  658.17(e) 68,000-lb consecutive-tandem exception and grandfather rules; state tables are dated rows; a false-legal
  route is a hard-fail fixture.
- **ADJ-X4-2 (solvers).** Integer network simplex lifted at `16d42659c` (R4) for pure networks; dense `linprog` only
  for tiny LPs and oracles (a 30-day FA-1 instance needs ≈ 5.1 GiB dense, X4 `[G]`); sparse PDLP admitted only with
  primal repair and an independent feasibility check; the continuous LP gap (≤ 1e−4) is reported separately from
  truckload-rounding gap.
- **ADJ-X4-3 (market gate).** The 20/30 sign test is replaced by paired economic value with non-inferiority against
  status quo and α spending (the sign test passes −$0.27/st average loss; power 0.247 at 24 actionable, R7). Abstention
  counts as abstention, never as a win or loss.
- **ADJ-X4-4 (FA-1 ceilings).** The $240k / $600k / $360k-per-year fixture ceilings are reported at $50, $71.57 and
  $120 per truck-hour and with corridor contraction coupled to volume loss; at $120/h the queue lever is $864k/yr and
  outranks price. No lever ranking is stated from one rate.
- **ADJ-X4-5 (DOT tabulations).** Bid-tab joins used for pricing context require ≥ 3 non-own bidders per item-letting
  cell; vertical-integration firewall between owned downstream plants and the merchant desk (FA-4).
- **ADJ-X4-6 (money fields).** B4 emits `FreightRole {Principal, Agent}`, `CarrierRelationship`,
  `ControlTransferPoint`, `TransferTitleCutoff`, delivery sales tax and rebate-cliff branches (outside the linear LP)
  for B8.

## X6 (cod_3, Codex) on B6 — national and metro twin

Dispositions accepted: H-B6-A UPHOLD (KILL); H-B6-B DOWNGRADE (scenario feature only until support-aligned transfer);
H-B6-C AMEND (candidate graph plus independent segment certificates); **H-B6-D DOWNGRADE** (conditional bounds kept;
default decision engine gated — per-world recourse can invert a verified sign).

- **ADJ-X6-1 (time).** Every observation carries validity interval, first-availability time and recording time;
  late recoveries are marked retrospective and never score as prospective.
- **ADJ-X6-2 (identity).** Candidate recall is audited before relation grades; blocking adds county, vicinity and
  alias fallbacks; grades are relation- and time-specific; portable plants get one allocation per concurrent operating
  interval (two sequential hosts can share a quarter).
- **ADJ-X6-3 (observation operators).** Sold-or-used, extraction, capacity and spare output are separate operators;
  hours→mass models freeze a no-hours and an hours baseline first; fitted MSHA hours score only on new vintages.
- **ADJ-X6-4 (validation corpus).** R8 anchors B4 (price ranks), B8 (fuel), B11 (water) and B12 (employment) are
  monitors/diagnostics, not gates; B1–B3 tolerances test publisher reconciliation, not physical output; issuer
  volume/ASP gates freeze the metric basis and perimeter per filing (reported $22.41 vs organic $23.48, E018).
- **ADJ-X6-5 (twin gates).** The M2 transfer gate (25/30) is **pending** (≤ 3 jurisdictions available); route gates
  score physical, legal, eligible and operable labels separately; a documented unknown is never a verified positive;
  each support (site, county, metro, state) is promoted independently.
- **ADJ-X6-6 (DFW pilot).** DFW stays the first metro; freeze candidate, eligibility and service scores; no complete
  2026 coverage claim; the Denison terminal case is a blind-discovery test, not a delivered-contract fact.

## X8 (cod_4, Codex) on B7 — agency, assurance, surface, obligations

Dispositions accepted: H-B7-A UPHOLD (KILL); H-B7-B UPHOLD (DOWNGRADE); H-B7-C UPHOLD (DOWNGRADE); **H-B7-D AMEND**;
H-B7-E UPHOLD (KILL).

- **ADJ-X8-1 (effect identity).** Admission keys on a **domain effect key** (business identity of the stock, slot or
  obligation), not the request id; coupled debits in one cut are admitted jointly; reservation, custody and
  settlement are separate states; a 60-st promise and shipment consume the same 60 st once (fixture).
- **ADJ-X8-2 (arbiter gate).** Registered trace, oracle, tails and strata; a 95/100 headline cannot mask a 0/5
  stratum; fallback to disjoint or parent operation is pre-named.
- **ADJ-X8-3 (witness).** Forecast and receipt witnesses use an independent expected roster, dual time bounds and
  pre-capture-omission and early-publication tests; a valid hash chain over a reporter-chosen prefix is not coverage.
- **ADJ-X8-4 (obligations).** Obligation records are effective-dated and known-at scoped; same-outfall rows with
  different monitoring locations or limit sets both survive with their own limit type; a new operator at the same
  site inherits only what the instrument says.
- **ADJ-X8-5 (field import).** Field batches require correction and coverage proof (sequence gaps, reissued
  tickets); the first adapter is an independent metrology export (tickets + belt scale), not ERP.

## 9. Program rulings (amend PLAN_SPINE)

- **ADJ-P-1 (crate atlas; X1, X2, X3, X8 converge).** M0 main = **7 packages**: `fquarry-wire` (thin std+serde,
  shared by all closures), `fquarry-core` (ids, units, time, money, refusal, kernelctl, data_contract, and a
  `contract` module with Claim/measurand/absence/UU/guards and authority types — split to `fquarry-claim` only when a
  second consumer warrants), `fquarry-ledger`, `fquarry-runtime`, `fquarry-sealer` (own package and binary, own OS
  user; seeds and truth), `fquarry-verify` (std-only, independent trust scope), `fquarry-cli`. M1 adds
  `fquarry-materials` (single owner of qualification, methods, specs, aggdb), `fquarry-plant`, `fquarry-tally`,
  `fquarry-market`, `fquarry-gym` → **12**. B2/B4 seams are modules. Ingest through M1 = `fquarry-mirror` (bin) +
  `fquarry-ingest`; `fquarry-geo` is not created before a qualified use (oracle lane only, ADJ-X1-7). A package is
  never evidence of a seal: GATE-SEAL-01 needs a positive replay and a denied-read witness.
- **ADJ-P-2 (toolchain; R1, R2).** Main targets stable Rust; fsci-stats/spatial/linalg (unconditional
  `portable_simd`) and fsci-interpolate (pulls both) live in the `oracle` closure through M1; small statistical
  kernels (binomial bounds, α spending, WLS) are owned and compared against SciPy there. Admitting a nightly-only
  crate into main needs an ADR pinning `nightly-2026-08-31`. GATE-SUB-STABLE-01: asupersync `=0.7.0` slim+process
  builds on stable for both targets (fallback: pinned nightly, recorded).
- **ADJ-P-3 (closures).** Closures are created when an admitted consumer needs them, each with its per-target graph,
  feature union and source digests recorded (FTUI's optional executor edge enables runtime defaults: check the whole
  effective feature union). fsqlite stays isolated; replace the "0.6.0 converges" bet with a proof of one runtime id
  on an actual release.
- **ADJ-P-4 (authority vocabulary; X1, X2, X3, X8).** `PolicyArtifact` freezes a policy; `ConfirmationRequest`
  freezes an evaluation protocol; `Receipt` records an evaluation; `DecisionCard` (one schema, owned by
  `fquarry-core::contract`, `fquarry-decide` at M2) explains bounded alternatives; `Charter`, `Mandate` and
  `PlanOfRecord` carry authority. A digest, score or card confers zero side-effect authority. One typed id namespace;
  same-clock multi-desk deltas commit atomically in the single company cell.
- **ADJ-P-5 (money seam; X1, X2, X4, X8).** One business effect is posted once. B2 supplies custody-linked
  dry/wet quantities; B4 supplies customer charge, freight billing, carrier settlement and internal legs (ADJ-X4-6);
  B8 owns classification, inventory cost/NRV, cutoff, principal/agent presentation and eliminations. The FA bridge is
  a prepared → reviewed → sent → committed-or-unknown slot with immutable retry; KAT-16 carries a measured positive
  small feed and byte/row refusals at the pin (R5).
- **ADJ-P-6 (real-world forecast lane; X1, X2, X3, X8 vs X3).** Day-1 registered tape over **monitor lanes**:
  USGS quarterly state × commodity (sold or used), BLS WPU1321, MSHA hours (new vintages only), issuer quarterly
  shipments and ASP at the exact metric basis. DOT letting items (`RL-AGG-04`) are a **Contract-measurand lane** that
  starts as a monitor until item grain, cluster count and ρ are measured (R6: 341 effective in 24 months needs ≥ 47
  qualifying items/month at ρ = .05). No milestone promises a powered skill claim; skill stays `pending` until a
  registered design's information trajectory reaches its target. **No public lane supports a claim about quarry
  operating or management skill** (installed-bid prices are not FOB, E872–E873). X3's "sole powered lane" is
  rejected on R6.
- **ADJ-P-7 (power conventions).** One registered tail per lane (one-sided α_i for superiority claims); inference on
  day or shared-shock blocks with carryover handling; the FA-1 dispatch pilot reads 12.80 / 48.36 shipping days at
  ICC .05 / .20 (238 effective loads, two-sided α₁ = .025 as computed; 197 effective loads one-sided) — the plan quotes
  the design actually registered.
- **ADJ-P-8 (market wall).** INV-P8 stands and gains: one agent-controlled firm per gym run (ADJ-X3-3); ≥ 3 non-own
  bidders before bid-tab joins (ADJ-X4-5); provenance tags checked upstream and on derived outputs, not by field-name
  scrub; human publication review for any external artefact.
- **ADJ-P-9 (licence rider; R10).** GATE-LIC-01 is evaluated per actual build, export and evaluation workflow, against
  the actual actor, beneficiary and access. OPEN-LIC-1 (owner = licensor; deadline M0): whether evaluating
  Restricted-Party-hosted models (Anthropic, OpenAI) in the gym is permitted. **Fail-closed default: such evaluation
  runs are not admitted** (`FQUARRY-REF-269`); model brand or process placement does not resolve it.
- **ADJ-P-10 (no-claim flags).** Five flags stand (B1, B7). A sixth, `competition_law_clearance_claim`, is added
  provisionally because pricing and M&A verbs exist (X4 DES-B4-6); P04 (ETH) confirms or removes it.
- **ADJ-P-11 (refusal renumbering).** B5's circular-validation code moves from 303 to **270** (303 is B7's
  `MandateUnavailable`); B5's 701 keeps its number in the 700 market-wall block.
- **ADJ-P-12 (wedge fidelity).** M1 plant = B2 T0 regime-conditioned slates and the campaign LP; T1 (Whiten, screens)
  at M2 by promotion; T2 (bins, ponds, outages) only where timing reverses a decision.

## 10. X5 (agy_1, Gemini) on B2 — deposit, plant and product state

Premises re-checked (~21:15Z): `python3 -I deliverables/scripts/x5_b2_audit.py` reproduces the compute stress table
(paired single-site campaign 38.8 min on 12 performance cores, 160.7 min under load, 682.7 min if every day promotes
to T2; FA-2 233 min; FA-4 777 min) → **VERIFIED**. `sysctl` on the build host: 36 logical CPUs = 12 performance + 24
efficiency → B2's 32-worker envelope is **WRONG** for a shared host. Gate arithmetic: 0.99^72 = 0.485 per archetype,
0.235 for two → the `0/72 × 2` gate kills a 99 %-accurate rule 76.5 % of the time; P(≤ 1 miss in 100 | 0.5 %) = 0.910
per archetype (0.828 joint) and P(≤ 1 | 5 %) = 0.037 (0.0014 joint) → **VERIFIED**.

Dispositions accepted: H-B2-A UPHOLD (KILL; fixed-regime control baseline); H-B2-B UPHOLD (KILL; block-vs-bench geology
evaluated separately at M3); H-B2-C UPHOLD (KILL; T2 only as targeted stress oracle and shadow replay);
**H-B2-D RESURRECT** (empirical feasible sets with refusal and evidence purchase, plus conserved parcels and ordered
sub-day windows, are the M0–M1 co-primary posture); **H-B2-E DOWNGRADE (narrowed)** — parcels and conditioned slates
stay; automatic T0 → T1 → T2 promotion is deferred to M2–M3 behind an explicit bound operator.

- **ADJ-X5-1 (posture).** M0–M1 plant state = support-typed parcels + regime-conditioned slates (T0) + H-B2-D
  feasible sets with typed refusal and costed evidence purchase. Consistent with ADJ-P-12.
- **ADJ-X5-2 (promotion gate).** Replace `0/72 × 2` with **≤ 1 miss in 100 per archetype** (joint power 0.828 at a
  0.5 % miss rate; joint false pass 0.14 % at 5 %) or a registered e-process; FA-1 at M2, FA-3 at M3.
- **ADJ-X5-3 (reconciliation).** Nonlinear (Jacobian) WLS on raw wet mass, moisture, volume and density with full
  shared-bias covariance (block-diagonal misses the shared bias, p = 0.0022 in the fixture); `I ≥ 0` constrained
  solution with a boundary test (an empty pile otherwise reconciles to −491.78 dry st); paired `(wet_st, dry_st)`
  outputs; mining's 128/64 limits lifted as tested code, not re-derived.
- **ADJ-X5-4 (LP).** M0 known answers add Case D (negative base value) and Case E (degenerate duals: π⁺ = $0 ≠ π⁻ =
  $1,950 per plant-hour); one-sided duals are reported at degeneracy; stock is indexed by lot with lot → SKU flows.
  M0–M1 solver = exact small LP owned in main (std-only), oracled by HiGHS; fsci-opt stays in the oracle closure
  (nightly + Rayon, ADJ-P-2); sparse PDLP only with repair (ADJ-X4-2).
- **ADJ-X5-5 (compute).** Budgets are stated for the actual host (12 P-cores, shared) with a load factor; T2 is
  confined to single-site Dispatch/Campaign stress; an M1 microbenchmark gate fixes CPU s per plant-day per tier.
- **ADJ-X5-6 (physics and data).** `G_sb,SSD` uses M_SSD in its numerator; D4791 flat/elongated carries mass and count
  bases; segregation variance by deposition method on `PileLayer`; particle shape follows the last processing stage
  (VSI); blast carries PPV/air-blast/setback limits as constraints and the PA explosives prior (p50 0.650 lb/st,
  n = 139) as a weak prior; the two dead FHWA URLs are replaced or marked [U].
- **ADJ-X5-7 (custody seam).** `CustodyTransferEvent` carries `as_weighed_wet_st`, `moisture_claim`,
  `reconciled_dry_st`, `lot_id`, `origin_entity_id`, `stripping_phase_tag`, plus `normal_capacity_hours` and
  `actual_hours` for idle-capacity absorption; it is the single B2 → B4 → B8 hand-off (ADJ-P-5). Qualification types
  live in `fquarry-core::contract` from M0; logic in `fquarry-materials` from M1 (ADJ-P-1 stands).

## 11. X7 (agy_2, Gemini) on B8 — money, capital, reserves

Premises re-checked (~21:18Z): `python3 -I deliverables/scripts/x7_agy2_b8_audit.py` (writes only under the pane's
scratch directory on the SSD) against the existing `franken_accounting/target/debug/fa` reproduces: 111 minimal rows
= 8,168 B accepted (exit 0); 112 and 128 rows refused `FA-REF-192` (exit 3); 129 rows a usage error; dimension
`location` unregistered (exit 2), `region` valid; self-review refused `FA-REF-111` (exit 7); `commit --plan` without
the feed's grant tuple refused `FA-REF-034` (exit 6) and accepted with `--grant read --grant post`; lost-ack recovery
after a grant rotation refused `FA-REF-034` (exit 6) while the read side reports "already recorded … at sequence n" →
**VERIFIED for that binary**. Caveat: that binary is built from a working tree that differs from the pin `455fd0fd`
(the repository carries uncommitted changes from other work); the bridge fixtures are re-measured on a build of the
pinned commit (GATE-FA-01). KAT-04: `Fraction(22000, 1653) × (−940)` = −$12,510.59 exact chain; `13.309 × (−940)` =
−$12,510.46 literal → **both VERIFIED**.

Dispositions accepted: H-B8-A UPHOLD (KILL; definition-typed `PublishedMetric` bounds only); H-B8-B UPHOLD (KILL);
**H-B8-C AMEND** (a pure-Rust deterministic accounting fold is mandatory inside multi-world gym scoring, labelled
`NotBookedInFA`; FA subprocesses would need ≈ 557,056 calls ≈ 65,733 CPU-s per confirmation); H-B8-D AMEND (primary
architecture with the amendments below).

- **ADJ-X7-1 (bridge protocol).** `PostSlot` persists the grant tuple used for the plan; exact-plan recovery uses the
  same capability; a rotated grant goes through read-side intent lookup ("already recorded at sequence n") and
  reconciliation, never a blind re-post (exit 9 semantics). KAT-16 = 111-row positive, 112-row refusal, `region` not
  `location`, self-review refusal, missing-grant refusal, lost-ack recovery — at the pin build. B1's "128-row accept"
  is replaced. Upstream ask: rotation-safe recovery of a recorded plan.
- **ADJ-X7-2 (two accounting paths).** In-gym: pure-Rust fold over EconomicEvents (`NotBookedInFA`), oracled against
  FA on sampled worlds. Book of record (Shadow, audit, conformance, M4 company tier): FA subprocess receipts only.
- **ADJ-X7-3 (tax).** A `SeveranceTrigger` enum (extraction, transport from site, sale, first of transport or sale);
  Minnesota's aggregate tax is withheld until material is transported from the extraction site or sold, whichever
  first (Minn. Stat. §298.75 subd. 2, per X7; the lead did not re-fetch → [U] until the M0 tax-pack source check).
  X7's California base correction (product + max(0, billed freight − carrier cost)) and the restored R4 items (CAMT,
  §468 reclamation reserve, §263A, §§616/617/291(b), Florida Lake Belt) enter the tax pack as OPEN rows, each needing a
  primary-source anchor before its KAT is frozen.
- **ADJ-X7-4 (KAT-04).** Tested both ways: exact chain from KAT-02 and literal standalone input.
- **ADJ-X7-5 (EVSI).** Exact Bayes with the P(+) denominator (B8's script omitted it: +36.4 % at prior 0.30).
- **ADJ-X7-6 (DecisionCard).** Strict universal dominance (`min_s Δ_s > 0`) paralyses (B8's PERMIT MASK fixture:
  neither invest nor do-nothing is robust). One card: minimax regret + flip margins + optional registered robust set,
  `WorldRef`, no-claim flags and the authority receipt reference (ADJ-P-4, ADJ-X3-2). Capital candidates compared on a
  common horizon (equivalent annual amount or replacement cycle, closure cash included).
- **ADJ-X7-7 (reserves).** Layer-5 (economic) revisions feed prospective unit-of-production depletion and an ASC 360
  impairment trigger scoped to the market graph.
- **ADJ-X7-8 (milestones).** M0: KAT battery incl. KAT-16 at the pin build. M1: bridge spike in
  `fquarry-runtime::fa_bridge` (subprocess fixtures, no operator). M2–M3: operator two-period tie-out in Shadow
  (tenant-gated). M4: `fquarry-fa-bridge` crate and book-of-record status.
- **ADJ-X7-9 (types).** `UnitRate` (exact rational, sub-cent), `FreightLegClass` (inbound yard freight is never double
  counted), `MoistureBasisBridge`, `TaxPropertyId`, `CustomerProjectId`, `SurveyPostingGate` (no posting of a survey
  adjustment inside measurement noise — the same rule as B2's no-plug).

## 12. Review-round rulings (R1)

Rulings made while integrating plan-review round 1 (`planning/review/`). Same force as the rulings above.

- **ADJ-R1-1 (bridge-table rounding; narrows R9 and ADJ-X4-1).** "Truncates" was shorthand. FHWA's Bridge Formula
  Weights table rounds the raw value W = 500 [LN/(N − 1) + 12N + 36] lb to the nearest 500 lb, with exact ties
  rounded down. Recomputed: (3 axles, 9 ft) raw 42,750 → table 42,500 lb (a tie); (4 axles, 20 ft) raw 55,333⅓ →
  table 55,500 lb (rounded up, so blanket truncation would be wrong). GATE-HAUL-01 parity exercises both directions.
  The 23 CFR 658.17(e) consecutive-tandem exception (34,000 lb each at a span of at least 36 ft; raw formula 66,000 lb)
  stands. Anchors: FHWA Bridge Formula Weights table and footnote 1; 23 CFR 658.17 (both cited by R1-cod_4-12,
  accessed 2026-11-28).
- **ADJ-R1-2 (milestone exits are stage rows).** Milestone exit scope is the explicit gate-stage register in §45.3,
  not the first milestone mentioned beside a gate. Treatments are `exit`, `capability` and `monitor`. A fallback
  narrows scope through its own receipt and never converts a failed stage into a pass. The assembler lints the
  register against the part registers.
- **ADJ-R1-3 (`PassSelfVerified` kept).** `GateVerdict` has five states: `Pass` (verifier only, with an independent
  rerun), `PassSelfVerified` (the producer's own passing check; the gate stays open), `Fail`, `Pending` and
  `Ineligible`. Only `Pass` counts toward a stage. This keeps P5 §32.9, P6A §36 and P7 §40.5 consistent and keeps
  mining lesson L5 visible to agents.

## 13. External deep-review rulings (E1)

Rulings made on `planning/review/EXT1_deep_review.md` (an external model's review of the 10,878-line plan build, 55
items, eight flagship programs; SHA-256 of the copy `7fcdcbb3…aedbe`). The owner directed that all of it be reflected.
Premises were re-checked against the current parts (11,826 lines) and recomputed:
- Whiten two-bin: p = (200/3, 100/3), total 100. Wrong-direction recurrence: 250/3.
- 1 − .975¹⁰⁰ = .92048; .05·100/101 = .049505; .95¹⁰⁰ = .0059205.
- The 2,000-world gate at a .0278 pooled rate passes with probability .999309; 1 − .97¹⁰⁰ = .95245.
- Prior-free test example: regrets $10/$60, $110 with the test vs $200 without. Randomized: 1/7, $171.4286 vs $98.
- 50 mm × 10 ha × 0.8 = 4,000 m³. $128.6M / 226.8M st = $0.5670/st.
- FrankenSim `1db0c11699` and FA `455fd0fd` exist as local commits but are on no remote branch (unpushed).

A04 (exact JSON codec) was already closed by P2 §12.4 (R2/R3). Everything else was live. Same force as the rulings
above; where an E1 ruling and an earlier ruling conflict, the E1 ruling names the amendment.

**Physical state and plant**
- **ADJ-E1-01 (crusher order; P01).** `SizeGridSpec` stays ascending externally. Breakage to equal or smaller
  classes makes B upper triangular in that order. Solvers either back-substitute upward or apply a recorded
  decreasing-diameter permutation, solve, and map back; the bypass stays explicit. KA-AGG-14 is the exact two-bin
  fixture (B = [[1, ½], [0, ½]], C = diag(¼, ⅘), f = (0, 100)): p = (200/3, 100/3); the reversed recurrence gives
  250/3 and must fail. It also covers class reordering, trapped classes and a dense-oracle comparison.
- **ADJ-E1-02 (equipment envelopes; P02).** A handbook statement ("0 % −5 mm, ≤ 3 % moisture") is an edition-scoped
  vendor recommendation for its named application. `EquipmentOperatingEnvelope` distinguishes mechanical hard
  limits, supported empirical envelopes and vendor recommendations. Only the first two can refuse; the third
  bounds a scenario.
- **ADJ-E1-03 (property mixture laws; P03).** Each property key declares a `MixtureLaw` and its support. Measured
  component mass (C117 washed fines, measured clay mass) is extensive on a compatible dry denominator. Sand
  Equivalent, plasticity, MBV and other response indices are non-additive by default. They are predicted only by
  an admitted blend-response model inside its witnessed envelope, or measured by a blend test. A category label never
  selects linear averaging. KA-AGG-15: a 60/40 C117 blend gives 14 %, and the same blend on SE must refuse to
  average.
- **ADJ-E1-04 (blast certificates; P04).** A typed `BlastRuleMethod` union replaces scalar fields:
  - a derived `ChargeWindowCertificate` binding the timing and charge record ("any rolling 8-ms period" for the
    synthetic coal-rule reference);
  - an `AirblastMeasurementBasis` (cutoff, weighting, response, calibration);
  - per-axis PPV and frequency evidence;
  - the controlled-area geometry;
  - method-specific authorization (a fitted curve never authorizes itself).
  KA-AGG-16 covers two individually acceptable charges 4 ms apart that fail together. The coal rule stays a
  synthetic reference, not quarry law.
- **ADJ-E1-05 (site water and clarification; P05, P06).** Water becomes a coupled site system:
  - `SiteWaterNetwork`: catchments, stage–storage, sumps, pumps and outages, segregation, evaporation and seepage,
    dated withdrawal and discharge permissions, and structural inflow scenarios.
  - A `WashTreatmentEnvelope` for clarification: suspended-fines classes, settling response, hydraulic loading,
    short-circuiting, return quality, flocculant, and filter or thickener cycles.
  A coarse bounded model suffices for the first site. Fixtures: the 4,000 m³ storm against 2,000 m³ of headroom; equal
  pond volumes with different settling states.
  It is staged with the M2 FA-1 wet recipe and M3 FA-3 (GATE-WASH-02, new).
- **ADJ-E1-06 (realizable campaigns; P07).** A mode-transition automaton (initial configuration, legal
  transitions, occupancy, transient disposition, minimum campaign) binds every LP solution before it becomes an
  executable campaign. Duals are labelled "of the relaxation" or "of the fixed admitted sequence". KA-AGG-17 covers the
  8-hour shift with a 2-hour changeover: 600 st realizable, not 800 st.
- **ADJ-E1-07 (reclaimable stock; P08).** `ReclaimableInventoryView` (layers, faces, access path, loader rates,
  rehandle destinations, holds) is separate from physical balance. Campaign and dispatch constrain both. KA-AGG-18: 100 st
  buried under 50 st cannot serve an immediate promise without a feasible rehandle.
- **ADJ-E1-08 (future production vs release; P09).** Three objects share one business-effect identity:
  - `ProductionCapabilityCertificate`;
  - a capacity-backed `ConditionalPromise` (sequence, assay and acceptance lead times, expiry, fallback);
  - `LotReleaseCertificate`.
  A future lot never counts as passed. KA-AGG-19 covers a pending assay, two promises on one future capacity and a late
  assay.
- **ADJ-E1-09 (material state; P10).** Shared streams carry an admitted `MaterialStateDescriptor`: shape and texture
  statistics by size class, material fractions, and absorbed/free/slurry water. `Unknown` is allowed. A stage
  label is provenance, not a shape measurement.
- **ADJ-E1-10 (global conservation; P11).** Custody quantities are exact integer mass quanta, so no tolerance
  applies to them. Physics solvers carry a signed `NumericalConservationAccount` per component, path and episode,
  with a global bound, and close it before custody promotion. A tolerated residual is never sellable stock.
  PX-AGG-23 is the max-event-count policy that tries to mint mass.
- **ADJ-E1-11 (reserve bridge; P12).** `ReserveBridgeSnapshot` binds the same `FeasibleScheduleRef` as capital
  valuation. Layers 5–7 are conditional views of a joint schedule and never independent percentage deductions.
- **ADJ-E1-12 (royalty denominator, slate; P13).**
  - Royalty: company-wide $0.567/shipped st. A leased-ton rate needs the matched royalty-bearing share s:
    $0.567/s, a sensitivity only ($2.835 at s = .20, $0.945 at .60).
  - The "5 % moisture/loss" slate bucket is split into a named dry destination and water, or kept only as an
    ambiguous reported example.

**Inference, evidence and gym**
- **ADJ-E1-13 (claim family; I01).** `ClaimFamilyId` is the sole key of lifetime α spending, in §§11, 32, 40,
  App. D and the registry. A policy digest, alias, author, checkpoint, comparator or analysis never resets it. §40.7
  uses E1's replacement sentence. PX-AGG-22 is the digest-reset attack.
- **ADJ-E1-14 (two certificates, orthogonal status; I02, I07).**
  - `BoundReceipt` carries a `NumericalProofReceipt` (what was proved over the declared set) and a
    `SetCoverageReceipt` (target, level, assumptions, joint construction, expiry, decisions sharing the budget).
    Exact physical bounds need no α.
  - Dispositions become orthogonal fields (Feasibility, Direction, Materiality, Coverage, NumericalProof). The
    compact enum is derived from them for routing. [1, 4] at m = 3 is "positive, materiality unresolved".
  - Material-superiority promotion still needs L > m.
- **ADJ-E1-15 (null scope; I03).**
  - Every monitor and null gate registers a `NullFamilySpec` and an `AlarmEventSpec` (horizon, filtration,
    stopping, alarm event) and one scope: `AverageUnderGenerator`, `UniformOverRegisteredRegimes` or
    `UniformOverNullFamily`.
  - An e-process records its construction and its proof obligation over every admitted null.
  - The rare-regime mixture (98 % at .01, 2 % at .90) earns only `AverageUnderGenerator`.
- **ADJ-E1-16 (uncertainty root and evidence relations; I04, I05).**
  - "Exactly one `UuTerm`" becomes exactly one validated `UncertaintySpecRef` root. It owns a graph of components,
    shared latents, coupling constraints, structural alternatives and a declared residual term. Flip margins
    become derived views of a `DecisionBoundary`.
  - Full provenance, active numerical influence, access/use restrictions and execution authority are four
    separate relations. Evidential strength comes from a registered derivation, not a total order of class labels.
  - INV-CLAIM-1 uses E1's replacement sentence.
- **ADJ-E1-17 (confidentiality conjunction; I06).** `ConfidentialityRule` becomes a canonical
  `ConfidentialityPredicateSet`: a conjunction of typed predicates with support, authority and release context, held
  per column or record with an artifact summary. Joining two inputs takes the union of their predicates.
  Satisfying one predicate never discharges another.
- **ADJ-E1-18 (evidence-value criterion; I08).** `EvidenceValueCriterion::{BayesExpected,
  MinimaxExpectedRegret, WorstRealization}` is registered per card. "EVSI" names only the Bayesian case; the
  prior-free result is "regret reduction". The I08 example is a known answer (KA-AGG-26).
- **ADJ-E1-19 (coherent histories and regimes; I09, I13).**
  - Robust and multistage optimizers register `AmbiguitySemantics`: persistent latents, transitions,
    conditioning, and precommitment vs reoptimization. A rectangular extension is deliberate and disclosed.
  - Long-horizon worlds carry a `RegimePathSpec` shared across every affected site, cell, water constraint and node.
    It is never resampled at annual close.
  - KA-AGG-27 is the (0,10)/(10,0) case: cost 10, not 20.
- **ADJ-E1-20 (selection-aware calibration; I10).** Calibration and promotion supports name the action-selection
  rule, protected economic strata and tail. Results are reported on the full roster and on the frozen policy's
  selected cohort, with a width control. No unrestricted conditional-coverage promise is made.
- **ADJ-E1-21 (typed lineage; I11).** Lineage edges carry a `LineageRole`: exact arithmetic dependency, estimator
  input, shared measurement error, shared sampling unit, common physical driver or metadata-only. Arithmetic
  feedback still disqualifies an independent test. A witnessed residual (Y = X + Z, scored on Z) can have its own
  validation contract.
- **ADJ-E1-22 (tenant-private calibration; I14; amends RISK-09's mitigation).** World kind and confidentiality
  compartment are separate axes: `Sim` means counterfactual, not public. An admitted tenant-local `TwinCalibration`
  purpose may use that tenant's authorized evidence in a restricted simulator. Fitted parameters, embeddings, seeds
  and results are restricted derivatives. Public generators stay public-only, and nothing is reused across tenants.
  RISK-09's mitigation now reads "no tenant data in public or cross-tenant generators".

**Commercial, accounting, enterprise**
- **ADJ-E1-23 (coverage statement; B01).** §1.3 uses E1's wording: no public federal dataset comprehensively and
  consistently observes those site variables. Add the observation class `IssuerPropertyDisclosure` (S-K 1304
  property tables and technical reports) at property support, with its selection, basis and vintage.
- **ADJ-E1-24 (deal clean room; B02; amends NONGOAL-3).**
  - NONGOAL-3 becomes "collecting or using non-public competitor information outside an admitted transaction
    clean room".
  - `DealCleanRoom` is a confidentiality predicate and compartment with: transaction id, source right, task,
    membership, independent identity/process/storage, reviewed outputs only, expiry and disposal.
  - It stays disabled until counsel disposition OPEN-CAP-4 (owner + counsel, M4, default disabled).
  - An own transaction with a competitor is an own fact for its stated purpose.
- **ADJ-E1-25 (driver legality; B03).** A tour certificate binds vehicle and route legality, return, and the
  driver's `DriverDutyState`, qualification and dated rule applicability (FMCSA part 395 edition frozen at pack
  admission). Changing the truck never resets duty. Missing contractor duty state is conditional, never assumed
  fresh. It is staged as GATE-HAUL-02 (new), M1 exit on the wedge's tour path.
- **ADJ-E1-26 (jurisdiction; B04).** A `JurisdictionAssessment` over activity × workplace × operator × equipment
  × phase × date chooses the packs: surface or underground MSHA, OSHA or state plan, road, rail and marine. The
  OSHA/MSHA agreement boundary applies. Worker training and contractor evidence (Parts 46/48) are distinct from asset
  availability. A portable-crusher move triggers reassessment.
- **ADJ-E1-27 (receivables; B05).** `ReceivableClaim` carries GrossDue, Disputed, CollectibleEstimate,
  BookedAllowance and cash, plus a common-risk debtor group. The lifecycle covers disputes, short-pays, security and
  lien deadlines, insolvency and recovery. Gym continuation marks never hold doubtful receivables at face value.
  GATE-MKT-03 (new) is an M2 capability.
- **ADJ-E1-28 (quality incidents; B06).** `QualityIncident` and `AffectedPopulation` are derived from parcel
  genealogy: suspected, supported and excluded. Return, rework, replacement, credit, claim and insurance are new
  physical or economic events; the original release record stays. GATE-QUAL-03 (new) is an M2 capability.
- **ADJ-E1-29 (survey estimation vs accounting; B07; amends ADJ-X7's `SurveyPostingGate` wording).**
  - Clause 8 of E1 is adopted. Quantity estimation, physical loss attribution, valuation, recognition and posting
    have separate dispositions.
  - `ResidualAttributionGate` decides attribution.
  - A controller-approved estimate revision may move the books with its own evidence and policy.
  - A noise-only residual never creates a named loss or plug, and changing α alone never changes the books.
- **ADJ-E1-30 (commercial package; B08).** The floor applies to an admitted `CommercialDecisionPackage`
  (coupled lines, all-or-none or contingent terms, horizon, campaign, outside option), not to a line. Line
  economics are explanation only.
- **ADJ-E1-31 (estimand admission and evaluation design; B09, B15; amends ADJ-P-6's scope sentence and P01 §2.3).**
  - No general pricing, reserve or capital *skill* claim is admitted on the horizon. A narrow estimand can be
    admitted through an `EstimandAdmission`: intervention, authority, unit, horizon, assignment, interference,
    counterfactual and information target.
  - Every evaluation binds `EvaluationDesign::{SimulatorPairedContrast, ObservationalConcordance,
    OperatorRandomizedTrial, QualifiedQuasiExperiment}`. Operator studies use a `CausalStudySpec` and issue a
    `CausalEvidenceCard`. People implement; the collector records assignment and adherence (NONGOAL-1 holds).
  - The 13/49-day dispatch figures are planning sensitivities until a study design is qualified. GATE-STUDY-01
    (new, area STUDY) has an M2 capability (simulated recovery, confounding exposure) and an M3 capability
    (prospective, tenant-gated).
- **ADJ-E1-32 (procurement; B10).** A procurement domain (area PROC): request, commitment, arrival, partial
  acceptance, quality hold, invoice, three-way discrepancy, settlement and return. It feeds maintenance availability
  and liquidity, and one commitment can serve only one plan. GATE-PROC-01 (new) is an M2 capability.
- **ADJ-E1-33 (downstream performance; B11).** A purpose-limited `DownstreamPerformanceContract` couples the slate to
  the receiving mix's supported response and total functional cost. Customer value, producer capture and resource
  use are reported separately. GATE-QUAL-02 (new) has an M3 synthetic-panel capability and an M4 capability on
  authorized local data.
- **ADJ-E1-34 (capital portfolio and topology; B12).** Capital candidates form a dependency hypergraph
  (prerequisites, exclusion, shared costs and caps, crews, permits, financing dates, abandonment) on one external
  cash ledger and one shared scenario path. A timeout yields a feasible incumbent and a bound. GATE-CAP-03 (new)
  is an M4 capability.
- **ADJ-E1-35 (accounting policy oracle; B13).** An independently prepared `AccountingPolicyOracle` starts from
  contracts, tickets, custody, invoices and instruments. Its result fields are separate: completeness,
  classification, arithmetic, bridge identity, booking and consolidation. A wrong but balanced classification must
  fail it while FA parity passes (KAT-AGG-17). GATE-ACCT-03 (new) is an M1 exit on the wedge's events.
- **ADJ-E1-36 (FA population manifest; B14).** Evaluate FA's native `external_subledger` manifest as a candidate
  under the qualified pin before building any outer protocol. UA-FA asks distinguish source-observed,
  API-reachable, runtime-witnessed and missing.

**Architecture and delivery**
- **ADJ-E1-37 (bead graph and registry inventory; A01, A02).**
  - A milestone bundle aggregates receipts and produces none. BD-044's GATE-SCOPE-01 M1 and verifier stages move
    to a producer bead, and the generator fails on a self-edge.
  - Appendix H.1 lists every registry, including `m0_week1_mirror.toml` and the basename-only ones
    (`forecast_lanes`, `witness_policy`, `power_register`, `distribution_targets`). The assembler fails on any
    unregistered `registries/*.toml` path or registry basename.
- **ADJ-E1-38 (evidence bundle; A03).**
  - A `PlanEvidenceBundle` holds the plan digest, full commit ids, git bundles or archives of unpushed pins,
    locks, feature unions, toolchains, source receipts, research scripts and known-answer artifacts.
  - Each premise is tagged `CheckedAtPinnedSource`, `ObservedWorkingTree`, `ReportedInCompanion` or
    `NotReproducedHere`.
  - OPEN-PROG-3 (owner, M0, default archive): push the FrankenSim and FA pin commits, or ship them only as bundle
    archives. GATE-VERIFY-04 (new) is an M0 exit: a clean-host reproduction resolves every pin.
- **ADJ-E1-39 (storage durability; A05).** A `StorageDurabilityProfile` per admitted filesystem and backend names
  the barriers, the acknowledgement point and the failure classes (process crash, kernel crash, power loss,
  ENOSPC, I/O error, corruption, disk loss).
  - Restore, checkpoints, pinned-root-aware GC and authorized payload deletion (with tombstone/proof metadata)
    have defined semantics. Full replay and erasure are never promised together.
  - GATE-LEDGER-03 (new) has an M0 exit (barrier fault injection, failed flush, ENOSPC, restore to a witnessed
    head) and an M1 exit (checkpoint/GC with old cuts; macOS and Linux profiles).
- **ADJ-E1-40 (hiding commitments; A06).** Public commitments to hidden truth, assignment or sensitive
  transcripts are domain-separated randomized commitments, with a fresh randomizer kept in sealer custody.
  Internal digests are never published beside them. PX-AGG-24 is the dictionary attack on two enumerable worlds.
  GATE-SEAL-02 (new) is an M1 exit.
- **ADJ-E1-41 (clean inputs and independence; A07; amends §40.3 "clean checkout at M2").**
  - Admission builds use a clean immutable source tree from M0, with every compile-time input in the manifest.
  - Receipts name which of four properties they claim: independent custody, recomputation, implementation or
    empirical measurement. A UID change supplies custody only.
- **ADJ-E1-42 (parallel kernels; A08).** The serial `max_threads = 1` reference stays. A deterministic
  intra-kernel parallel admission (fixed partitions, reduction trees, proven accumulator range) is optional and
  measured. INT-NUM-001's 1/4/16-thread parity is its test.
- **ADJ-E1-43 (migration and bounded decoding; A09).**
  - Immutable events, versioned interpretations and materialized projections are separate; upcasts are pure and
    never backdate knowledge.
  - Budgets cap encoded and decompressed size, nesting, fan-out, arithmetic work, pivots and same-timestamp
    transitions. A Zeno cascade is a typed fault.
- **ADJ-E1-44 (model-in-the-loop agents; A10).** An `InferencePolicyArtifact` protocol binds the requested model
  and observed service fingerprint, prompts, context construction, memory, tools, randomness and the
  token/call/cost/latency budget. A broker sees only the admitted projection.
  - Recorded responses replay a trace; fresh runs are qualified statistically. An endpoint change is a new policy
    version within the same claim family.
  - KILL-PROG-LIC applies. GATE-GYM-08 (new) has an M3 capability (protocol, canaries) and an M4 capability
    (confirmation).
- **ADJ-E1-45 (fictional multi-firm research; A11; narrows ADJ-P-8).** One agent-controlled firm per run governs
  operator-benchmark runs. A `SyntheticMultiFirmResearch` lane, with no real identities, no tenant data and no route
  to tenant or commercial decisions, may run adapting rivals for research. Its claims and authority are separate.
  Publication follows the ADJ-P-8 review and OPEN-PROG-1. GATE-GYM-09 (new) is an M4 capability.
- **ADJ-E1-46 (service objectives; A12).** A `ServiceObjective` registry covers ticket-to-cut lag, dispatch
  comparison p95, replan time, staleness by decision, worlds per core-hour, storage per site-year and restore time.
  Thresholds come from decision deadlines measured at M1. Every query exposes its committed head and observation
  freshness. Offline collection resumes without double posting.
- **ADJ-E1-47 (vertical slices, partner program, delivered capability; A13).**
  - Five executable slices run from M0: source → claim; parcel → custody and cash; corrected ticket → custody and
    cash; decision → counterexample and evidence request; one sealed paired trial.
  - The operator data-access program starts at M0 (export examples, join keys, grant template, partner milestone),
    under OPEN-PROG-2.
  - Every milestone reports the job a person and a fresh agent can complete. Crate caps remain GATE-SCOPE-01
    ceilings.
- **ADJ-E1-48 (runner; A14).** No GitHub Actions workflows. Builds go through `rch` workers and releases through
  `dsr`, and receipts name the runner, host and toolchain. The plan says "verification runner", not CI.

**Flagship programs and the integrated season**
- **ADJ-E1-49 (flagship programs FP-1…FP-8; new ID family; amends spine §S3).** FA-1…FA-5 stay as archetypes.
  FP-n are cross-archetype capability programs, each entering through its own typed acceptance receipt:

  | Program | Capability | Milestones |
  |---|---|---|
  | FP-1 | private operator twin (`TwinCalibration`) | M2 synthetic tenant; M3 real tenant |
  | FP-2 | operator-run studies (GATE-STUDY-01) | — |
  | FP-3 | downstream functional performance (GATE-QUAL-02) | — |
  | FP-4 | evidence procurement and design (GATE-DEC-02, new, M2 capability) | — |
  | FP-5 | process topology with capital portfolio (GATE-CAP-03) | — |
  | FP-6 | model-in-the-loop confirmation (GATE-GYM-08) | — |
  | FP-7 | circular materials enterprise (GATE-PLANT-04, new, M4 capability) | — |
  | FP-8 | decision cockpit (GATE-SURF-03, new) | M1 read-only v0 views from the CLI query layer (no new main crate); M2 cards; M3 TUI |

  FP-1's gate is GATE-FIELD-01 (new), with an M2 and an M3 capability.
- **ADJ-E1-50 (integrated acceptance season; positive paths).**
  - The twelve-episode season of E1 §VI is a gym season, GATE-GYM-07 (new). It has an M2 capability (the
    episodes admitted by then) and an M3 capability (all twelve).
  - Every key refusal path has a matching positive case.
  - Useful decision completion is scored beside invalid-action and unsupported-claim rates.
  - A policy that refuses every profitable feasible action fails the season.
