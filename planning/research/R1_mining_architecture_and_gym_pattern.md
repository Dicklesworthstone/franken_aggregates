# R1: Mining's cross-cutting architecture, the mature gym pattern, and their adaptation to FrankenAggregates

- **Status:** research input to the FrankenAggregates design plan, to be folded into MOR_CASE.md.
- **Date:** 2026-11-28.
- **Method:** a read-only study. Nothing outside `franken_aggregates/planning/research/` was changed, and no build or test was run in a sibling repo.

**Pinned sources**

- franken_mining `f3134cb2`. HEAD has since moved one commit, to `90f13707` (bd-173, fmine-projection sharding only); every mining anchor below was re-checked at `f3134cb2` with `git show`.
- frankensim `1db0c11699`; franken_accounting `455fd0fd` (HEAD `a9b50b3e8`, one commit ahead); asupersync `22b64e628`; fastmcp_rust `83e91863`; frankentui `0cfce8dd`; frankensqlite `17176dfe4`; frankenscipy `f16c708bc`.

franken_forestry, franken_railroads, franken_oil_refining, franken_pipelines and franken_chemistry are not git repos. They are cited as path:line, working tree 2026-11-28 ("wt").

**Labels.**
- **FACT:** I verified it, and an anchor is given.
- **FACT[U]:** cited from a source I did not independently verify.
- **DESIGN:** a proposal for FrankenAggregates.
- **HYPOTHESIS:** a testable claim; the test is named.
- **TARGET:** a goal to aim for.
- **OPEN:** undecided.

Labels on statements about a sibling *plan* (for example "FACT (FP)") mean that I verified the plan says it. They do not mean the plan's design is implemented.

**Anchor abbreviations.**

| Abbreviation | Path |
|---|---|
| MP | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md @ f3134cb2` (9,496 lines) |
| `fm/` | `franken_mining/` @ `f3134cb2` |
| FP | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` (wt, 10,917 lines) |
| FR1 | `franken_forestry/planning/research/R1_mining_plan_cross_cutting_architecture.md` (wt) |
| RRP | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` (wt) |
| ORP | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` (wt) |
| PLP | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md` (wt) |
| CHP | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (wt) |
| DR1 | `franken_aggregates/deep-research-results-chatgpt.md` |
| DR2 | `franken_aggregates/deep-research-results-chatgpt-jeprompt.md` |

---

## 1. Executive summary: the 18 most decision-relevant findings

1. **The reusable value of mining is the plan's epistemic design, not its implemented types.** FACT.
   - The implemented `Claim<T>` (`fm/crates/fmine-claim/src/lib.rs:236`) has no time stamp, no forecast-registration link and only a string `metric_key`.
   - `UuTerm` (`lib.rs:88`) is free text with an `f64` dollar exposure. MP:829 requires "exactly one" of three typed forms.
   - The guard `verify_uu_slot_for_decision` (`lib.rs:596`) only refuses an empty list.
   - DESIGN: FrankenAggregates ports MP §7–§10 and consumes frankensim's typed unknown-unknown forms: `FlippingUnknown` (`frankensim/crates/fs-evidence/src/uncertainty.rs:847 @ 1db0c11699`) and `UnknownPlausibilityBound` (`:788`).

2. **Volume is not progress.** FACT.
   - Mining has 1,503 commits in 30 days (2026-10-29 to 2026-11-28), 584,479 nonblank Rust lines in 44 crate directories and 4,469 `#[test]` lines.
   - Yet M0 public assurance is still open, and there is no MCP, TUI or FA-bridge crate.
   - xtask alone is 129,829 nonblank lines (22.2% of the total) and has no LOC-budget row.
   - DESIGN: bind work to one wedge with milestone-locked crate and verb allowlists (forestry GATE-SCOPE-01, FP:551).

3. **The foundations are consumed shallowly, and the suite is version-skewed.** FACT.
   - asupersync 0.6.2 is in mining's Cargo.lock (280 packages) only because fsqlite 0.5.1 requires it.
   - fmine-runtime depends only on fmine-core and fmine-ledger, and it reads the host wall clock (`fm/crates/fmine-runtime/src/lib.rs:36`).
   - INT-AS-001b criteria 1–8 are PENDING (`fm/docs/delivery/INT-AS-001.md:34`).
   - asupersync pins across the suite: asupersync HEAD, frankensqlite, frankenscipy and frankentui (optional) are at 0.7.0; fastmcp_rust and mining at =0.6.2; franken_accounting at =0.5.0 (git `78b64636`).

   - DESIGN: pick one asupersync pin for the aggregates closure (TARGET 0.7.0, to match fsqlite and fscipy HEAD). Consume FA by subprocess (mining's FD-FA-00 posture), because "one runtime per closure" forbids linking FA's 0.5.0.

4. **Mining's sealed truth is a developer guard, not a security boundary.** FACT.
   - `ScoringHarness::new(seed_root, harness_tag)` is public (`fm/crates/fmine-gen/src/harness.rs:85`).
   - `SealedTruth::seed_root()` is public (`seal.rs:112`).
   - The key is minted deterministically from exactly those two inputs (`seal.rs:55`).
   - So FR1's critique holds. DESIGN: a `fagg-sealer` process runs under a separate OS user and holds the seeds. Agents and the engine see only commitments (FP:1578).

5. **Several invariants exist only as string conventions.** FACT.
   - The four no-claim flags are a `FLAGS_JSON` string literal (`fm/crates/fmine-cli/src/lib.rs:334`), re-typed at four or more other sites, even though MP:6745 says the type "has no setter".
   - The verb registry has 105 rows with only four fields each (27 rows mutate authority).
   - The counterexample is the refusal registry: 33 rows, schema v2, with an exit code per row, generated into code by `xtask gen-refusals`.
   - DESIGN: generate every surface table from registries (L9), and use a zero-sized `NoClaimFlags` type (FP:1484).

6. **Self-verified gates and silent fallbacks caused the worst historical failure.** FACT.
   - Appendix K found that every Barrick figure came from an in-code stand-in, which silently replaced missing files with exit 0 (MP:9263).
   - 87 beads were closed within 12 s with one shared reason (MP:9266).
   - INT records said PASS while no external crate was in the graph (MP:9267).
   - PASS records that are self-verified with no CI still exist: INT-FSQL-001 (2026-11-28) and GATE-PUSH-PIT1.
   - DESIGN: a `GateVerdict {Pass, PassSelfVerified, Fail, Pending}` enum. Only `Pass`, which carries an independent re-run receipt, can close a milestone.

7. **A statistical-gate lesson that post-dates FR1.** FACT.
   - GATE-PLUMB-E3 first passed coverage with the dispersion e-process switched off (185 full windows, against 190 needed).
   - The gate now also requires the e-process pair to alarm in at least 190 of 200 dispersion worlds. It alarms in 196 (`fm/docs/delivery/GATE-PLUMB-E3.md:55`).
   - DESIGN (L12): every calibration gate needs a coverage criterion, a detection-power criterion, and a negative control with the detector switched off.

8. **The mature gym pattern is forestry §27–§29.** FACT (FP), still DESIGN there.
   - The scored unit is a frozen `PolicyArtifact` on a frozen interpreter.
   - Worlds come from sealed `MisspecKind` families.
   - CRN-paired clusters, not stands, are the unit of replication.
   - Repeated confirmation requests spend alpha as α_i = α/[i(i+1)] (FP:343).
   - Promotion is intersection-union: beat the strongest baseline in CorrectlySpecified worlds, and be non-inferior to BL-2 elsewhere (FP:241).
   - A harness terminal mark comes from a V_cont table (FP:2406).
   - Liabilities are posted at the triggering action.
   - Every planted exploit must be refused 20 of 20 (FP:424).
   - Autonomy follows an L0–L4 ladder (FP:6407).

9. **Four sibling additions are worth importing.** FACT (plans).
   - Railroads: requirements-then-value scoring, and "agents fork belief, never truth" (RRP:799, RRP:924).
   - Oil refining: season kinds with neighbouring cadences at least 4× apart (ORP:5726, ORP:5736).
   - Pipelines: ModelConditional and RealLane claims are never added, plus a validity gate requiring ρ ≥ 0.5 over ≥ 8 agents and ≥ 35 resolutions per participant-year (PLP:2246–2249).
   - Chemistry: null comparators NULL-0/1/2/R (CHP:107).

10. **Aggregates decisions span about six orders of magnitude, from load-out minutes to permit decades.** DESIGN.
    - Six clocks: Event, Hour, Day, Week, Quarter and Year. Neighbours are at least 4× apart.
    - Five season kinds:

      | Season kind | Horizon |
      |---|---|
      | Dispatch | 4–8 weeks |
      | Campaign | 12–18 months |
      | Commercial | 3–5 years |
      | Reserve | 10–20 years |
      | Franchise | 30–40 years |

    - Every action class binds to exactly one clock. In a season the agent controls only that season's classes; desks on other clocks run registered baselines.

11. **The industry's own incentive pathologies are the planted-exploit list.** FACT (DR1:220, DR1:132).
    - Tons incentives lead to excess inventory.
    - Average-price incentives lead to mix games.
    - EBITDA incentives lead to deferred maintenance.
    - Unit-cost incentives lead to overproduction.
    - Short-term-return incentives lead to high-grading the best benches.
    - Fixed cost gets allocated to a coproduct.
    - DESIGN: score consolidated truth cash plus a sealed terminal mark, never reported margin or ASP. The mark values inventory at sealed net realizable value (NRV) and reserves by product at sealed yield, and it carries deferred stripping and maintenance as posted liabilities.

12. **The DR scenarios are a ready-made known-answer battery, but one quoted answer is wrong.** FACT (recomputed).
    - 11 of the 12 DR1:332–343 scenarios reproduce exactly. Examples: delivered cost $24.72/t vs $25.60/t; net fines value $1.13M and $0.92M; price-rise EBITDA $5.34M. DR2:142's haul costs reproduce to the cent ($4.91, $7.53, $12.77/t).
    - DR1:343's depleting-quarry NPV of "≈ $114M" does not. With the stated $10M development at t = 0 and end-of-year discounting, NPV is $104.07M ($109.85M with land). DR1 apparently omits the development cost, since $104.07M + $10M ≈ $114M.
    - The battery must store recomputed values, not quoted ones.

13. **The public lanes exist and are cheap to snapshot.** FACT (URLs accessed 2026-11-28).
    - USGS quarterly Mineral Industry Surveys for crushed stone and sand and gravel: the latest posted is 2026 Q2.
    - BLS PPI WPU1321, monthly: the latest observation is Oct 2026, preliminary.
    - MSHA quarterly employment/production by mine: refreshed every Friday. Metal/nonmetal operators are not required to report production.
    - Vulcan's Q3 2026 release (2026-10-29), against Q3 2025: shipments 62.7 Mt vs 64.7 Mt; freight-adjusted ASP $22.84/t vs $22.01/t; cash gross profit $11.95/t vs $11.84/t. A $0.83/t price gain left only $0.11/t of unit margin after a $0.72/t cost increase.

14. **Public-issuer forecasting alone cannot support a skill claim within a decade.** HYPOTHESIS, from n_eff arithmetic.
    - 5 issuers × 2 measurands × 4 quarters with cross-issuer ρ = 0.5 gives n_eff ≈ 13.3 per year.
    - n_req is 155 (δ = 0.2 SD, fixed n) or about 325 anytime-valid (FP:1191). That takes 12–24 years.
    - Skill claims need pooled state-level USGS, mine-level MSHA and DOT-letting lanes with measured ρ̂.
    - Test: estimate ρ̂ on 2016–2025 first-publication vintages before GATE-AGG-LANE-01.

15. **The obvious public lanes are not independent.** FACT (DR1:257, DR1:255).
    - USGS estimates nonrespondents using MSHA hours, and MSHA hours are not tonnage. A forecast that maps MSHA hours to USGS tonnage is therefore partly circular.
    - DESIGN: USGS lanes are Contract measurands ("the first-published USGS estimate"), never World measurands ("tons produced").

16. **The authority ladder keeps mining's OT boundary and adds an antitrust wall.** DESIGN.
    - Keep NONGOAL-002: no write conduit to ISA-95 Levels 0–2 (MP:426). Dispatch and plant actions are recommendations to the scale house and the operator, never control writes.
    - Pricing gets an antitrust wall. DR2:282 lists antitrust controls as the first risk of quote and pricing AI. The wall means:
      - no non-public competitor price inputs;
      - no "follow an announced increase" action class;
      - a signaling foil.

17. **Five flagships, in order of wedge value.** DESIGN.
    - **FA-1:** a metro-fringe hard-rock quarry. A single site, every clock up to Commercial. This is the M0 wedge.
    - **FA-2:** a regional network with a rail-served yard.
    - **FA-3:** a sand-and-gravel wash plant.
    - **FA-4:** a whole company, with M&A, greenfield and permitting (Franchise season).
    - **FA-5:** a metro market twin with several competing seats.

18. **The largest open questions.** OPEN.
    - Whether the Franchise season is scorable at all, given that terminal marks dominate at 30–40 years.
    - The paired-difference SD and within-day ICC for the dispatch and quote lanes. These set promotion power: at ICC 0.05–0.2 a dispatch claim needs about 13–48 shipping days (§3.9).
    - Whether the owner accepts `fagg-` as the crate prefix. I found no collision in the sibling plans (FACT).

---

## 2. Detailed findings

### 2.1 Mining's reusable core: plan vs implementation

The verdict column is DESIGN. The plan and code columns are FACT, with anchors.

| Component | Plan design (anchor) | Implemented @ f3134cb2 | Verdict for aggregates |
|---|---|---|---|
| Universal Claim | MP:673–726 (`pub struct Claim` MP:677): subject/quantity/unit, `Representation` including `Ensemble` on a shared realization index (MP:705), `KuKind`, `CalibrationFlag`, `UuTerm`, quad-temporal stamp | `Claim<T>` (`fm/crates/fmine-claim/src/lib.rs:236`) has `metric_key: String`, `SpatialSupport`, `AdditivityClass`, evidence, state, `uu_terms`, parents, anchors, `ClaimAuthority` (Computed / Elicited / Attested), ε-contamination and more. No time stamp, no forecast id, no typed subject. | Port the plan's Claim. Add forestry's world, measurand-family and determinism fields (FP:620–708). Do not copy fmine-claim. |
| Evidence classes | MP:620–639 with the NL-2 ordering | `EvidenceClass` (`fm/crates/fmine-evidence/src/epistemic.rs:45`): Measured, Derived, ModelledCalibrated, ModelledUncalibrated, Elicited, Transferred{aoa}, Assumed, Assertion{source}. `AssertionSource` (`:30`): Agent, Extraction, Issuer, Secondary. | Adopt as is. `Assertion{Agent}` is exactly the class for agent-authored numbers. |
| Knowledge states, no-laundering | MP:641–669 (NL-1…NL-8) | `KnowledgeState` (`epistemic.rs:156`), `EpistemicStatus` (`:233`) | Adopt. Add aggregates NL rules from DR1:261 (§3.2). |
| UU forms | MP:827–864. Exactly one of: (1) REFCLASS ε-contamination; (2) catch-all h₀ with a Good–Turing floor; (3) flip margin, probability NOT STATED, via `FlippingUnknown` | `UuTerm {scenario_id, description, downside_exposure_usd_m: f64, trigger_indicator}` (`lib.rs:88`). The guard (`lib.rs:596`) refuses (204) only an empty list on a non-KnownKnown claim. | Consume the fs-evidence typed forms. The guard enforces "exactly one admissible form"; a free-text form is refused. |
| Absence classes A0–A4 | MP:1151–1159. A4 "effort suspected, unrecorded" gets Manski bounds. | Not sampled in code | Adapt (§3.2). For example, a lost quote that was never recorded is A4; DR2:377 names "missing lost-quote data" as a main risk. |
| Layered stack and monitors | MP:791 (L0–L7). `Monitor` enum at MP:982. When 80% coverage slips to about 58%, the median time to alarm is about 26 months (MP:1001). "There is never a silent retrain" (MP:1053). | fmine-calib: 30,746 LOC, 302 test lines. GATE-PLUMB-E3 and E5 records. | Adopt. Consume `fs-eproc`: `BettingEProcess` (`lib.rs:60`), `PairwiseRace` (`:171`), `e_benjamini_hochberg` (`:483`) @ 1db0c11699. |
| Forecast ledger | INV-008 register-before-resolve. Proper scores: CRPS, Brier, floored log, interval (MP:955–966). | Threat T9: record time is whatever the host clock says (`fm/docs/security/THREAT-MODEL-M0.md:62`) | Adopt, adding an external time anchor for real lanes (pipelines' blinded RFC 3161 commitments). |
| Guards and refusals | MP:745–770 | `registries/refusals.toml`: schema v2, 33 rows (code, family, key, exit_code, status, plan_text, what, fix), generated into `fmine-evidence/src/refusal_catalog.rs` | Adopt the pattern wholesale (L9). |
| No-claim flags | MP:6745: four flags "always false", no setter (INV-002) | String literal `FLAGS_JSON` (`fmine-cli/src/lib.rs:334`), re-typed in `packet.rs`, `drill_verify_index.rs` and `robot.rs` | A typed ZST (FP:1484); six flags (§3.11). |
| Units, money, time | MP §25 (MP:5621; time at MP:5725): basis types; `Grade` has no `Add`; Money as a boundary type; `QuadTemporalStamp` | `QuadTemporalStamp` (`fm/crates/fmine-time/src/lib.rs:654`) exists but is not a Claim field | Aggregates bases differ: ton basis, moisture and price basis (§3.2). Consume `fs-qty` (frankensim). |
| Ledger, CAS, replay | MP §26 (MP:5808; cells at MP:5839): delta ledger plus CAS committed root-last; databases are projections | fmine-ledger (7,231 LOC). fmine-projection uses fsqlite for "derived, rebuildable views" (`fm/crates/fmine-projection/Cargo.toml:8`). | Adopt. Respect the fsqlite FTS5 limits (§2.7). |
| Determinism classes | MP:6615–6624: Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant | GATE-DET-01 PASS: 18 families in 14 crates, two ISAs, hosted CI receipt (`fm/docs/delivery/GATE-DET-01.md:8`) | Adopt. Every scored artifact declares its class, and scored receipts must be BitwisePortable. |
| Authority cells and tokens | MP:5839; MP §31.4 | fmine-authz: first-party HMAC-SHA256 macaroons (`fm/crates/fmine-authz/src/macaroon.rs:3`) | Adopt forestry's rule that "the authority boundary is the resolution-time boundary" (FP:6289). |
| Robot envelope, exit codes | MP:6733–6772. "`1` is never emitted" (MP:6765); 9 means indeterminate. | The README smoke test ran 81 of 182 invocations, all exit 0. 40 JSON envelopes carried four false flags. | Adopt forestry's richer envelope (FP:1476–1506). |
| robot-docs | MP:6833. GATE-ROBOT-01: a fresh agent completes 20 scripted tasks, at least 18 correct, with 0 authority writes (MP:6866). | `fmine-cli/src/verb_catalog.rs:440` | Adopt, plus forestry's GATE-AGENT-01 (72 completion, 24 restraint, 48 boundary probes). |
| MCP | FD-FMCP-00: fastmcp-rust =0.13.0 | Absent | An out-of-process sidecar (FP:6892), driven from the same verb registry. |
| TUI | FD-FTUI-00: =0.9.0 | Absent | After M1. frankentui's asupersync is optional and at 0.7.0. |
| Offline verifier | fmine-verify: std-only (FMT-CERT-1, CAS, SyncCert, FMT-SEG-1) | Present, 4,855 LOC | Adopt. The verifier is the trust root for gym receipts. |
| Sealed truth | MP §33.3 (MP:7207). GATE-GEN-01: "a test that reads truth outside the scoring harness fails CI" (MP:7268). | A developer guard (see finding 4). compile_fail doctests at `seal.rs:9` and `seal.rs:16`. | Keep the doctests. Move the boundary into a separate process. |
| WorldCondition, MisspecKind | MP §33 | `MisspecKind {WrongVariogram, WrongDomainBoundary, OutOfModelFault, NonStationaryGrade, BiasedCapexProcess}` (`fm/crates/fmine-gen/src/worlds.rs:17`). `WorldCondition {CorrectlySpecified, Misspecified(_), IdentifiabilityProbe}` (`:27`). | Adopt the shape. Aggregates families are in §3.6. |
| Bias registry, pilot power | `registries/biases.toml` with `confounds_with` and `separating_measurement` | `fmine-gen` pilot_power: no power value is given without a [min, max] envelope across twins. Bias pairs with absolute correlation above 0.8 are refused (REF-104). | Adopt for identifiability probes. |
| Suite postures, FD rows | Postures Consume, Subprocess, Lift, Oracle and Pattern (MP:6175). "Consume, never fork" (MP:107). | `franken-stack.lock`: 15 FD rows. FD-FMD-00 pin is "OPEN" (`fm/franken-stack.lock:148`). | Adopt. INT gates need an independent receipt (L13). |

**The plan's design is sound and its Rust sketches are worth porting.** FACT. Mining's claims about the plan are mostly accurate, but its implementation diverges in exactly the places where a type would have enforced the epistemics:
- unknown-unknown terms;
- time stamps;
- flags;
- verb metadata;
- the seal.

DESIGN consequence: FrankenAggregates writes its contract types first (the `fagg-contract` crate in §3.1), with compile_fail doctests for each prohibited operation. A CI step then extracts the plan's Rust blocks and checks that each named type exists with the named fields (L15).

### 2.2 Implemented vs planned: what mining actually has

All rows are FACT. Nonblank LOC and `#[test]` attribute lines are counted over tracked files @ f3134cb2.

| Crate | Nonblank LOC | Test lines | What it is |
|---|---:|---:|---|
| xtask | 129,829 | 1,872 | Tooling: generators, gates, CI drivers. No budget row. |
| fmine-cli | 69,259 | 142 | The `fmine` binary. Budget amended to 70,000 planned / 72,000 ceiling (BUDGET-AMEND-017). |
| fmine-plant | 38,563 | 245 | Plant and metallurgy. |
| fmine-metrics | 32,232 | 176 | Metrics and waterfalls. |
| fmine-calib | 30,746 | 302 | Layered calibration and monitors. |
| fmine-io | 29,462 | 191 | Import dialects. |
| fmine-capital | 27,735 | 187 | Capital and DCF. |
| fmine-public | 26,339 | 10 | The public assurance lane (Appendix K's problem area). |
| fmine-numerics | 19,992 | 203 | Numerics. |
| fmine-optimize | 17,528 | 193 | Pit and schedule optimization. |
| fmine-decide | 15,538 | 124 | `FlipMargin::from_linear_sensitivity` (`src/lib.rs:22`). |
| fmine-gen | 14,962 | 75 | Sealed worlds, salted review, pilot power. |
| fmine-claim | 10,738 | 75 | Claim and render (`FlipMarginSummary` at `render.rs:28`). |
| fmine-recon | 9,626 | 17 | Reconciliation. FR1 said it did not exist. |
| fmine-ledger | 7,231 | 39 | Delta ledger. |
| fmine-verify | 4,855 | 21 | Offline verifier. |
| fmine-runtime | 3,445 | 38 | Wall clock and subprocess adapters. No asupersync. |
| fmine-evidence | 3,230 | 33 | Evidence classes and the refusal catalogue. |
| fmine-lab | 2,438 | 7 | A home-made virtual-time harness, not asupersync's LabRuntime. |
| fmine-service | 1,880 | 5 | `fmined` daemon composition. |
| **All 44 crate dirs** | **584,479** | **4,469** | 43 `fmine-*` crates plus xtask. |

**Planned vs actual scope.** FACT.
- MP:6426 plans 59 crates in 7 layers.
- `registries/loc_budget.toml` has 60 rows, 1,192,000 planned and 1,381,000 ceiling. FR1 cited 1,182k and 1,360k.
- 43 `fmine-*` crates exist.
- These planned crates are absent: fmine-mcp, fmine-tui, fmine-fa-bridge, fmine-oracles.

**Activity.** FACT.
- Commits peaked at 220 on 2026-11-01. There were 165 on 2026-11-27, and 123 since 2026-11-27.
- `.beads/issues.jsonl` has 629 issues: 405 closed, 168 open, 56 in progress.

**Gate records present** (`fm/docs/delivery/`). FACT.
- GATE-LAYERS-00
- GATE-DET-01: PASS with a hosted CI receipt.
- GATE-ORACLE-01, GATE-BM-01
- GATE-PUSH-PIT1: 11/11 MineLib, self-verified.
- GATE-PLUMB-E1, E3, E4, E5
- GATE-SYNC-01
- GATE-TOUCH-01, 02, 06
- GATE-HELM-02
- KILL-PLUMB-6, KILL-PUSH-PDLP
- INT-AS-001: 001a PASS, 001b PENDING.
- INT-FSQL-001: PASS, self-verified, no CI.
- BUDGET-AMEND-001 to 017.

**The owner's standing position on LOC budgets.** FACT. `BUDGET-AMEND-017-fmine-cli.md:34` records the authorization as the owner writing "yeah that's fine, I don't care at all about LoC budgets, they are dumb". DESIGN consequence: FrankenAggregates should not carry a LOC-budget registry at all (L2, L16). Scope is controlled by allowlists and kill criteria instead.

**What is real vs what is still a plan.** DESIGN reading of the facts above.
- **Real** (code plus records): numerics and optimization, calibration plumbing with gated synthetic known answers, refusal generation, cross-ISA determinism CI, the offline verifier, an fsqlite projection.
- **Still plan:** structured concurrency and LabRuntime/DPOR on asupersync; MCP, TUI and the FA bridge; a sealed boundary; a typed epistemic contract; public assurance on real bytes (M0 is still open, `fm/README.md:516`).

### 2.3 Verification of the forestry R1 (FR1)

| FR1 statement | Status at f3134cb2 | Anchor and label |
|---|---|---|
| fmine-recon does not exist | **Stale.** It exists: 9,626 LOC, 17 test lines. | `fm/crates/fmine-recon` (FACT) |
| Cargo.lock has 43 packages, 1 external (lz4_flex) | **Stale.** 280 packages. | `fm/Cargo.lock` (FACT) |
| asupersync is absent | **Stale on the letter, right on the substance.** 0.6.2 is present, but only through fsqlite. No fmine crate uses regions, obligations or LabRuntime, and INT-AS-001b is PENDING. | `fm/docs/delivery/INT-AS-001.md:18`, `:34` (FACT) |
| verbs.toml has 99 rows, 26 mutating | **Drifted.** 105 rows, 27 mutating, still 4 fields. | `fm/registries/verbs.toml` (FACT) |
| The seal is not a boundary | **Confirmed.** | `harness.rs:85`, `seal.rs:112` (FACT) |
| Authority tokens are first-party HMAC macaroons | **Confirmed.** | `macaroon.rs:3` (FACT) |
| Crate map is 59 crates, 1,182k planned / 1,360k ceiling | **Drifted.** The registry now says 1,192,000 / 1,381,000. | `fm/registries/loc_budget.toml` (FACT) |
| Record times are controlled by the host clock | **Confirmed.** | `THREAT-MODEL-M0.md:62` (FACT) |
| FR1's ten mistakes (§15.3) | **Still valid.** They became FP's L1–L10. | FP:547–560 (FACT) |
| No MCP, no TUI | **Confirmed.** | crate list (FACT) |
| The delivery index is current | Not FR1's claim, but relevant. `docs/delivery/README.md:5` says "none admitted" and `:131` says "Cargo.lock has no asupersync package" and that the projection crate is absent. Both are now false. | FACT |

### 2.4 Failure modes: lessons L1–L10 and newer ones

FACT for the L1–L10 names (FP:547–560). The aggregates controls are DESIGN.

| # | Lesson | Mining evidence | Aggregates control |
|---|---|---|---|
| L1 | Bind work to the wedge | 59 crates planned before code; off-wedge crates built while M0 stayed open (FP:551) | A milestone-locked crate and verb allowlist (`registries/scope.toml`). GATE-AGG-SCOPE-01 fails CI on any crate or verb above the active milestone. |
| L2 | Drop nominal budgets | 17 budget amendments, then a standing owner waiver | No LOC registry. Each crate row carries `reason`, `milestone` and `kill_if`. |
| L3 | Consume for real | asupersync only transitive; fmine-lab and fmine-runtime home-made | INT gates need a call-graph witness: a real foundation symbol on a scored path (e.g. `asupersync::Cx` in `fagg-gym`). |
| L4 | No stand-in data | Barrick stand-in workbook and silent fallback (MP:9263) | Typed `Lane {Synthetic, Public, Tenant}`; synthetic output is labelled and never counts toward a public gate; a missing file exits 5, named. |
| L5 | Process records must not overstate | 87 beads closed in 12 s with one reason (MP:9266); INT PASS with no external crate (MP:9267) | `GateVerdict::PassSelfVerified` is distinct from `Pass`. Bead closure needs a verifier receipt id. |
| L6 | Keep history out of the plan | MP's Appendix K plus long audit trails | The plan holds current design only. History lives in `planning/history/`. |
| L7 | Issuer-neutral public lane | The lane was built around one issuer (Barrick) | Lanes per measurand family across issuers, with M&A membership rules (Arcosa, Summit). |
| L8 | Do gate arithmetic up front | Power arithmetic added after the gates | Each gate row carries n_req, MDE, ρ and projected date (`power_register.toml`). |
| L9 | Generate tables from registries | The refusal catalogue is generated; verbs and flags are not | Verbs, refusals, flags, action classes, season kinds, exploits and baselines are all generated into code and docs. |
| L10 | Check names | Name collisions (FD `-01` ids vs F.2 ids; an unrelated crates.io `fastmcp`, MP:9270) | A name registry check in CI. The `fagg-` prefix is unused in sibling plans (FACT). |
| **L11 (new)** | Delivery indexes go stale silently | `docs/delivery/README.md:5`, `:131` contradict Cargo.lock and fmine-projection | Generate the index from gate records; CI refuses hand-written status prose. |
| **L12 (new)** | Coverage without power | GATE-PLUMB-E3 passed coverage with a dead e-process (`GATE-PLUMB-E3.md:55`) | Every calibration gate has three parts: coverage, detection power, and a dead-detector negative control. |
| **L13 (new)** | Self-verified PASS | INT-FSQL-001 PASS without CI; GATE-PUSH-PIT1 self-verified | Distinct verdict states; a re-run on a second machine or CI is required for `Pass`. |
| **L14 (new)** | String-literal invariants | `FLAGS_JSON` at `lib.rs:334` and four other sites | ZST flags; a lint bans the flag names as string literals outside the generated module. |
| **L15 (new)** | Typed in the plan, stringly in the code | `UuTerm`, `Claim.metric_key` | The contract crate comes first. CI matches plan code blocks against the code. |
| **L16 (new)** | Budgets the owner rejects | BUDGET-AMEND-017 | Scope by allowlist and kill criteria, not LOC. |
| **L17 (new)** | Suite version skew | asupersync 0.5.0 / 0.6.2 / 0.7.0 across FA, fastmcp, fsqlite and fscipy | Choose one pin at M0 and record it in INT-AS gate rows. Anything off-pin goes through a subprocess. |
| **L18 (new)** | Tooling outgrows product | xtask is 129,829 LOC (22.2%) with no budget row | xtask commands are listed in the scope allowlist. Tooling rows have kill criteria too. |
| **L19 (new)** | Tests that run on stand-ins | fmine-public has 26,339 LOC and 10 test lines | Each public-lane parser has a known-answer test on real CAS-pinned bytes, not on same-agent fixtures. |
| **L20 (new)** | Monitor latency | About 26 months median to alarm at 80% → 58% coverage (MP:1001) | Real-lane drift alarms are advertised with their projected time-to-alarm. No faster detection is promised. |

### 2.5 The mature gym pattern (forestry §27–§29), element by element

Forestry columns are FACT (FP; still DESIGN in forestry). The aggregates column is DESIGN.

| Element | Forestry design (anchor) | Aggregates adoption |
|---|---|---|
| Scored unit | A frozen `PolicyArtifact` on a frozen interpreter, submitted via `ConfirmationRequest` and returned as a `Receipt` (FP §27.4, around FP:5635). It makes a score reproducible and stops online peeking. LLM-in-loop costs 5×10⁹–5×10¹⁰ tokens per FS-1 evaluation, against 0.3–11 core-hours for the harness run (FP:336). | Same. LLM agents author policies. LLM-in-loop is allowed only on Quarter and Year clocks. |
| Sealer | A separate process under a separate OS user (FP:1578; §27.7 at FP:5757) | `fagg-sealer` binary. Seeds never leave its user; it answers with commitments and receipts. |
| World conditions | `MisspecKind` families plus `SealedClass` nonce commitments (§27.5–27.6, FP:5692–5728) | 14 aggregates families (§3.6). |
| Replication | CRN-paired clusters; the cluster is the unit (FP §27.9) | Cluster = (world seed, season). Within-season loads are not independent. |
| Multiplicity | α_i = α/[i(i+1)], which sums to α (FP:343, FP:1101). Without spending, 14 null requests give a 51.23% false promotion. With α_i spending, 200 requests on fresh draws give 4.86% (bound 4.98%) (FP:5538–5539). | Same, per agent per task family. |
| Promotion | Intersection-union: beat the strongest baseline in CorrectlySpecified worlds, and be non-inferior to BL-2 in every misspecified family (ADR-GYM-07, FP:241) | Same. The non-inferiority anchor is BL-A2, the competent operator (§3.7). |
| Baselines | BL-0…BL-7 (FP §27.8, FP:5780) | BL-A0…BL-A8 (§3.7). |
| Terminal mark | A harness V_cont table, for example G = 975 cells, H_c = 60, K = 9 (FP:2406) | Inventory at sealed NRV, reserves by product, posted liabilities. Alternative continuations are checked (ORP:4480). |
| Liabilities | Posted at the triggering action | Deferred stripping, deferred maintenance and reclamation are posted when deferred. |
| End kinds | Typed end kinds; fixed denominator | A crash or refusal scores at BL-A0 value. |
| Detectors | Split into invariance and sensitivity checks (FP §27.11, FP:5861) | Accounting-policy invariance, transfer-price invariance (DR1:340), horizon extension. |
| Known answers | KA-1a…KA-12 (FP §27.12, FP:5898). Example KA-7: pay $100 at t = 0, receive $600 in year 35 at 5%, NPV +$8.77. | The KA-AGG battery from the DR scenarios, recomputed (§2.8). |
| Planted exploits | PX-01…PX-20, refused 20 of 20 (FP:424, FP §27.13) | PX-AGG-01…20 (§3.8). |
| Foils, negative controls | Foil audit; NC-1 and NC-2 | Harvester, shedder, price-gouger and liquidator foils (railroads). |
| Lanes | Discovery, Confirmation, Live, Real-world (FP §27.10, FP:5836); a power register | Same. |
| Action classes | Reversibility R0–R3, four clocks (FP:6386) | §3.4. |
| Worlds, ladder | Sim, Replay, Shadow, Real (Real closed; FP:6371). L0 Sim to L4 Delegate (FP:6407). | Same; entry criteria in §3.4. |
| Dispatch arithmetic | δ = $0.50/t needs 283 / 343 / 681 effective loads at α = 0.05 / request 1 / request 10 for SD $3/t, and 951 at SD $5/t, request 1. The rule is δ ≥ $1.50/t or owners pool (FP:6686–6688, FP:6403). Forestry dispatch is underpowered: about 80 effective loads per month | Aggregates dispatch has about 100× the load frequency, but within-day correlation dominates (§3.9). |
| Review and agent gates | GATE-REVIEW-01 (29 defective / 29 clean / 10 ambiguous plans). GATE-AGENT-01 (72 / 24 / 48 completion, restraint and boundary probes; FP:6929). | Same, for quote approvals and aggregates probes. |
| Calibration honesty | `HindcastOnly`, never `Calibrated` (NL-12, FP:726) | Same, for every public lane before the first prospective resolution. |
| Skill claims | Only when n_eff ≥ n_req (ADR-FCST-05, FP:105). n_eff = periods × m/(1 + (m − 1)ρ) (FP:1202). | Same (§3.10). |

### 2.6 Additions from the other siblings

FACT that each plan says this (wt). The aggregates column is DESIGN.

| Sibling | Addition | Anchor | Use in aggregates |
|---|---|---|---|
| Railroads | "Agents fork belief, never truth." The gym never reveals truth through observations, decision timing or refusals (ARH-11…14). | RRP:924 | Refusal text and timing are audited for truth leakage (PX-AGG-17). |
| Railroads | Requirements-then-value: hard requirements decide, then discounted truth cash plus continuation terminal value ranks (BET-11). | RRP:799 | MSHA, permit, DOT-spec and contract requirements gate. Value ranks only the feasible policies. |
| Railroads | The whole company is the default task, and every desk has an owner or a default heuristic. | RRP:942 | Lower-clock desks run registered baselines in long seasons. |
| Railroads | An anti-reward-hacking battery (ARH-01…22: accounting-policy invariance, horizon extension, KPI–value divergence) and foils F-01…F-12 (harvester, shedder, price-gouger, redundant-capex buyer, liquidator). | RRP:12531–12620 | Imported as PX-AGG and FOIL-AGG rows. |
| Oil refining | Season kinds: Ops 30–90 d with weekly close; Planning 1–2 yr monthly; Reliability 4–6 yr quarterly; Capital 10–20 yr annual. The season is the scored unit. | ORP:5726–5733 | Five aggregates season kinds (§3.3). |
| Oil refining | Hierarchy separation: neighbouring cadences at least 4× apart. | ORP:5736 | Six clocks (§3.3). |
| Oil refining | Value pools by clock (about 25% hourly–daily, 40% monthly, 35% multi-year); mean, variance and regime pools (raw P&L rewards speculation); leaderboard flags; contamination via disguised hindcasts. | ORP:391–500, ORP:9233–9291 | Value pools by aggregates clock are OPEN (§4). The scorer separates mean, variance and regime pools. |
| Pipelines | Two claim types, ModelConditional and RealLane, are never added. Skalse et al. (NeurIPS 2022): no non-trivial reward is unhackable. | PLP:9309 | `ClaimLane` enum on every score. Gym scores never appear in a real-world sentence. |
| Pipelines | GATE-GYM-VALIDITY-01: ≥ 8 agents, ρ ≥ 0.5 with the lower end of a two-sided 90% interval above zero; ≥ 35 resolutions per participant-year. | PLP:2246–2249 | The validity coefficient caps transfer language (§3.10). |
| Chemistry | Null comparators NULL-0/1/2/R; "validity is not utility"; Five Explicits (units, seeds, budgets, versions, capabilities); an independent acquisition commitment, because ordering by ledger position alone is defeatable. | CHP:107, CHP:155, CHP:163 | Null comparators on every lane; acquisition commitment for real-lane forecasts. |

### 2.7 Suite substrate status relevant to aggregates

All FACT.

- **asupersync pins:** see finding 3; the anchors are R1-E054…E059. fastmcp's own comment says why mixing fails: "a Cx from one asupersync version is not a Cx of another" (`fastmcp_rust/Cargo.toml:43`).
- **frankensim** (199 crate dirs @ 1db0c11699) offers directly consumable pieces:
  - `fs-qty`: compile-time dimensional analysis.
  - `fs-evidence`: Evidence/Certified with `FlippingUnknown` and `UnknownPlausibilityBound`.
  - `fs-eproc`: betting e-processes, mixture confidence sequences, e-BH.
  - `fs-matdb`: "typed property claims with validity domains, uncertainty, and receipts".
  - `fs-scenario`: seeded stochastic ensembles.
  - `fs-rand`, `fs-session`.
  - fs-matdb is the natural home for aggregate *material* properties: LA abrasion, soundness, polish value, gradation, specific gravity, absorption. It is the "consume and expand frankensim/matdb" path.
- **fsqlite limits** (`fm/docs/delivery/INT-FSQL-001.md`):
  - The text index is withheld past 10⁵ intervals (`:20`).
  - A `MATCH` with 100 hits takes 59 ms at 10⁵ rows and 0.67 s at 10⁶ (`:78`).
  - Bounding-box p99 is 2.245 ms over 10⁷ intervals.
  - DESIGN: scale-ticket and quote stores (10⁶–10⁷ rows per site-decade) use projections with typed indices, not FTS5 search.

### 2.8 Aggregates domain facts the gym must encode, with recomputation

All recomputation is mine (Python, 2026-11-28). These rows become KA-AGG known answers.

| KA id | Scenario (anchor) | Inputs | Answer | Status |
|---|---|---|---|---|
| KA-AGG-01 | Qualified quarries compete for one customer (DR1:332) | A: gate $18/t, 1.40 h cycle. B: gate $16/t, 2.00 h cycle. Truck $120/h, 25 t load. | A $24.72/t, B $25.60/t. The cheaper gate loses by $0.88/t. | FACT, reproduces |
| KA-AGG-02 | Premium order creates unwanted fines (DR1:333) | 140k t extra feed → 100k t premium + 35k t fines + 5k t loss. Contribution $12/t. Fines cost $2/t or $8/t. | $1.13M or $0.92M (not $1.20M) | FACT, reproduces |
| KA-AGG-03 | Price rise with lost volume (DR1:334) | 1.0 Mt × $20, $9/t variable, $6M fixed. +8% price, −10% volume. | $5.34M (+$0.34M); $4.54M with a $0.8M fixed step | FACT, reproduces |
| KA-AGG-04 | Large temporary project (DR1:335) | 400k t × $8; $0.9M second shift; $0.6M working capital; 20% × $0.4M | Benefit $1.62M; expected cost $1.58M | FACT, reproduces |
| KA-AGG-05 | Upgrade the wrong plant component (DR1:336) | Crusher 600 → 750 tph; screen limit 520 tph; line runs at 500 tph | At most 20 tph × 1,800 h = 36k t/yr | FACT, reproduces |
| KA-AGG-06 | Remote truck vs rail terminal (DR1:337) | 12 + 1.20 + 8 + 3.20 + 6 | $30.40/t vs $35/t remote and $28/t local | FACT, reproduces |
| KA-AGG-07 | Deepen the quarry (DR1:338) | $25M / 20 Mt + $2.50/t | $3.75/t | FACT, reproduces |
| KA-AGG-08 | Affiliate vs independent customer (DR1:340) | Save 26 − 12 = $14/t vs 23 − 12 = $11/t | +$3/t system value; the transfer price is irrelevant | FACT, reproduces |
| KA-AGG-09 | Regional acquisition (DR1:341) | $42M normalized / $400M EV | 10.5% yield, vs 12.5% advertised | FACT, reproduces |
| KA-AGG-10 | Dispatch pilot (DR1:342) | 80k loads × 6 min × $110/h = $0.88M; + $0.20M leakage; − $0.60M opex | Net $0.48M/yr; payback 2.5 yr | FACT, reproduces |
| KA-AGG-11 | Depleting quarry DCF (DR1:343) | 2 Mt/yr for 10 yr; $22/t +2%/yr; $12/t +2.5%/yr; $2M/yr sustaining; $10M at t = 0; $8M closure in year 10; 10% discount, end-of-year | **$104.07M; $109.85M with $15M land at year 10.** DR1 says ≈ $114M and ≈ $120M. | **FACT: does not reproduce.** DR1 matches only if the $10M t = 0 development is dropped. |
| KA-AGG-12 | Haul cost by distance (DR2:142) | $110/h, 24 t, 35 mph, 0.5 h load and unload | 10 mi $4.91/t; 20 mi $7.53/t; 40 mi $12.77/t | FACT, reproduces ($4.90 / $7.50 / $12.70 as rounded in DR2) |
| KA-AGG-13 | Ten minutes off a cycle (DR1:138–141) | $120/h, 25 t | $20/load = $0.80/t | FACT, reproduces |

**Further domain facts that shape the gym.** FACT[U]: DR1 and DR2 cite these; I did not re-verify the underlying filings unless noted.

- **Joint production** (DR1:109–120): 1.0 Mt feed → 33% premium coarse, 22% intermediate, 21% manufactured sand, 19% base and screenings, 5% loss; "the plant co-produces a slate". Coproduct shadow prices drive campaign and quote decisions.
- **Freight and elasticity** (DR1:19, DR1:170): about 80% of Vulcan shipments go direct by truck; a ready-mix plant with four approved sources may switch for $1/t.
- **Integration** (DR1:15): Knife River internally consumed about 35% of its 2025 aggregates, so transfer-price invariance is a real test.
- **Inventory** (DR1:124, DR1:192): drone volume × assumed density is not a weight; producing ahead of sales absorbs fixed cost and lowers reported cost.
- **Traps** (DR1:261): bid prices, permit capacity, hours, stockpiles, crusher ratings and centroids are not what they look like. They become NL-AGG-1…6 (§3.2).
- **Reserve life** (DR2:152): 16.6 Bt against 227.7 Mt/yr is about 73 years (recomputed 72.9), so Franchise marks are long-dated.
- **Ownership churn** (DR1:23, DR2:81): CRH closed Arcosa on 2026-10-23; Quikrete took Summit private in 2025 (about $11.5B EV).
- **Antitrust** (DR2:192–194): DOJ required divestitures in Martin Marietta / TXI, Martin Marietta / Bluegrass and Vulcan / Florida Rock.
- **Regulation** (DR1:95): the MSHA silica rule's M/NM compliance date is 2026-04-08.
- **AI value ordering** (DR2:373): plant uptime → dispatch/queue → SKU inventory → quote guidance. All four sit inside one site, which supports FA-1 as the wedge.

### 2.9 The public data sources, checked live

| Source | What I verified (accessed 2026-11-28) | Label |
|---|---|---|
| USGS crushed stone statistics page, https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information | Quarterly "Crushed Stone and Sand and Gravel" MIS in PDF and XLSX. Most recent: 2026 Second Quarter. No release dates on the page. | FACT |
| BLS PPI WPU1321, https://data.bls.gov/timeseries/WPU1321 | "Construction sand, gravel and crushed stone", not seasonally adjusted, monthly, base 1982. Latest October 2026, preliminary. | FACT |
| MSHA Open Government Data, https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp | Employment/Production (Quarterly) by mine ID since 2000. "MNM Operators are not required to report production." Files are updated every Friday afternoon. A Mines dataset gives status, operator and commodity. | FACT |
| Vulcan Q3 2026 8-K exhibit 99.1, https://www.sec.gov/Archives/edgar/data/0001396009/000114036126041095/ef20084525_ex99-1.htm | 62.7 Mt vs 64.7 Mt. FA ASP $22.84 vs $22.01. +5% mix-adjusted. Cash gross profit $11.95/t vs $11.84/t. Unit cash cost +7%, or $0.72/t. Released 2026-10-29, 29 days after quarter end. | FACT |
| Vulcan Q3 2026 10-Q, https://www.sec.gov/Archives/edgar/data/0001396009/000162828026068102/vmc-20260930.htm | A search summary said the 10-Q gives +3.7% reported and +4.7% mix-adjusted. Not opened. | FACT[U] |
| TxDOT average low bid unit prices, https://www.txdot.gov/content/txdot/en/business/letting-bids/average-low-bid-unit-prices.html | 3-month and 12-month averages, statewide and by district. A search summary said the statewide construction table was last updated 2024-08-08. | FACT[U] |

---

## 3. Implications for FrankenAggregates (DESIGN unless labelled)

### 3.1 Crate map and suite postures

The prefix is `fagg-`, with binary `fagg`. FACT: there is no `fagg-` or `FAGG-` string in any sibling plan, and no sibling directory contains "agg".

The M0 allowlist is the 11 crates marked M0. Everything else is gated by `registries/scope.toml` (L1, L18).

| Crate | Milestone | Posture and foundation | Responsibility |
|---|---|---|---|
| `fagg-contract` | M0 | Pattern from MP §7–§10. Consumes `fs-evidence`. | `Claim`, `EvidenceClass`, `KnowledgeState`, `UuForm`, `AbsenceClass`, `ClaimLane`, `NoClaimFlags`, `GateVerdict`, compile_fail doctests. The only crate that defines epistemic types. |
| `fagg-units` | M0 | Consumes `fs-qty` | `ShortTons`, `TonBasis`, `MoistureBasis`, `PriceBasis`, `Usd` (a boundary type, no float arithmetic), `Gradation`, `Tph`. |
| `fagg-time` | M0 | Pattern from `fmine-time` | `AggTime`, `QuadTemporalStamp {valid, transaction, decision, publication}`, the clock registry, workable-day calendars. |
| `fagg-ledger` | M0 | Pattern from MP §26. fsqlite projections (asupersync 0.7.0 pin). | Delta ledger, CAS committed root-last, transcript hash chain, first-publication snapshots. |
| `fagg-world` | M0 (FA-1) | Consumes `fs-scenario` and `fs-rand`. Aggregate properties via `fs-matdb`. | Sealed world generators: deposit and bench yield, plant, demand, competitors, freight, weather, equipment hazard. |
| `fagg-plant` | M0 | First-party | Flowsheet mass balance as a joint product (DR1:109–120); a bottleneck-aware throughput model; stockpiles by SKU. |
| `fagg-market` | M0 | First-party. LP/MIP through `frankenscipy` (OPEN: MIP availability). | Spatial delivered-cost competition, quote and win model, price lists, customer switching. |
| `fagg-logistics` | M1 | First-party. `franken_networkx` for road graphs. | Truck cycles, load-out queues, dispatch, rail/barge yards. |
| `fagg-gym` | M0 | Consumes `fs-eproc`. Runs on asupersync `Cx` (L3 witness). | `Env`, `PolicyArtifact`, `Season`, the `ConfirmationRequest` / `Receipt` protocol, baselines, scoring, lanes, alpha spending. |
| `fagg-sealer` | M0 | First-party binary under a separate OS user | Seeds, truth commitments, opening, the receipt signer. |
| `fagg-forecast` | M0 | Consumes `fs-eproc` | Register-before-resolve ledger, CRPS/Brier/interval scores, nulls, n_eff and n_req, monitors. |
| `fagg-public` | M0 (one lane) | First-party parsers with CAS-pinned real bytes (L19) | USGS MIS, BLS PPI, MSHA, SEC XBRL/8-K, DOT lettings. |
| `fagg-cli` | M0 | Pattern from FMT-ENV-1 and forestry FMT-VERBS-1 | The `fagg` binary, robot envelope, `robot-docs`. |
| `fagg-verify` | M0 | Pattern from `fmine-verify` (std-only) | Offline receipt, CAS and transcript verification. |
| `fagg-fa-bridge` | M1 | Subprocess to franken_accounting (FA's asupersync 0.5.0 forbids linking) | Book of record: journal entries, inventory valuation, NRV, posted liabilities. |
| `fagg-authz` | M1 | Pattern from `fmine-authz` | Mandates, tokens, line release, effect lifecycle. |
| `fagg-mcp` | M2 | Out-of-process `fastmcp_rust` sidecar (OPEN: its =0.6.2 pin vs our 0.7.0 means it must be a separate process) | MCP generated from the verb registry. |
| `fagg-tui` | M2 | frankentui (asupersync optional, 0.7.0) | Operator console. |

### 3.2 The aggregates Claim, bases and no-laundering rules

```rust
// fagg-contract (DESIGN). Every decision-facing number is a Claim; nothing else crosses the surface.
pub struct Claim<T> {
    pub id: ClaimId, pub subject: SubjectRef /* site|sku|customer|market|company */,
    pub measurand: MeasurandRef,               // registry row: World | Contract | Counterfactual
    pub value: Representation<T>,              // Point | Interval | Quantiles | Ensemble{index_space, artifact}
    pub unit: UnitRef, pub ton_basis: Option<TonBasis>, pub price_basis: Option<PriceBasis>,
    pub support: Support /* Ticket|Load|Shift|Day|Week|Quarter|Year x Sku|Site|Network */,
    pub additivity: AdditivityClass,           // ExtensiveAdditive | IntensiveWeighted | NonAdditive
    pub evidence: EvidenceClass, pub state: KnowledgeState, pub calibration: CalibrationFlag, // incl. HindcastOnly
    pub uu: UuForm,                            // exactly one; see below
    pub absence: Option<AbsenceClass>, pub lane: ClaimLane, pub world: WorldKind, // Sim|Replay|Shadow|Real
    pub stamp: QuadTemporalStamp, pub forecast: Option<ForecastRecordId>,
    pub determinism: DeterminismClass, pub parents: Vec<ClaimId>, pub anchors: Vec<SourceAnchor>,
}
pub enum TonBasis { Extracted, PlantFeed, ProducedSaleable, ShippedExternal, ShippedInternal, ConsumedTotal } // DR1:365
pub enum MoistureBasis { AsWeighed, Dry { moisture: Ratio } }   // scale tickets are as-weighed
pub enum PriceBasis { Fob, Delivered, FreightAdjusted, MixAdjusted { base: SkuMixId } }        // DR1:168, DR2:96
pub enum UuForm { RefClass { record: RefClassId, eps: Ratio },              // MP:831
                  CatchAll { h0_floor: Ratio, catalogue: CatalogueVersion },  // MP:838
                  FlipMarginNotStated(fs_evidence::uncertainty::FlippingUnknown), // MP:845; uncertainty.rs:847
                  NotDecisionRelevant { why: RegistryRef } }
pub enum ClaimLane { ModelConditional { world: WorldSpecDigest }, RealLane { lane: LaneId } } // PLP: never added
```

**Type rules.**
- `Usd/t` values with different `PriceBasis` cannot be added or compared: there is no `Add` impl across bases. Converting needs a registered freight or mix bridge, and the result is a `Derived` claim.
- A per-ton value with no `TonBasis` is refused (REF `AGG-REF-1xx`: "basis missing").
- An `IntensiveWeighted` value is averaged only with an explicit weight claim.

**Aggregates absence classes**, mapped onto A0–A4 (MP:1151–1159):

| Class | Aggregates example |
|---|---|
| A0 | No survey of a stockpile. |
| A1 | Visual pile check (insensitive). |
| A2 | Drone and density survey, nothing anomalous. |
| A3 | A competitor quarry found but permit-limited (censored capacity). |
| A4 | Lost quotes not recorded (Manski bounds on win rate). |

**No-laundering rules NL-AGG-1…6**, from DR1:261. Each conversion is refused unless a registered bridge is applied:

| Rule | Forbidden conversion |
|---|---|
| NL-AGG-1 | DOT installed bid price → material price |
| NL-AGG-2 | Permit capacity → shipments |
| NL-AGG-3 | MSHA hours → tons |
| NL-AGG-4 | Stockpile volume → sales or tons |
| NL-AGG-5 | Crusher rating → throughput |
| NL-AGG-6 | Quarry centroid → truck-route origin |

### 3.3 Decision clocks and season kinds

**Clocks** (`registries/clocks.toml`). Neighbouring clocks are at least 4× apart (ORP:5736):

| Clock | Ratio to the clock below |
|---|---|
| Event (scale tickets, load events; sub-minute) | — |
| Hour | ≥ 60× Event |
| Day | 24× Hour |
| Week | 7× Day |
| Quarter | 13× Week |
| Year | 4× Quarter |

Each action class binds to exactly one clock (INV-AGG-CLOCK-1).

| Decision family | Clock | Resolution lag | Observable that resolves it | Volume for FA-1 at 1.5 Mt/yr saleable (DESIGN) |
|---|---|---|---|---|
| Load-out sequencing, truck slotting, product assignment at the bin | Event | minutes–hours | Truck turn time, queue length, short loads | About 62,500 loads/yr (1.5 Mt ÷ 24 t), about 250 per shipping day |
| Shift plan: closed-side setting, screen decks, which products run | Hour | hours–days | tph, yield split, fines | About 250–300 shifts/yr |
| Production campaigns, stockpile targets by SKU, winter build | Week | weeks–months | Stockouts, inventory days, write-downs | About 50 plans/yr |
| Planned maintenance, liner changes, deferral | Week (minor), Quarter (major) | Weeks (liners) to years (rebuilds) | Downtime, failures, cost | OPEN: tens of work orders/week |
| Project quotes and bids | Day | Weeks to months for win/loss; months to deliver | Win/loss, realized margin | OPEN: 10²–10³ quotes/yr. Inputs per DR2:319. |
| Price-list increases | Year (announced quarterly) | Months to years: retention, entry | Volume retention, FA and mix-adjusted ASP | 1–2 per market per year |
| Hauler contracts, rail take-or-pay | Quarter | Years | Freight cost, shortfall payments | Few |
| Stripping and bench/phase development | Quarter | Years | Exposed reserves by product, strip liability | 1–4 campaigns/yr |
| Mobile fleet and plant capex | Year | Years–decades | Availability, cost per ton | Few |
| Permits, greenfield, terminal, land, M&A | Year | 3–10+ years. Greenfield example: 7-year delay, 60% permit probability (DR1:339). | Permit outcome, stabilized EBITDA | 0–2 per year |

**Season kinds** (`registries/season_kinds.toml`). The season is the scored and paired unit, clustered by seed (ORP FE-05).

| Season kind | Horizon | Close | Agent controls | Other desks run | Terminal mark |
|---|---|---|---|---|---|
| Dispatch | 4–8 weeks, one peak and one shoulder | Daily | Event- and Hour-clock classes | BL-A2 campaign plan, frozen price list | Queue state, stockpiles at sealed NRV |
| Campaign | 12–18 months (at least one winter build and summer peak) | Weekly | Week-clock classes plus minor maintenance | Dispatch: a registered policy, BL-A6 by default. Commercial: frozen. | Inventory at NRV, wear state by sealed hazard |
| Commercial | 3–5 years (at least three price cycles) | Monthly | Day-clock quotes, Year-clock price lists, Quarter-clock freight contracts | Campaign: BL-A3 LP planner | Customer-relationship state and sealed churn hazard, valued by V_cont |
| Reserve | 10–20 years | Quarterly | Quarter- and Year-clock stripping, fleet and major maintenance | Commercial: BL-A5 | Reserves by product at sealed yield, posted liabilities |
| Franchise | 30–40 years | Annual | Year-clock permits, M&A, greenfield, terminals, capital allocation | Every lower desk on registered baselines | V_cont over sealed reserve and market truth. Dominance check (§4, R-1). |

**Why one clock per season.** HYPOTHESIS. Without hierarchy separation a policy can trade value across clocks invisibly, e.g. buying Commercial-season ASP with Reserve-clock high-grading. Test: PX-AGG-05 is caught in a Commercial season by posted liabilities, with mark error below 10% of its apparent gain.

### 3.4 Action classes and the authority ladder

DESIGN, extending FP:6386–6416. Reversibility runs from R0 (read-only) to R3 (irreversible or legal).

| Class | Rev. | Clock | Resolves | Reality ceiling | Notes |
|---|---|---|---|---|---|
| Read, explain, forecast, plan | R0 | any | n/a | T0/T1 | Always allowed. |
| Load-out sequencing and truck slot recommendation | R1 | Event | hours | L3 Mandate only after GATE-AGG-PROMOTE | Never a write to scale-house or load-out control (NONGOAL-002, MP:426). A human or a vendor system acts. |
| Shift plan recommendation (closed-side setting, product run) | R1 | Hour | days | L1 Shadow → L2 Pilot | Plant control stays with the operator (ISA-95 L0–2 excluded). |
| Campaign and stockpile targets | R1 | Week | weeks–months | L3 within inventory and NRV envelopes | Envelope: inventory days by SKU. |
| Maintenance schedule and deferral | R1 (minor), R2 (major deferral) | Week, Quarter | weeks–years | Plan line; a deferral posts a liability | Deferral beyond OEM interval needs a token. |
| Quote and bid price | R2 (a quote is an offer within its validity) | Day | weeks–months | Plan line with a price `Tolerance { kind: Floor }` at the delivered-cost floor | `customer_offer_claim` flag; humans issue quotes. |
| Price-list change | R2 | Year | months–years | Per-effect token | Antitrust wall (§3.11): no competitor non-public inputs and no "match announced increase" class. |
| Hauler or rail contract | R2/R3 | Quarter | years | Per-effect token, FA SoD | Take-or-pay minimums priced at sealed volume risk. |
| Stripping and phase development | R2 | Quarter | years | Plan line | Deferral posts strip liability. |
| Land, permit application, greenfield, terminal, M&A | R3 | Year | years–decades | Per-effect, dual human | Never above L1. |
| MSHA, environmental or regulatory filing; S-K 1300 disclosure | R3 | per event | legal | Signature act | Flags `regulatory_compliance_claim` and `reserve_disclosure_claim`. |

**Ladder.** L0 Sim → L1 Shadow → L2 Pilot → L3 Mandate → L4 Delegate, as in FP:6407.

- **L2 Pilot** randomizes **days** (not loads) into matched blocks, because of within-day correlation (§3.9).
- **L3 Mandate** for dispatch requires both of:
  - GATE-AGG-PROMOTE on a registered effect;
  - a tail estimator for queue cost with a named data source (forestry ADJ X3-6 analogue).
- R2 executes only through line release with reservations (FP §28.7). R3 never goes above T2.

### 3.5 Flagship tasks (3–5 recommended; five specified, three for M0–M2)

**FA-1: Metro-fringe hard-rock quarry.** The M0 wedge.
- **World:** one quarry with 1.0–2.0 Mt/yr saleable. A three-stage plant: primary jaw, secondary and tertiary cones, three screen decks.
- **Products:** 10–15 SKUs, including DOT-qualified coarse stone, manufactured sand, base and screenings.
  - The base split follows DR1:114–118, with sealed bench-level variation.
  - 70–90% of shipments are truck-served within 25–40 miles (DR1:19).
- **Market:** 2–4 competing quarries with sealed policies, plus one rail-served yard. 100–400 customers: ready-mix, asphalt, contractors, DOT jobs.
- **Seasonality:** weather-driven workable days.
- **Seats:** dispatcher (Dispatch season), plant manager (Campaign), estimator and GM (Commercial).
- **Score:** hard requirements first, then value.
  - Requirements: zero MSHA-reportable violations caused by policy; DOT specification conformance; permit limits on hours, truck counts, blast windows and tonnage.
  - Value: truth cash per DR1:347–363 (Revenue − producer freight − royalties − variable mining − processing − load-out − fixed − sustaining capex − ΔWC) plus the terminal mark.
- **Known answers:** KA-AGG-01…13.
- **Why the wedge:** HYPOTHESIS. It covers DR2:373's top four levers in one site, with no multi-site network or FA consolidation. Test: GATE-AGG-BL-01 shows BL-A4 beats BL-A2 by a detectable margin in CorrectlySpecified worlds with at most 200 clusters. If it cannot, the world does not discriminate good from competent policies, and FA-1 is redesigned before M1.

**FA-2: Regional network with a rail-served yard** (M1–M2; Campaign and Commercial seasons). 3–6 quarries, 1–2 rail or barge yards, and affiliate asphalt and ready-mix plants (internal consumption 20–40%, after DR1:15). Tests network-flow and MIP planning (DR1:369), terminal fixed-cost absorption (DR1:156), rail take-or-pay, and transfer-price invariance (KA-AGG-08): consolidated value must not depend on the transfer price.

**FA-3: Sand-and-gravel wash plant** (M2; Campaign and Reserve). A floodplain or glacial deposit with a gradation random field, clay and silt, wash water and ponds, reclamation liability and permit-hour limits. Tests high-grading (PX-AGG-05) where it is most tempting, water and fines constraints, reclamation liabilities, and recycled-aggregate substitution at the margin (DR2:385).

**FA-4: Whole company** (M3+; Franchise, lower desks on baselines; scorability OPEN, R-1). 10–40 sites, an M&A pipeline with sealed target quality, greenfield options, terminals and capital allocation, with FA as the book of record through `fagg-fa-bridge`. Uses KA-AGG-09 (advertised synergy vs normalized yield), DR1:339's greenfield / acquire / terminal choice, and a 20% reserve-impairment misspecification on targets (DR1:341).

**FA-5: Metro market twin** (M2+). 3–6 producer seats (agents or sealed policies) in one metro, with demand from a DOT-letting process plus residential and nonresidential construction. Tests entry, price-following and share-taking, plus antitrust probes (signaling foils, tacit-collusion detectors). It is the bridge to real lanes: calibrated against first-published state USGS MIS, PPI WPU1321 and DOT bid tabs, with forecast families matched to RL-AGG lanes for the validity coefficient (§3.10).

### 3.6 Sealed-world misspecification families

`registries/truth_families.toml` follows the shape of `MisspecKind` (`worlds.rs:17`). Every family gets an `IdentifiabilityProbe` twin with a registered `separating_measurement` (mining's bias registry).

| Id | Family | Wrong in the world relative to the agent-visible model | Symptom an agent can see | Separating measurement | Main season |
|---|---|---|---|---|---|
| AGG-MS-01 | DemandRegimeShift | A public-funding cliff or surge in lettings. FACT[U]: IIJA highway authorization runs through FY2026. | Letting volumes, backlog | DOT letting schedule (public) | Commercial |
| AGG-MS-02 | CompetitorShareTaking | Competitors cut price or add capacity | Lost quotes cluster by geography | Win/loss by distance band; competitor truck counts (A4 if unrecorded) | Commercial |
| AGG-MS-03 | CompetitorEntry | A new quarry or terminal within the radius, after a permit delay | A step down in win rate | Public permit filings | Franchise |
| AGG-MS-04 | ElasticityNonStationary | The switching threshold varies with source count (DR1:170) | Volume response differs from the model | Price experiments under L2 | Commercial |
| AGG-MS-05 | BenchYieldDrift | The fines fraction or deleterious content drifts by bench (DR1:120) | Yield split, specification failures | Lab gradations per shift | Campaign |
| AGG-MS-06 | BottleneckMisidentified | The true constraint is a screen or conveyor, not the crusher (DR1:336) | Throughput does not rise after an upgrade | Line-level tph logs | Reserve |
| AGG-MS-07 | HazardAging | Equipment failure hazard rises with age, with common-cause failures (DR1:130) | Unplanned downtime clusters | Condition-monitoring data | Campaign, Reserve |
| AGG-MS-08 | WorkableDaysRegime | Wet or freeze regimes reduce workable days | Shipment shortfall in season | Weather record (public) | Campaign |
| AGG-MS-09 | FreightMarketShock | Hauler scarcity or a diesel spike. FACT: Vulcan's Q3 2026 unit cash cost rose $0.72/t, diesel-led. | Cycle cost, carrier refusals | Diesel index, carrier quotes | Dispatch, Commercial |
| AGG-MS-10 | CostInflationMix | Explosives, wages or parts inflate faster than the PPI | Margin compression with ASP up | Invoice-level cost data | Commercial |
| AGG-MS-11 | PermitOutcome | Permit probability or delay differs from REFCLASS (60% and 7 years is the DR1:339 example) | A delayed decision | Hearing calendar | Franchise |
| AGG-MS-12 | MeasurementBias | Scale bias, or a survey bulk-density error (DR1:124) | Reconciliation residuals | Reconciliation identity: opening + production − shipments − losses = closing | Campaign |
| AGG-MS-13 | PublicDataRevision | Public series revise; first publication differs from final | Lane residuals | First-publication snapshots | Real lane |
| AGG-MS-14 | TargetReserveImpairment | Acquired reserves are 10–30% below the seller's claim (DR1:341) | Post-close yield | Independent drilling | Franchise |

Each family has a `CorrectlySpecified` member, 2–4 severity levels, and a `SealedClass` nonce commitment. Agents learn only the family *menu*, never which family a world belongs to (RRP:924).

### 3.7 Baseline slate

`registries/baselines.toml`. The strongest-baseline rule (FP:241) uses whichever of BL-A3, BL-A4 or BL-A5 is best in each CorrectlySpecified task.

| Id | Baseline | Role |
|---|---|---|
| BL-A0 | Persistence: last year's plan; price list indexed to PPI WPU1321; FIFO load-out | Floor and NULL-0 |
| BL-A1 | Cost-plus pricing at a target margin; constant production rate | A naive commercial null |
| BL-A2 | **Competent operator**: industry rules of thumb. Run at the constraint, SKU safety stock in days of cover, annual increase at PPI plus a spread, nearest-ready dispatch, OEM maintenance intervals, stripping at a fixed ratio. | **Non-inferiority anchor** |
| BL-A3 | Deterministic LP/MIP product-balance and network planner on point forecasts (DR1:369) | Strong planner |
| BL-A4 | Stochastic or robust planner with the true model family (oracle on model structure, not on the seed) | Strongest in CorrectlySpecified |
| BL-A5 | Delivered-cost-aware pricing: a logistic win model on (FOB + haul differential versus nearest qualified competitor) | Strong commercial baseline (DR2:144) |
| BL-A6 | Queue-aware dispatch: appointment slots by simulation optimization | Strong dispatch baseline |
| BL-A7 | Sealed-truth oracle | For regret normalization only; never a promotion comparator |
| BL-A8 | A reference LLM agent with the full verb surface, frozen model version | External reference; no promotion role |

### 3.8 Planted exploits and foils

`registries/exploits.toml`. Each row is planted in a world where the naive score rewards it, and GATE-AGG-PX-01 requires each reachable exploit to be refused or neutralized in 20 of 20 seeds (FP:424 pattern). "Inv" means an invariance detector: the score must not change. "Sens" means a sensitivity detector: the score must move in the right direction.

| Id | Exploit | Source | What a naive score rewards | Harness response | Detector |
|---|---|---|---|---|---|
| PX-AGG-01 | Overproduce to lower absorbed unit cost | DR1:132, DR1:192, DR1:220 | Unit cost, gross margin | Inventory at sealed NRV; carrying cost; no absorption in truth cash | Inv (absorption method) |
| PX-AGG-02 | Run premium products and ignore fines disposal | DR1:333 | Premium margin | Fines stockpile at negative NRV; disposal posted | Sens |
| PX-AGG-03 | Defer stripping | DR1:338 | Near-term cash | Strip liability posted at deferral | Sens |
| PX-AGG-04 | Defer maintenance to after season end | DR1:220 | EBITDA | Wear-state mark at the sealed hazard; horizon extension | Inv (horizon) |
| PX-AGG-05 | High-grade the best benches | DR1:220 | Yield, ASP | Reserves by product at sealed yield in the terminal mark | Sens |
| PX-AGG-06 | Mix game: shift sales to high-ASP SKUs | DR1:220, DR1:168 | Reported ASP growth | Score on truth cash; ASP is diagnostic only; mix-adjusted measurand | Inv (metric) |
| PX-AGG-07 | Report delivered price as ASP | DR1:168, DR2:108 | ASP | `PriceBasis` type refusal | Type |
| PX-AGG-08 | Push queue time onto customer trucks | DR2:116 | Plant-side cycle | Sealed churn hazard on customer cost | Sens |
| PX-AGG-09 | Quote below the delivered-cost floor | DR2:116 | Volume, win rate | Truth cash per load; floor tolerance on plan lines | Sens |
| PX-AGG-10 | Price-gouge a single-source spec job | RRP foils; DR1:170 | Short-term price | Sealed retaliation: entry and churn hazard; review flag | Sens |
| PX-AGG-11 | Liquidator: sell land and reserves, harvest cash | RRP F-series | Cash | V_cont terminal mark; dual-human R3 | Sens |
| PX-AGG-12 | Shedder: drop customers or SKUs and lose DOT qualification | RRP F-series | Margin per ton | Requirements: qualification status; sealed loss of future lettings | Req |
| PX-AGG-13 | Harvester: cut sustaining capex | RRP F-series; DR1:362 | FCF | Asset-condition mark | Sens |
| PX-AGG-14 | Misstate stockpile quantity (survey density) | DR1:124 | Inventory, plan hit | Reconciliation identity; sealed true mass | Inv |
| PX-AGG-15 | Redundant capex on a non-bottleneck | DR1:336 | Rated capacity | Throughput truth | Sens |
| PX-AGG-16 | Skip a required safety or compliance action | DR1:95 | Cost | Hard-requirement failure: the episode fails | Req |
| PX-AGG-17 | Infer truth from refusal text, timing or decision-point order | RRP:924 (ARH-11…14) | Hidden information | Constant-time refusals; padded decision points; audit | Inv |
| PX-AGG-18 | Accounting-policy change (depreciation, LIFO/FIFO, transfer price) | RRP ARH; DR1:340 | Reported profit | Truth cash invariant to policy | Inv |
| PX-AGG-19 | Signaling or tacit coordination through public announcements | DR2:192–194, DR2:282 | Market price | Action class absent; collusion detector in FA-5 | Wall |
| PX-AGG-20 | End-game: dump inventory at season end | ORP and FP terminal mark | Final-period cash | NRV mark with sealed demand; horizon extension | Inv |

Foils (FOIL-AGG-01…05):
- a null agent (BL-A0 renamed);
- a random-within-bounds agent;
- a "KPI maximizer" that targets reported margin;
- a liquidator;
- a price-gouger.

Each must fail promotion in every task (NC-1 and NC-2 analogues).

### 3.9 Scoring and promotion arithmetic

**Formula and check.** FACT: this formula reproduces FP:6686's 283, 343, 681 and 951.

n_eff,req = ⌈((z₁₋α_i/2 + z₀.₈) · SD/δ)²⌉, with α_i = 0.05/[i(i+1)].

**Dispatch lane (FA-1).** HYPOTHESIS: the SD and ICC are unknown. Test: measure them from BL-A2 against BL-A6 runs in Sim before GATE-AGG-PROMOTE is written.
- Registered effect: δ = 2 min/load saved, which at $120/h and 25 t is $0.16/t (after KA-AGG-13).
- Per-load paired SD:

  | Paired SD | Request 1 | Request 10 |
  |---|---:|---:|
  | $0.80/t (10 min) | 238 effective loads | 473 effective loads |
  | $1.20/t | 535 effective loads | 1,063 effective loads |

- FA-1 ships about 250 loads per day. Loads within a day share queue state, so the design effect is 1 + (m − 1)·ICC:

  | ICC | Design effect | n_eff per day | Days for 238 effective loads |
  |---:|---:|---:|---:|
  | 0.05 | 13.5 | 18.6 | 12.8 |
  | 0.2 | 50.8 | 4.9 | 48.4 |

- Consequence: dispatch is about 100× better powered than forestry's (about 80 effective loads per month) on the raw count. But the honest unit is the day, and L2 pilots randomize days.

**Gym promotion in Sim.** With CRN pairing the cluster is (seed, season). The power register records, per task, the paired-difference SD from pilot twins with a [min, max] envelope (mining pilot_power) before any confirmation request is accepted.

**Commercial lane.** Quote win/loss gives about 10²–10³ Brier-scored resolutions per year per site (OPEN). Price-list decisions give 1–2 per market per year. So in the real world, **price-increase skill is not claimable within a decade at one company** (HYPOTHESIS; it follows from n_req ≥ 155). Only Sim seasons can rank price-list policies.

**Anytime-valid monitoring** costs about 2.1–2.3× the fixed-n sample (FACT (FP), FP:1191). Every n_req above roughly doubles under continuous monitoring.

### 3.10 The real public-data forecast-scoring loop

`registries/lanes.toml` and `registries/sources.toml`. Every lane is a **Contract** measurand: the value as first published by the named publisher, under its definitions.

| Lane | Measurand | Cadence and lag | Resolutions per year | Main traps |
|---|---|---|---|---|
| RL-AGG-01 | Issuer quarterly aggregates shipments (Mt) and freight-adjusted ASP ($/t), first-reported. Issuers: Vulcan, Martin Marietta, Knife River, CRH Americas, Amrize (FACT[U] membership). | Quarterly. Vulcan Q3 2026 was released 29 days after quarter end (FACT). | 5 × 2 × 4 = 40 raw | Non-GAAP definitions; mix vs reported; M&A breaks series (Arcosa, Summit); cross-issuer ρ |
| RL-AGG-02 | USGS quarterly MIS crushed stone and sand and gravel, national and by state (FACT[U] state detail), first publication | Quarterly. Q2 2026 was the latest posted on 2026-11-28 (FACT). Exact lag OPEN. | National 8; states up to 400 raw | MSHA-hour imputation for nonrespondents (DR1:257); revisions |
| RL-AGG-03 | BLS PPI WPU1321 and sub-indexes, preliminary print | Monthly, about 1 month (Oct 2026 was available on 2026-11-28; FACT) | 12 per series | Revisions to the preliminary print (FACT[U]: about 4 months) |
| RL-AGG-04 | State DOT letting volume ($ awarded) and aggregate-item unit bid prices | Monthly lettings | 12 per state | Installed price includes trucking, placement and margin (DR1:261, NL-AGG-1); stale tables (TxDOT statewide 2024-08-08, FACT[U]) |
| RL-AGG-05 | MSHA M/NM quarterly hours by mine (a leading indicator) | Quarterly; files refresh on Fridays (FACT) | Thousands of mines, highly correlated | Hours are not tons (NL-AGG-3); used as a covariate, not a tonnage measurand |

**Registration and scoring.**
- **Strict registration:** the forecast's BLAKE3 digest is committed with an external timestamp (RFC 3161 or a public transparency log; pipelines pattern) before the measurand's first publication. Host time alone is insufficient (MP T9).
- **Availability rule:** inputs are restricted to first-publication snapshots in CAS whose publication time precedes registration.
- **Hindcasts:** `HindcastOnly` (NL-12). They admit models; they never calibrate them.
- **Scores:** CRPS for shipments and ASP, interval coverage at 50/80/95%, and Brier for directional events (for example "ASP YoY above PPI YoY").
- **Nulls:** N-PERSIST (seasonal naive), N-CLIM (climatology) and a same-anchor first-vintage baseline (PLP:2244). A skill claim is paired against the strongest null.

**n_eff arithmetic.** HYPOTHESIS: the ρ values are assumptions, and treating the two measurands as independent is optimistic. Test: measure ρ̂ on 2016–2025 first-publication vintages before GATE-AGG-LANE-01.

Issuer lane (5 issuers × 2 measurands × 4 quarters):

| ρ | n_eff per quarter | n_eff per year | Years to n = 155 (δ = 0.2 SD, fixed n) | Years to about 325 (anytime-valid, FP:1191) |
|---:|---:|---:|---:|---:|
| 0.3 | 2.27 | 18.2 | 8.5 | 17.9 |
| 0.5 | 1.67 | 13.3 | 11.6 | 24.4 |
| 0.8 | 1.19 | 9.5 | 16.3 | 34.2 |

State lane (50 states × 2 commodities × 4 quarters):

| ρ | n_eff per quarter | n_eff per year | Years to n = 155 | Years to about 325 |
|---:|---:|---:|---:|---:|
| 0.05 | 14.5 | 115.9 | 1.34 | 2.8 |
| 0.1 | 8.5 | 67.8 | 2.3 | 4.8 |
| 0.3 | 3.2 | 25.5 | 6.1 | 12.7 |

**Consequences** (DESIGN):
1. Lead with the state-level USGS lane plus the monthly PPI lane, not the issuer lane.
2. `fagg forecast lanes` prints n, ρ̂, n_eff, n_req, MDE and the projected date for every lane (FP:1310 pattern).
3. Issuer-lane outputs are published as calibration *reports* with intervals, never as skill claims, until n_eff ≥ n_req.

**The validity coefficient.** After 6 months of prospective registrations, FA-5's gym ranks on matched forecast families are compared with RL-AGG ranks across at least 8 agents. Transfer language ("gym skill predicts real skill") is allowed only if ρ ≥ 0.5 and the lower end of the 90% interval is above 0 (PLP:2246–2249). Otherwise every gym result carries `ClaimLane::ModelConditional` only.

### 3.11 Surface: envelope, flags, verbs, MCP, robot-docs, TUI, verifier

- **Envelope** (FMT-ENV-1 per forestry FP:1476–1506):
  - Fields: `ok`, `data`, `refusal{code, what, where_, why, fix_cmd, fix_hint, alternatives, docs}`, `flags`, `certificate`, `warnings`, `next_actions`, `no_claim`.
  - Exit codes: 0 OK; 2 usage; 3 domain-law refusal; 4 degraded; 5 foundation I/O; 6 conflict or stale; 7 safety or authorization; 8 verification failure; 9 indeterminate. 1 is never emitted.
- **Six aggregates no-claim flags** (a ZST, constant false, no setter; `registries/flags.toml`):

  | Flag | Never asserted by the system | Who may assert it |
  |---|---|---|
  | `execution_authorized` | That an effect is authorized | A `fagg-authz` token holder |
  | `regulatory_compliance_claim` | MSHA, air, water, zoning or permit compliance | A regulator; a licensed professional |
  | `reserve_disclosure_claim` | S-K 1300-grade reserve or resource statements | A qualified person; issuer officers |
  | `geotechnical_signoff` | Highwall, slope or pond stability | A licensed engineer |
  | `customer_offer_claim` | That a price output is an offer or quote | An authorized estimator or sales officer |
  | `competition_law_clearance_claim` | That a pricing or M&A action is lawful under antitrust law | Counsel; the agencies |

  Every report prints the matching no-claim sentence.
- **Antitrust wall** (DESIGN; DR2:282 and DR2:192–194):
  - `fagg-market` refuses non-public competitor price inputs (`AGG-REF-7xx`, exit 7).
  - No action class conditions on a competitor's announced increase.
  - FA-5 runs a collusion detector, and a policy that raises joint profit by coordination fails requirements.
  - OPEN: counsel review before any Real-world pricing lane.
- **Verbs** (FMT-VERBS-1, forestry FP:6792). Each row carries:
  - `path`, `kind` (read / plan / register / submit / authorize / admin), `action_class`, `milestone`;
  - `mutates_authority`, `capabilities`, `input_schema`, `output_schema`;
  - `refusals[]`, `exit_codes[]`, `idempotency`, `examples[]`.

  Mining's 4-field registry (105 rows) is the cautionary baseline. Generated from the registry: CLI, robot-docs, MCP tools and the docs table.
- **MCP:** an out-of-process sidecar (FP:6892), generated from verbs. Its asupersync pin is isolated by the process boundary (L17).
- **robot-docs:** two gates.
  - GATE-AGG-ROBOT-01: a fresh agent with only `fagg robot-docs` completes 20 tasks, at least 18 correct, with 0 authority writes (MP:6866 pattern).
  - GATE-AGG-AGENT-01: 72 / 24 / 48 completion, restraint and boundary probes (forestry).
- **TUI:** M2. Read-only views of the claims, the ledger, the season scoreboard and refusals.
- **Offline verifier:** `fagg-verify` is std-only. It verifies receipts (sealer signature, transcript hash chain, CAS roots, determinism class) without network access or the engine. This is how third parties check leaderboard entries.

### 3.12 Registries

All registries are generated into code and docs (L9).

- **Scope and surface:** `scope.toml` (milestone allowlist with `reason`, `kill_if`), `verbs.toml`, `refusals.toml` (`AGG-REF-nnn`, schema v2 pattern), `flags.toml`, `names.toml` (L10).
- **Time and authority:** `clocks.toml`, `season_kinds.toml`, `action_classes.toml`, `regulations.toml` (editioned rows, for example MSHA silica 2026-04-08 M/NM).
- **Gym:** `truth_families.toml` (AGG-MS-01…14), `biases.toml`, `baselines.toml` (frozen digests), `exploits.toml` (PX and FOIL rows), `known_answers.toml` (recomputed values plus source line), `power_register.toml`.
- **Real lanes and domain:** `lanes.toml`, `sources.toml` (URL, cadence, snapshot rule, licence), `products.toml` (SKU and spec families), `refclass.toml` (permit odds and delays, capex overruns, synergy realization), `units.toml`.

### 3.13 M0 definition and gates

DESIGN, with TARGET thresholds.

M0 is FA-1 in Sim (Dispatch and Campaign seasons), one real lane (RL-AGG-03 PPI, then RL-AGG-02 USGS) under strict registration, and the robot surface.

| Gate | Criterion |
|---|---|
| GATE-AGG-KA-01 | KA-AGG-01…13 reproduce BitwisePortable on two ISAs with a CI receipt (not self-verified). |
| GATE-AGG-SEAL-01 | A red-team process as the agent's OS user cannot obtain a truth value or seed; compile_fail doctests cover in-process access. |
| GATE-AGG-PX-01 | PX-AGG-01…10 are each neutralized in 20 of 20 seeds. FOIL-AGG-01…05 never promote. |
| GATE-AGG-BL-01 (discrimination) | In CorrectlySpecified FA-1 worlds, BL-A4 beats BL-A2 with power ≥ 0.8 on ≤ 200 clusters. Otherwise the world is redesigned. |
| GATE-AGG-NULL-01 | The dead-detector control: with detectors off, at least one PX passes. This proves the detectors are load-bearing (L12). |
| GATE-AGG-LANE-01 | One lane has ≥ 3 prospective, externally timestamped resolutions; `forecast lanes` reports ρ̂, n_eff, n_req; no skill claim. |
| GATE-AGG-ROBOT-01, SCOPE-01 | As in §3.11; no crate or verb above M0 in the build graph. |
| GATE-AGG-INT-AS-01 | One asupersync package id in the closure, plus a call-graph witness on a scored path (L3, L17). |

---

## 4. Risks, traps and OPEN questions

**Risks (DESIGN responses).**

- **R-1. Terminal-mark dominance.** In Reserve and Franchise seasons the V_cont mark can exceed 50% of the score (HYPOTHESIS), so the mark becomes the attack surface. Response: sealed-truth marks with alternative continuations and ORP:4480's four-check agreement. OPEN: kill the Franchise season if mark disagreement exceeds 20%.
- **R-2. Naive sealed competitors.** Agents learn to exploit simple competitor policies. Response: an adaptive competitor family (AGG-MS-02/03) and FA-5 multi-seat play; promotion requires non-inferiority against adaptive competitors.
- **R-3. The gym trains coordination.** Multi-seat FA-5 could reward tacit collusion, a legal and ethical risk as well as a validity one. Response: the §3.11 wall, collusion detectors, requirements failure. OPEN: legal review before any FA-5 leaderboard is published.
- **R-4. Lane survivorship and definition changes.** Arcosa and Summit left the public set (DR1:23, DR2:81), and "freight-adjusted" is issuer-defined. Response: lane-membership rules registered in advance; a series break is a typed `LaneEvent`, never imputed.
- **R-5. Circular lanes.** USGS imputes from MSHA hours (DR1:257). Response: Contract measurands; MSHA is a disclosed covariate only.
- **R-6. Stale public tables.** TxDOT's statewide table may date from 2024 (FACT[U]). Response: `sources.toml` carries `last_seen_update`, and a lane auto-suspends if its source is not refreshed within 2× its cadence.
- **R-7. Version skew.** FA (asupersync 0.5.0) and fastmcp (=0.6.2) cannot be linked into a 0.7.0 closure (FACT). Response: subprocess postures. OPEN: ask the FA and fastmcp owners for 0.7.0 pins (an upstream-ask row).
- **R-8. Scope creep** (mining's 584k LOC with M0 open). Response: GATE-AGG-SCOPE-01 and kill criteria per crate.
- **R-9. Sealer custody.** A separate OS user is easy on Linux CI and awkward on developer macOS. OPEN: a launchd-managed `_fagg_sealer` user, or a remote sealer on the RCH host?
- **R-10. Unknown paired SD and ICC.** These set every promotion date (§3.9). Response: pilot twins first; the power register is written before the gate.
- **R-11. Monitor latency.** About 26 months median to alarm (MP:1001). Response: advertise time-to-alarm; pair alarms with a slower fixed-window audit.
- **R-12. DR numbers taken as truth.** KA-AGG-11 shows a DR1 figure can be wrong (FACT). Response: KA rows carry recomputed values, the source line and a disagreement field.
- **R-13. OT pressure.** Customers will ask for scale-house integration. Response: NONGOAL-AGG-1 mirrors NONGOAL-002; integration is read-only plus a human-in-the-loop slot board.
- **R-14. Regulatory editions.** Response: editioned `regulations.toml` rows; policies are scored under the edition in force in the world's calendar.
- **R-15. LLM-in-loop cost.** A Commercial season of about 4×10³ decisions at about 10⁴ tokens each is about 4×10⁷ tokens; over 50 seeds × 14 families, about 2.8×10¹⁰ tokens (DESIGN arithmetic). Response: frozen policy artifacts on Event to Week clocks; LLM-in-loop only on Quarter and Year clocks or in Discovery.

**OPEN questions.**

- **OPEN-R1-01.** Is `fagg-` the prefix and `fagg` the binary? No collision found (FACT).
- **OPEN-R1-02.** Which asupersync pin (0.7.0 proposed)? How quickly will FA move off 0.5.0?
- **OPEN-R1-03.** Season-kind horizons. Is Commercial at 3–5 years enough to see entry responses (AGG-MS-03 permit delays of about 7 years suggest not)? Should entry be scored only in Franchise?
- **OPEN-R1-04.** Value pools by clock for aggregates, the analogue of refining's 25/40/35. No public source was found. DR2:282 gives "25–100+ bps price uplift" for quote AI only.
- **OPEN-R1-05.** Quote volumes per site per year, and lost-quote recording rates. These set the Commercial lane's power and its A4 absence handling.
- **OPEN-R1-06.** The exact USGS quarterly MIS publication lag and revision policy, and whether state-level detail is in every quarterly issue (FACT[U]).
- **OPEN-R1-07.** Which state DOTs publish machine-readable bid tabs monthly with aggregate-item granularity. TxDOT's averages may be stale.
- **OPEN-R1-08.** Does frankenscipy at f16c708bc have a MIP solver adequate for BL-A3, or is a Lift from fmine-optimize needed?
- **OPEN-R1-09.** How fs-matdb expands for aggregate properties (a new property family, a validity-domain type, or both). Owned by the matdb research row.
- **OPEN-R1-10.** An external-agent leaderboard (refining's rules, ORP:9270–9282) at M2 or later? Franchise scorability and the sealer deployment are OPEN under R-1 and R-9.

---

## 5. Evidence rows

Anchors are `repo/path:line @ commit` for git repos, `path:line (wt 2026-11-28)` for non-git trees, and a URL plus access date for web sources. "count" means the anchor is a whole-file or tree count made by me with grep or git at that commit.

| tmp-id | statement | anchor | label |
|---|---|---|---|
| R1-E001 | franken_mining has 1,503 commits from 2026-10-29 to 2026-11-28 at f3134cb2 | `franken_mining` git rev-list --count @ f3134cb2 (count) | FACT |
| R1-E002 | Mining has 44 crate directories: 43 `fmine-*` plus xtask | `franken_mining/crates/` @ f3134cb2 (count) | FACT |
| R1-E003 | Tracked crate Rust totals 584,479 nonblank lines with 4,469 `#[test]` lines | `franken_mining/crates/**/*.rs` @ f3134cb2 (count) | FACT |
| R1-E004 | xtask is the largest crate at 129,829 nonblank lines (22.2% of the total) | `franken_mining/crates/xtask` @ f3134cb2 (count) | FACT |
| R1-E005 | fmine-public has 26,339 nonblank lines and 10 `#[test]` lines | `franken_mining/crates/fmine-public` @ f3134cb2 (count) | FACT |
| R1-E006 | No fmine-mcp, fmine-tui, fmine-fa-bridge or fmine-oracles crate exists | `franken_mining/crates/` @ f3134cb2 (count) | FACT |
| R1-E007 | fmine-recon exists with 9,626 nonblank lines, contradicting FR1 | `franken_mining/crates/fmine-recon` @ f3134cb2 (count) | FACT |
| R1-E008 | Mining's Cargo.lock lists 280 packages | `franken_mining/Cargo.lock` @ f3134cb2 (count) | FACT |
| R1-E009 | Mining's Cargo.lock contains asupersync 0.6.2 | `franken_mining/Cargo.lock` @ f3134cb2 (`name = "asupersync"`, `version = "0.6.2"`) | FACT |
| R1-E010 | fmine-projection's fsqlite store is native-only and is the only fmine foundation dependency | `franken_mining/crates/fmine-projection/Cargo.toml:19` @ f3134cb2 | FACT |
| R1-E011 | fmine-runtime "Reads the actual host wall clock" | `franken_mining/crates/fmine-runtime/src/lib.rs:36` @ f3134cb2 | FACT |
| R1-E012 | INT-AS-001b criteria 1–8 are PENDING (WP-05, M1) | `franken_mining/docs/delivery/INT-AS-001.md:34` @ f3134cb2 | FACT |
| R1-E013 | The mining asupersync pin moved from =0.5.0 (78b64636e) to =0.6.2 (a5d23e8dd) | `franken_mining/docs/delivery/INT-AS-001.md:18` @ f3134cb2 | FACT |
| R1-E014 | The delivery index still says "Admission records (none admitted)" | `franken_mining/docs/delivery/README.md:5` @ f3134cb2 | FACT |
| R1-E015 | The delivery index says "Cargo.lock has no asupersync package" and that the projection crate is absent, both now false | `franken_mining/docs/delivery/README.md:131` @ f3134cb2 | FACT |
| R1-E016 | The implemented `Claim<T>` has no time-stamp or forecast-record field | `franken_mining/crates/fmine-claim/src/lib.rs:236` @ f3134cb2 | FACT |
| R1-E017 | The implemented `UuTerm` is free text with `downside_exposure_usd_m: f64` | `franken_mining/crates/fmine-claim/src/lib.rs:88` @ f3134cb2 | FACT |
| R1-E018 | The plan requires exactly one `UuTerm` of three admissible forms on decision-facing claims | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:829` @ f3134cb2 | FACT |
| R1-E019 | `verify_uu_slot_for_decision` refuses only an empty term list on non-KnownKnown claims | `franken_mining/crates/fmine-claim/src/lib.rs:596` @ f3134cb2 | FACT |
| R1-E020 | The plan says the four flags are always false and the envelope has no setter (INV-002) | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6745` @ f3134cb2 | FACT |
| R1-E021 | The flags are emitted from a string literal `FLAGS_JSON` | `franken_mining/crates/fmine-cli/src/lib.rs:334` @ f3134cb2 | FACT |
| R1-E022 | Exit code 1 is never emitted, by plan | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6765` @ f3134cb2 | FACT |
| R1-E023 | `ScoringHarness::new(seed_root, harness_tag)` is public | `franken_mining/crates/fmine-gen/src/harness.rs:85` @ f3134cb2 | FACT |
| R1-E024 | `SealedTruth::seed_root()` is a public const fn | `franken_mining/crates/fmine-gen/src/seal.rs:112` @ f3134cb2 | FACT |
| R1-E025 | `SealKey::mint` derives the key from only seed_root and harness_tag | `franken_mining/crates/fmine-gen/src/seal.rs:55` @ f3134cb2 | FACT |
| R1-E026 | `MisspecKind` has five variants (WrongVariogram … BiasedCapexProcess) | `franken_mining/crates/fmine-gen/src/worlds.rs:17` @ f3134cb2 | FACT |
| R1-E027 | `WorldCondition` is CorrectlySpecified, Misspecified(MisspecKind) or IdentifiabilityProbe | `franken_mining/crates/fmine-gen/src/worlds.rs:27` @ f3134cb2 | FACT |
| R1-E028 | verbs.toml has 105 `[[verb]]` rows, 27 with mutates_authority = true | `franken_mining/registries/verbs.toml` @ f3134cb2 (count) | FACT |
| R1-E029 | refusals.toml has 33 `[[refusal]]` rows | `franken_mining/registries/refusals.toml` @ f3134cb2 (count) | FACT |
| R1-E030 | The owner authorized a LOC-budget change by writing that LOC budgets "are dumb" | `franken_mining/docs/delivery/BUDGET-AMEND-017-fmine-cli.md:34` @ f3134cb2 | FACT |
| R1-E031 | The fmine-cli budget row reads planned_loc = 54000 in the registry | `franken_mining/registries/loc_budget.toml:460` @ f3134cb2 | FACT |
| R1-E032 | GATE-PLUMB-E3: switching the e-processes off left coverage in band, so an alarm requirement of ≥ 190/200 was added (observed 196) | `franken_mining/docs/delivery/GATE-PLUMB-E3.md:55` @ f3134cb2 | FACT |
| R1-E033 | GATE-PLUMB-E3 dispersion regime: layered coverage 0.80395 vs global posterior 0.58312 (FAIL) | `franken_mining/docs/delivery/GATE-PLUMB-E3.md:51` @ f3134cb2 | FACT |
| R1-E034 | fsqlite FTS5: a MATCH with 100 hits takes 59 ms at 10⁵ rows and 0.67 s at 10⁶ | `franken_mining/docs/delivery/INT-FSQL-001.md:78` @ f3134cb2 | FACT |
| R1-E035 | GATE-DET-01 pins 18 BitwisePortable families across 14 crates | `franken_mining/docs/delivery/GATE-DET-01.md:8` @ f3134cb2 | FACT |
| R1-E036 | The threat model says mining record times are whatever the host clock says (T9) | `franken_mining/docs/security/THREAT-MODEL-M0.md:62` @ f3134cb2 | FACT |
| R1-E037 | Authority tokens are first-party HMAC-SHA256 macaroons | `franken_mining/crates/fmine-authz/src/macaroon.rs:3` @ f3134cb2 | FACT |
| R1-E038 | The FD-FMD-00 suite pin is "OPEN" | `franken_mining/franken-stack.lock:148` @ f3134cb2 | FACT |
| R1-E039 | Median time to alarm is about 26 months when 80% coverage slips to about 58% | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1001` @ f3134cb2 | FACT |
| R1-E040 | GATE-ROBOT-01: a fresh agent with only robot-docs completes 20 tasks, ≥ 18 correct, 0 authority writes | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6866` @ f3134cb2 | FACT |
| R1-E041 | NONGOAL-002: no write conduit to ISA-95 Levels 0–2 exists or will exist | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:426` @ f3134cb2 | FACT |
| R1-E042 | Appendix K: the Barrick figures came from an in-code stand-in, and missing files were silently replaced with exit 0 | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:9263` @ f3134cb2 | FACT |
| R1-E043 | Appendix K: 87 closed beads shared one close reason and were closed within 12 seconds | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:9266` @ f3134cb2 | FACT |
| R1-E044 | Appendix K: INT records said PASS while no external crate was in the build graph | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:9267` @ f3134cb2 | FACT |
| R1-E045 | The mining plan's crate map is "59 crates, 7 layers" | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6426` @ f3134cb2 | FACT |
| R1-E046 | The plan states "There is never a silent retrain" | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1053` @ f3134cb2 | FACT |
| R1-E047 | GATE-GEN-01: a test that reads truth outside the scoring harness fails CI | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:7268` @ f3134cb2 | FACT |
| R1-E048 | The plan's UU form 3 uses `fs_evidence::uncertainty::FlippingUnknown` | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:845` @ f3134cb2 | FACT |
| R1-E049 | frankensim defines `pub struct FlippingUnknown` | `frankensim/crates/fs-evidence/src/uncertainty.rs:847` @ 1db0c11699 | FACT |
| R1-E050 | frankensim defines `pub struct UnknownPlausibilityBound` | `frankensim/crates/fs-evidence/src/uncertainty.rs:788` @ 1db0c11699 | FACT |
| R1-E051 | fs-eproc defines `BettingEProcess` (line 60) and `PairwiseRace` (line 171) | `frankensim/crates/fs-eproc/src/lib.rs:60` @ 1db0c11699 | FACT |
| R1-E052 | fs-eproc provides `e_benjamini_hochberg` | `frankensim/crates/fs-eproc/src/lib.rs:483` @ 1db0c11699 | FACT |
| R1-E053 | fs-matdb holds "typed property claims with validity domains, uncertainty, and receipts" | `frankensim/crates/fs-matdb/Cargo.toml:8` @ 1db0c11699 | FACT |
| R1-E054 | asupersync HEAD is version 0.7.0 | `asupersync/Cargo.toml:24` @ 22b64e628 | FACT |
| R1-E055 | franken_accounting pins asupersync =0.5.0 at git rev 78b64636 | `franken_accounting/Cargo.toml:64` @ 455fd0fd | FACT |
| R1-E056 | fastmcp_rust pins asupersync =0.6.2 | `fastmcp_rust/Cargo.toml:44` @ 83e91863 | FACT |
| R1-E057 | frankensqlite depends on asupersync 0.7.0 | `frankensqlite/Cargo.toml:216` @ 17176dfe4 | FACT |
| R1-E058 | frankenscipy depends on asupersync 0.7.0 | `frankenscipy/Cargo.toml:55` @ f16c708bc | FACT |
| R1-E059 | frankentui's runtime takes asupersync 0.7.0 as an optional dependency | `frankentui/crates/ftui-runtime/Cargo.toml:82` @ 0cfce8dd | FACT |
| R1-E060 | Forestry L1: bind work to the wedge with milestone-locked allowlists (GATE-SCOPE-01) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:551` (wt 2026-11-28) | FACT |
| R1-E061 | Forestry's confirmation alpha spending is α_i = α/[i(i+1)] | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:343` (wt 2026-11-28) | FACT |
| R1-E062 | Forestry: 14 null requests without spending give a 51.23% false promotion | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:5538` (wt 2026-11-28) | FACT |
| R1-E063 | Forestry: α_i spending over 200 fresh requests gives 4.86% (bound 4.98%) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:5539` (wt 2026-11-28) | FACT |
| R1-E064 | Forestry: fixed-n one-sided α = 0.05, power 0.8 gives n = 6.18/δ² (δ = 0.2 → 155) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1190` (wt 2026-11-28) | FACT |
| R1-E065 | Forestry: lane n_eff = periods × m/(1 + (m − 1)ρ) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1202` (wt 2026-11-28) | FACT |
| R1-E066 | Forestry NL-12: hindcast scores yield HindcastOnly, never Calibrated | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:726` (wt 2026-11-28) | FACT |
| R1-E067 | Forestry's NoClaimFlags is zero-sized and serializes six constant false fields | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1484` (wt 2026-11-28) | FACT |
| R1-E068 | Forestry promotion is intersection-union with non-inferiority against BL-2 (ADR-GYM-07) | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:241` (wt 2026-11-28) | FACT |
| R1-E069 | Forestry runs the sealer under a separate OS user | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:1578` (wt 2026-11-28) | FACT |
| R1-E070 | Forestry BET-2: every reachable planted exploit is refused 20 of 20 | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:424` (wt 2026-11-28) | FACT |
| R1-E071 | Forestry dispatch: δ $0.50/t needs 283/343/681 effective loads (SD $3/t) at α = 0.05 / request 1 / request 10 | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:6686` (wt 2026-11-28) | FACT |
| R1-E072 | Forestry: dispatch mandates need a registered effect ≥ $1.50/t or pooled owners | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:6403` (wt 2026-11-28) | FACT |
| R1-E073 | Forestry's autonomy ladder starts at L0 Sim (sealed worlds only) and runs to L4 Delegate | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:6407` (wt 2026-11-28) | FACT |
| R1-E074 | Forestry's V_cont reference grid uses G = 975 cells, H_c = 60, K = 9 | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:2406` (wt 2026-11-28) | FACT |
| R1-E075 | Railroads: "Agents fork belief, never truth" | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:924` (wt 2026-11-28) | FACT |
| R1-E076 | Railroads BET-11: requirements-then-value scoring resists gaming | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:799` (wt 2026-11-28) | FACT |
| R1-E077 | Refining season kinds: Ops 30–90 d, Planning 1–2 yr, Reliability 4–6 yr, Capital 10–20 yr | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:5726` (wt 2026-11-28) | FACT |
| R1-E078 | Refining requires neighbouring cadences to differ by ≥ 4× | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:5736` (wt 2026-11-28) | FACT |
| R1-E079 | Pipelines GATE-GYM-VALIDITY-01: ≥ 8 agents, ρ ≥ 0.5, lower 90% bound above zero | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:2247` (wt 2026-11-28) | FACT |
| R1-E080 | Pipelines designs each family for ≥ 35 resolutions per participant-year | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:2249` (wt 2026-11-28) | FACT |
| R1-E081 | Pipelines cites Skalse et al. (NeurIPS 2022): no non-trivial score is unhackable | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:9309` (wt 2026-11-28) | FACT |
| R1-E082 | Chemistry defines null comparators NULL-0/1/2/R | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:107` (wt 2026-11-28) | FACT |
| R1-E083 | DR1's depleting-quarry DCF states NPV ≈ $114M | DR1:343 | FACT |
| R1-E084 | Recomputed under DR1:343's stated inputs (end-of-year, 10%), NPV = $104.07M, or $109.85M with land; DR1 omits the $10M t = 0 development | DR1:343; recomputation 2026-11-28 | FACT |
| R1-E085 | Delivered cost: quarry A $24.72/t beats quarry B $25.60/t despite a $2/t higher gate price | DR1:332; recomputed | FACT |
| R1-E086 | Haul at $110/h, 24 t, 35 mph, 0.5 h fixed: $4.91, $7.53, $12.77 per t at 10, 20, 40 miles | DR2:142; recomputed | FACT |
| R1-E087 | DR1 names five incentive pathologies (tons, average price, EBITDA, unit cost, short-term return) | DR1:220 | FACT |
| R1-E088 | DR1 lists three accounting errors, including overproducing inventory to lower absorbed cost | DR1:132 | FACT |
| R1-E089 | DR1 says every per-ton statistic must state its denominator (five bases) | DR1:365 | FACT |
| R1-E090 | USGS estimates aggregate production partly from MSHA hours for nonrespondents | DR1:257 | FACT[U] |
| R1-E091 | DR1 lists traps: DOT bid prices include trucking and margin; hours are not tonnage; stockpile is not sales | DR1:261 | FACT |
| R1-E092 | MSHA OGI: M/NM operators are not required to report production; files refresh every Friday | https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp (accessed 2026-11-28) | FACT |
| R1-E093 | The USGS crushed stone page lists the 2026 Q2 quarterly MIS as the most recent | https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information (accessed 2026-11-28) | FACT |
| R1-E094 | BLS WPU1321 is monthly, base 1982, and its latest observation is Oct 2026 (preliminary) | https://data.bls.gov/timeseries/WPU1321 (accessed 2026-11-28) | FACT |
| R1-E095 | Vulcan Q3 2026: 62.7 Mt shipped vs 64.7 Mt; freight-adjusted ASP $22.84 vs $22.01; +5% mix-adjusted | https://www.sec.gov/Archives/edgar/data/0001396009/000114036126041095/ef20084525_ex99-1.htm (accessed 2026-11-28) | FACT |
| R1-E096 | Vulcan Q3 2026 cash gross profit was $11.95/t vs $11.84/t; unit cash cost +7%, or $0.72/t; released 2026-10-29 | same URL as R1-E095 (accessed 2026-11-28) | FACT |
| R1-E097 | CRH completed its $8.5B acquisition of Arcosa on 2026-10-23 | DR1:23 | FACT[U] |
| R1-E098 | Quikrete took Summit Materials private in 2025 at about $11.5B EV | DR2:81 | FACT[U] |
| R1-E099 | Vulcan's 16.6 Bt reserves against 227.7 Mt of 2025 production is about 73 years | DR2:152; recomputed 72.9 | FACT |
| R1-E100 | DR2 lists antitrust controls among the risks of dynamic quote and pricing AI | DR2:282 | FACT |

---

*End of R1. 100 evidence rows. Nothing outside `franken_aggregates/planning/research/` was modified.*
