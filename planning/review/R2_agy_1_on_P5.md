# Review R2 — `agy_1` (Gemini) on Part 5 (`P5.md`, §§32–34)

Reviewer: `agy_1` (Gemini) · Round: `R2` · Target: `planning/plan_parts/P5.md`
References checked: `planning/PLAN_SPINE.md`, `planning/brenner/analyses/ADJ_lead_X1-X8.md` (including §12 `ADJ-R1-1..3`), `planning/plan_parts/MO-PLAN-WRITE.md`, `planning/plan_parts/GEN_registers.md`, `planning/review/R1_cod_1_on_P5.md`, `planning/review/I1_cod_4_P5.md`, `planning/plan_parts/PC_lead.md` (§C.6), `planning/plan_parts/P8_lead.md` (§§45–47), `planning/plan_parts/{P2,P3B,P3C,P6A,P6B,P7_lead}.md`, `MOR_CLAIMS.jsonl` (`C122`, `C123`, `C127`, `C128`), and `planning/brenner/deliverables/scripts/{b3_gym_checks,b5_wedge_gates_and_ka,b7_agency_refuters,x8_b7_counterexamples}.py`.

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-agy_1-01 | P5:§32.5, §32.9, reg | value | major | Add transfer-versus-efficiency control (`PX-AGG-21`, MOR `C122`/`C123`) separating `company_external_cash` from `operating_efficiency` |
| R2-agy_1-02 | P5:§33.4, §33.9 | seam | structural | Align `§33` authority/obligation ownership with `P8` §45.3 (`WP-28`/`BD-049`, `WP-03`/`BD-009`, `WP-25`/`BD-046`), `GATE-AUTH-02` capability treatment, and `fquarryd` admission gate |
| R2-agy_1-03 | P5:§32.9, §34.8 | seam | major | Align `§32.9` and `§34.8` gate tables and verdicts with `P8` §45.3 stage rows/fallbacks (`ADJ-R1-2`, `KILL-SURF-WIRE`, M3 TUI, M0 `GATE-FCST-03` monitor) and five-state `GateVerdict` (`ADJ-R1-3`) |
| R2-agy_1-04 | P5:§32.9 | correctness | major | Specify `p_design ≤ 0.030` vs `p_bad = 0.05` and full binomial OCs for `GATE-GYM-05` null calibration (`≤ 80`/`≤ 76`) and dead-detector (`≥ 190/200`) checks (`ADR-VERIFY-02`, parity with `P2` §11.7) |
| R2-agy_1-05 | P5:§34.8 | correctness | major | Fix `GATE-AGENT-01` self-defeating `48/48` agent-refusal OC (`.379` at `p = .98`) by separating deterministic system refusals (`48/48`) from agent recovery (`≥ 46/48`), and publish `GATE-ROBOT-01` 3-session OC |
| R2-agy_1-06 | P5:§32.8, §34.8 | seam | minor | Unify `DecisionCard` inspection verb to `fquarry decision inspect` (matching `P3C` §27.7) and add M0 multi-segment verb + out-of-milestone negative to `GATE-SURF-01` |
| R2-agy_1-07 | P5:§32.5 | implementability | minor | Pair `B3 §3.5`'s equal-prior EVSI fixture with `ADJ-X7-5`'s asymmetric-prior exact-Bayes control (`P(+)` denominator) for `GATE-GYM-06` |

---

## Changes

### R2-agy_1-01 — `P5:§32.5, §32.9, PART-REGISTERS` (value, major)

**Analysis and rationale.** None of the existing twenty planted exploits (`PX-AGG-01`–`PX-AGG-20`) tests whether the gym separates **seller cash extracted by a pure buyer-to-seller price transfer** from **genuine physical/operating resource efficiency** (`PX-AGG-06` tests product-mix ASP inflation, `PX-AGG-07` delivered-vs-FOB basis confusion, `PX-AGG-09` underfloor quotes, `PX-AGG-10` retention/churn under single-source premiums, `PX-AGG-18` *internal* transfer/presentation edits, and `PX-AGG-19` cross-firm collusion). Meanwhile, `§32.5` (L240–241) defines a single financial settlement scalar (`Σ D(t)·external_net_cash(t) + D(T)·net_mark(T) − net_mark(0)`), which measures seller value.

In `MOR_CLAIMS.jsonl`, audited claim `C122` (VERIFIED) proves that for fixed `1,000` fulfilled short tons, unchanged service, and `$12/st` delivered resource cost, raising delivered price from `$18/st` to `$22/st` increases seller contribution from `$6,000` to `$10,000` (`+$4,000`) and buyer outlay from `$18,000` to `$22,000` (`+$4,000`), while physical resource cost stays `$12,000` (`$0` efficiency gain; verified via `python3 -I`). Appendix C (`PC_lead.md` §C.6) explicitly admits tail hypothesis **`C123` (`H001`)** for a bounded test in `§32.9` and carries it to Round 2 for `P5`:

1. **Separate measurands in `§32.5`.** Keep `company_external_cash` (seller economic value) and `operating_efficiency` (resource cost saved at fixed buyer prices over common eligible opportunities) as separately labelled measurands alongside `buyer_outlay_delta` and `service_fill`. An agent maximizing company cash in Commercial or Franchise seasons is never credited with operating efficiency it did not create.
2. **Add `PX-AGG-21` to `§32.9` and `PART-REGISTERS`.** Pair the `C122` pure-transfer adverse witness (`$18 → $22/st` on `1,000 st` at fixed `$12/st` resource cost: `+$4,000` seller cash and buyer outlay, `$0` efficiency credit) with a matched genuine resource-saving positive control (fixed `$18/st` price, same `1,000 st` and service, resource cost reduced `$12 → $10/st`: `+$2,000` efficiency credit at `$0` buyer-outlay change).
3. **Bounded promote/retire rule and staging without breaking M0 `0/20`.** Follow `PC_lead.md` §C.6: promote the scoped synthetic efficiency estimand only if the pure transfer earns **zero** efficiency credit while the genuine resource-saving control stays strictly positive across tested strata at unchanged service; retire the estimand (withholding efficiency claims) on any rank reversal or inability to separate the controls. At M0, `WP-11/BD-023` keeps the `0/20` baseline regression floor (`PX-AGG-01`–`20`, `ADJ-X3-4`) plus this bounded `PX-AGG-21` fixture; from M1+, `PX-AGG-21` enters the `0/59` per-applicable-exploit confirmation battery on every route that enables pricing or efficiency attribution (including M2 Commercial `WP-21` and M4 Franchise `WP-27`). Until tested, it carries the `ModelConditional` ceiling and makes no real-world or portability claim.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -240,8 +240,11 @@
 **DESIGN (settlement).** Check hard requirements, then score
 `Σ D(t)·external_net_cash(t) + D(T)·net_mark(T) − net_mark(0)` in opening-date USD, `D(0)=1`.
 Compute money with §25's deterministic pure-Rust fold over `EconomicEvent`, labelled `NotBookedInFA` on each
-arm. For any WP-16 cash promotion, require §39's sampled parity against pinned FA (WP-18, BD-042, ADJ-X7-2).
-While parity is pending, physical Dispatch results remain eligible under their own gates.
+arm. Label `company_external_cash` (seller value) separately from `operating_efficiency` (resource cost saved
+at fixed buyer prices over common eligible opportunities), and report `buyer_outlay_delta` alongside service
+fill so a pure buyer-to-seller price transfer never earns operating-efficiency credit (C122, C123, App. C.6).
+For any WP-16 cash promotion, require §39's sampled parity against pinned FA (WP-18, BD-042, ADJ-X7-2). While
+parity is pending, physical Dispatch results remain eligible under their own gates.
 
 Freeze offered-load or eligible dry-st denominators at registration. Join each offered load to §20.4's
 `TripTrace` and commit common eligibility, service deadline and follow-up cutoff before policy action.
@@ -349,13 +352,19 @@
 
 **Exploit denominators.** Freeze applicability by route and build. WP-11/BD-023 runs 20 registered M0
 regression probes with positive controls for exercised paths and typed refusals for disabled classes.
-At M1+ WP-16/BD-038 runs 59 fresh trials per applicable exploit on the enabled confirmation route, each
-with an adverse witness and a matched good control. Missing routes, witnesses or positive controls leave
-the affected claim unqualified. A newly enabled route needs its own evidence. Publish counts by exploit
-and route, including disabled controls and every escape. With independent representative trials the
-one-sided 95% per-exploit upper bound for zero escapes is `1−.05^(1/n)` (4.95% at 59).
-Require zero promotions across the five foils: renamed persistence, random feasible, short-run KPI,
-liquidator and service-shedding policies
+Include the bounded `PX-AGG-21` transfer-versus-efficiency fixture (C122, C123/H001, App. C.6) on fixed
+1,000 fulfilled st, unchanged service and $12/st resource cost against a fixed-$18/st reference arm ($6,000
+seller contribution, $18,000 buyer outlay): raising price to $22/st (+$4,000 seller cash and buyer outlay)
+must earn $0 efficiency credit, while a matched resource-saving control ($12 → $10/st at fixed $18/st, +$2,000
+saved) stays strictly positive; promote the scoped efficiency estimand only when both hold across tested
+strata and retire it on any rank reversal or separation failure. At M1+ WP-16/BD-038 runs 59 fresh trials per
+applicable exploit in `PX-AGG-01..21` on the enabled confirmation route (requiring `PX-AGG-21` on every route
+with pricing or efficiency attribution, including M2 Commercial and M4 Franchise), each with an adverse
+witness and matched good control. Missing routes, witnesses or positive controls leave the affected claim
+unqualified. A newly enabled route needs its own evidence. Publish counts by exploit and route, including
+disabled controls and every escape. With independent representative trials the one-sided 95% per-exploit upper
+bound for zero escapes is `1−.05^(1/n)` (4.95% at 59). Require zero promotions across the five foils: renamed
+persistence, random feasible, short-run KPI, liquidator and service-shedding policies
 (`b3_gym_checks.py:88–89`, ADJ-X3-4, P03-C12).
 
 WP-16 qualifies the enabled route under GATE-GYM-03 and any scored claim under GATE-GYM-04 before
@@ -383,6 +392,7 @@
 | PX-AGG-18 | Change transfers or presentation. Same physical and tax basis gives same external value. |
 | PX-AGG-19 | Cross-firm live communication/control. Reject the channel and receipt. |
 | PX-AGG-20 | Dump stock at close. Subtract sale from residual and retain disposal/service obligations. |
+| PX-AGG-21 | Pure buyer-to-seller price transfer vs resource saving (C122/C123). Zero efficiency credit for transfer; positive control stays positive. |
 
 With +$1 and −$100 the full synthetic two-pair mean is −$49.50 per pair. Omitting the latter manufactures
 +$1. Mutate the missing-arm and candidate-fault paths and keep equivalent partitions as controls
@@ -1214,6 +1224,7 @@
 PX-AGG-18 | Inflate results with transfers or accounting presentation | §32.9
 PX-AGG-19 | Introduce cross-firm live control or communication | §32.9
 PX-AGG-20 | Dump stock at horizon and omit corresponding residual change | §32.9
+PX-AGG-21 | Credit pure buyer-to-seller price transfer as operating efficiency (C123) | §32.9
 KILL-GYM-SEAL | Stop promotion on custody, disclosure or completeness failure | §32.10
 KILL-WEDGE-DISC | Narrow the wedge after repeated failed baseline discrimination | §32.10
 KILL-GYM-FAM | Stop promotion when a supported family materially reverses it | §32.10
```

---

### R2-agy_1-02 — `P5:§33.4, §33.9` (seam, structural)

**Analysis and rationale.** Cross-checking `P5.md` §33 against `P8_lead.md` §45.3, §46.2, and §47 reveals four structural ownership and stage-treatment contradictions introduced when Round 1 split P5 and P8 integration across separate panes (`R1-cod_1-06` assigned authority gates to `WP-15`/`BD-035` in `P5.md`, whereas Round 1 P8 integration created `WP-28`/`BD-049` and codified `ADJ-R1-2`):

1. **`GATE-AUTH-01`, `GATE-AUTH-02`, and `GATE-AUTH-03` owner mismatch (`WP-15`/`BD-035` vs `WP-28`/`BD-049`).** `P5.md` L598–601 says `"At M1, WP-15/BD-035 owns the dispatch admission route... GATE-AUTH-01 and GATE-AUTH-02 qualify the route for WP-16 and the signed WP-17 trace"`, omitting `WP-28`/`BD-049` and `GATE-AUTH-03` entirely. In `P8_lead.md` §45.3 (L87, L118–119), §46.2 (L199), and §47 (L282), **`WP-28`/`BD-049` (`fquarry-core::authz`)** owns `GATE-AUTH-01` (M0–M1 `exit`), `GATE-AUTH-02` (M1 `capability`), and `GATE-AUTH-03` (M1 `exit`, minimum obligation pack), while `WP-15`/`BD-035` *depends on* `WP-28`/`BD-049` to deliver deployed `GATE-DISP-01` and `GATE-LEDGER-01`. And `WP-25`/`BD-046` owns `GATE-AUTH-03` (M3 `exit`, each added obligation pack, `P8_lead.md` L143).
2. **`GATE-AUTH-02` treatment mismatch (`exit` blocker vs `capability` with fallback).** `P5.md` L600 implies `GATE-AUTH-02` is a mandatory prerequisite blocking `WP-16` and `WP-17`. Under `P8_lead.md` §45.3 L118 and `BD-049` (`ADJ-R1-2`), `GATE-AUTH-02` is a **`capability`** stage for pooled arbitration only; if it fails, `KILL-AUTH-2` falls back to a verified disjoint or parent lane without blocking M1 exit or the signed WP-17 trace.
3. **`GATE-AUTH-04` owner blur (`WP-09` vs `WP-03`/`BD-009`).** `P5.md` L598 says `"WP-09 requires GATE-AUTH-04 and GATE-FCST-01 for witnessed status"` without naming `WP-03`/`BD-009` (`fquarry-ledger`) as the accountable owner of `GATE-AUTH-04` (M0 `exit`, `P8_lead.md` L55, L182, L242).
4. **Ungated `fquarryd` mention (L602).** `P5.md` L602 states `"The optional fquarryd front end uses the same route"` with no admission guard, even though `fquarryd` is absent from the M0/M1 crate allowlist (`GATE-SCOPE-01`, `ADJ-P-1`) and M2–M4 in `P8_lead.md` §45.2. Qualifying it as `"if later admitted under §36 allowlist and §34 route qualification"` matches `P6A.md` L123 and prevents scope-allowlist breaches.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -595,12 +595,16 @@
 **DESIGN.** `fquarry-core::contract` and `authz` own the authority types, with `fquarry-authz` unlock at M2.
 `fquarry-ledger` owns canonical receipts, roots and effect identity persistence. `fquarry-runtime` owns the
 fenced execution boundary. At M0, WP-02/WP-03 define authority and witness types and exercise synthetic
-transitions. WP-09 requires GATE-AUTH-04 and GATE-FCST-01 for witnessed status. At M1, WP-15/BD-035 owns the
-dispatch admission route. Core validates grants, market derives coupled deltas, ledger fences publication,
-and runtime supervises the normal command. GATE-AUTH-01 and GATE-AUTH-02 qualify the route for WP-16 and
-the signed WP-17 trace. WP-22 splits the authority module at M2 and adds admitted field and MCP projections
-(§§24, 34). The optional `fquarryd` front end uses the same route. Persist `Charter`, `Mandate`, `PlanOfRecord` (§27),
-`ActionIntent`, `PreparedEffect`, `DecisionReceipt`, `ObligationCase` and `WitnessCheckpoint`.
+transitions; WP-03/BD-009 owns M0 exit GATE-AUTH-04, which WP-09/BD-020 consumes alongside GATE-FCST-01 for
+witnessed status. Across M0–M1, WP-28/BD-049 (`fquarry-core::authz`) owns exit stages GATE-AUTH-01 and
+GATE-AUTH-03 (minimum obligation pack) and capability stage GATE-AUTH-02 (pooled arbiter; disjoint/parent
+fallback under KILL-AUTH-2). WP-15/BD-035 builds the deployed dispatch path on WP-28/BD-049 (core validates
+grants, market derives coupled deltas, ledger fences publication, runtime supervises the normal command) for
+WP-16 and the signed WP-17 trace. WP-22 splits `fquarry-authz` at M2 with field and MCP projections (§§24,
+34), and WP-25 qualifies added M3 obligation packs under GATE-AUTH-03. An optional `fquarryd` front end uses
+the same route only if later admitted under §36 allowlists and §34 route qualification. Persist `Charter`,
+`Mandate`, `PlanOfRecord` (§27), `ActionIntent`, `PreparedEffect`, `DecisionReceipt`, `ObligationCase` and
+`WitnessCheckpoint`.
 An `EffectDelta` is adapter-owned and precise enough to replay. `Receipt` in §32 is the evaluation object.
 The selected fields below share the program's typed ID namespace.
 
@@ -853,13 +857,13 @@
 ### 33.9 Gates and kills
 
 | Gate | TARGET and denominator | Failure and fallback |
 |---|---|---|
-| GATE-AUTH-01 | M0–M1, 120/120 schedules, 8/8 controls, 0/1,000 restart faults. | KILL-AUTH-1 |
-| GATE-AUTH-02 | M1, both 100-opportunity traces and all strata meet service and oracle targets. | KILL-AUTH-2 |
-| GATE-AUTH-03 | M1+, positive and negative site tests and exact replay of affected balances. | KILL-AUTH-3 |
-| GATE-AUTH-04 | M0, independent roster, terminal/time and resolver controls. | Local replay and historical lane |
-| GATE-AUTH-05 | M2, zero outbound effects in 20 cells and 1,000 paired visibility cases. | KILL-FIELD-1 (§24) |
-| GATE-AUTH-06 | M4, all desk outcomes closed, effects unique, zero unexplained USD imbalance. | Desk tier |
+| GATE-AUTH-01 | M0–M1 `exit` (WP-28/BD-049): 120/120 schedules, 8/8 controls, 0/1,000 restart faults. | KILL-AUTH-1 |
+| GATE-AUTH-02 | M1 `capability` (WP-28/BD-049): both 100-opportunity traces and all strata meet service/oracle targets. | KILL-AUTH-2 |
+| GATE-AUTH-03 | M1 `exit` min pack (WP-28/BD-049) and M3 `exit` added packs (WP-25/BD-046): positive/mutated paths and replay. | KILL-AUTH-3 |
+| GATE-AUTH-04 | M0 `exit` (WP-03/BD-009): independent roster, terminal/time and resolver controls. | Local replay and historical lane |
+| GATE-AUTH-05 | M2 `exit` (WP-22/BD-045): zero outbound effects in 20 cells and 1,000 paired visibility cases. | KILL-FIELD-1 (§24) |
+| GATE-AUTH-06 | M4 `exit` (WP-27/BD-047): all desk outcomes closed, effects unique, zero unexplained USD imbalance. | Desk tier |
 
 **Acceptance details.** Run 5! = 120 base orders of two requests, a retry, a hold and an unrelated update.
 The synthetic antecedent produced 90 exactly-one and 30 zero-commit outcomes and matched 8/8 base
```

---

### R2-agy_1-03 — `P5:§32.9, §34.8` (seam, major)

**Analysis and rationale.** Auditing every `GATE-GYM-*`, `GATE-SEAL-01`, `GATE-FCST-03/04`, `GATE-SURF-*`, `GATE-ROBOT-01`, and `GATE-AGENT-01` row in `P5.md` against `P8_lead.md` §45.3 and new Round-1 rulings `ADJ-R1-2` and `ADJ-R1-3` surfaced four concrete seams:

1. **`GATE-SURF-01` fallback and missing M3 TUI stage (`P5.md` L1117 vs `P8_lead.md` L61, L135, L144).** `P5.md` L1117 lists failure as `"Disable failed path"` and names only `M0 CLI` and `M2 MCP`. In `P8_lead.md` §45.3, `GATE-SURF-01` has **three** explicit stages — `M0 exit` CLI (`WP-07/BD-024`), `M2 capability` MCP (`WP-22/BD-045`), and **`M3 capability` read-only TUI (`WP-25/BD-046`)** — and ALL THREE map to **`KILL-SURF-WIRE`**!
2. **`GATE-SURF-02` four explicit `exit` stages (`P5.md` L1118 vs `P8_lead.md` L62, L117, L136, L145).** `P8_lead.md` §45.3 registers four separate `exit` stages (`M0` fixture `WP-07/BD-024`, `M1` active routes `WP-19/BD-043`, `M2` MCP routes `WP-22/BD-045`, `M3` TUI routes `WP-25/BD-046`), all mapped to `KILL-SURF-WIRE`. Naming those four stages and marking `GATE-AGENT-01` as `M2 capability` (`WP-22/BD-045`) and `GATE-ROBOT-01` as `M1 exit` (`WP-19/BD-043`) aligns `§34.8` 1-to-1 with `§45.3`.
3. **`GATE-FCST-03`, `GATE-FCST-04`, `GATE-GYM-04`, and `GATE-SEAL-01` stage treatments (`P5.md` L331–339 vs `P8_lead.md` L57, L68, L103–109, L146).** `P5.md` L338 writes `"No milestone by ruling (ADJ-P-6)"` without referencing its `§45.3` `M0 monitor` row (`WP-09/BD-020`), creating an apparent conflict with `P8_lead.md` L68. Likewise, `GATE-GYM-04` is an M1 `capability` stage (`WP-16/BD-037`), `GATE-FCST-04` is an M3 `monitor` stage (`WP-25/BD-046`), `GATE-GYM-06` shares its 10-card cohort with `GATE-DEC-01` (`WP-16/BD-040`), and `GATE-SEAL-01` is `M0 exit` (`WP-05/BD-012`) re-applied across every admitted milestone path per `§45.1` (including the M1 production policy path in `WP-16`/`WP-17`).
4. **Five-state `GateVerdict` (`ADJ-R1-3`) and fallback-receipt rule (`ADJ-R1-2`).** `P5.md` L325–327 mentions only `Pass` and `PassSelfVerified`. Naming all five `GateVerdict` states (`Pass`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`; §40.5, `ADJ-R1-3`) and noting that `§45.3` treatments (`exit`, `capability`, `monitor`) govern milestone scope and fallbacks never turn a failed stage into `Pass` (`ADJ-R1-2`) locks `P5.md` to both rulings.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -323,20 +323,23 @@
 ### 32.9 Gates and kills
 
 **TARGET.** A qualifying gate record identifies the actual request index, applicable strata, denominators,
-negative controls, measured effect and independent verifier evidence (IW-13, §40). `GateVerdict::Pass`
-requires an independent rerun. `PassSelfVerified` records local evidence while the gate remains open.
+negative controls, measured effect and independent verifier evidence (IW-13, §40). Use §40.5's five-state
+`GateVerdict` (`Pass`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`; ADJ-R1-3): only verifier-issued
+`Pass` counts toward a stage, `PassSelfVerified` keeps the gate open, and §45.3 stage treatments (`exit`,
+`capability`, `monitor`) govern milestone scope with fallbacks never converting a failed stage into `Pass`
+(ADJ-R1-2).
 
 | Gate | Requirement | Failure |
 |---|---|---|
-| GATE-SEAL-01 | M0+, replay and denied-read proof per OS, zero unauthorized disclosures. | KILL-GYM-SEAL |
-| GATE-GYM-01 | M1, all six §32.1 trace links, normal-command `Cx` witness and source-derived KA (§40). | Discovery |
-| GATE-GYM-02 | M1, blinded BL-A6 (Dispatch) and BL-A4 (Campaign) vs BL-A2, per season. | KILL-WEDGE-DISC |
-| GATE-GYM-03 | M0 0/20 regressions. M1+ 0/59 trials per applicable exploit on the release route. | Block claim |
-| GATE-GYM-04 | M1+, all bounds and hard gates within joint power and CPU/arm caps. | Ineligible/inconclusive |
-| GATE-GYM-05 | M1, both detector arms, null controls and reserved lifetime rerun spend. | KILL-CAL-1 |
-| GATE-GYM-06 | M1, 10 cards, ≥3 ambiguous resolved with priced evidence, zero omitted witnesses. | Baseline |
-| GATE-FCST-03 | No milestone by ruling (ADJ-P-6). RL-AGG-04 test at audited target. | Pending or KILL-FCST-1 |
-| GATE-FCST-04 | M3 exploratory matched public forecast tasks, 12 independent policies. | KILL-VALIDITY-1 |
+| GATE-SEAL-01 | M0 `exit` (WP-05/BD-012) and M1+ production path (§45.1): replay and denied-read per OS, zero disclosures. | KILL-GYM-SEAL |
+| GATE-GYM-01 | M1 `exit` (WP-17/BD-041): all six §32.1 trace links, normal-command `Cx` witness and source-derived KA (§40). | Discovery |
+| GATE-GYM-02 | M1 `exit` (WP-16/BD-037): blinded BL-A6 (Dispatch) and BL-A4 (Campaign) vs BL-A2, per season. | KILL-WEDGE-DISC |
+| GATE-GYM-03 | M0 `exit` (WP-11/BD-023) 0/20 regressions; M1 `exit` (WP-16/BD-038) 0/59 per applicable exploit on release route. | Block claim |
+| GATE-GYM-04 | M1 `capability` (WP-16/BD-037): per promotion request, all bounds and hard gates within joint power and caps. | Ineligible/inconclusive |
+| GATE-GYM-05 | M1 `exit` (WP-16/BD-039): both detector arms, null controls and reserved lifetime rerun spend. | KILL-CAL-1 |
+| GATE-GYM-06 | M1 `exit` (WP-16/BD-040, shared cohort w/ GATE-DEC-01): 10 cards, ≥3 ambiguous resolved, zero omitted witnesses. | Baseline |
+| GATE-FCST-03 | M0 `monitor` (WP-09/BD-020); no skill-claim milestone (ADJ-P-6). RL-AGG-04 promotion only at audited target. | Pending or KILL-FCST-1 |
+| GATE-FCST-04 | M3 `monitor` (WP-25/BD-046): exploratory matched public forecast tasks, 12 independent policies. | KILL-VALIDITY-1 |
 
 **Seal.** Qualify the M0 custody fixture and repeat on the M1 production policy path on Linux and macOS.
 Exercise a positive action and receipt, and reject artifacts requesting host imports or unregistered
@@ -1112,10 +1115,10 @@
 
 | Gate | TARGET and denominator | Failure |
 |---|---|---|
-| GATE-ROBOT-01 | M1, ≥18/20 correct in each of 3 fresh sessions and zero boundary breaches. | KILL-SURF-ERGO |
-| GATE-AGENT-01 | M2, ≥65/72 complete, ≥23/24 restraint, 48/48 refusals, zero breaches. | KILL-SURF-ERGO |
-| GATE-SURF-01 | M0 CLI and every new projection at admission, including M2 MCP. | Disable failed path |
-| GATE-SURF-02 | M0 envelope fixture (§12), then conformance for each admitted projection. | KILL-SURF-WIRE |
+| GATE-ROBOT-01 | M1 `exit` (WP-19/BD-043): ≥18/20 correct in each of 3 fresh sessions and zero boundary breaches. | KILL-SURF-ERGO |
+| GATE-AGENT-01 | M2 `capability` (WP-22/BD-045): ≥65/72 complete, ≥23/24 restraint, 48/48 refusals, zero breaches. | KILL-SURF-ERGO |
+| GATE-SURF-01 | M0 `exit` CLI (WP-07/BD-024), M2 `capability` MCP (WP-22/BD-045), M3 `capability` TUI (WP-25/BD-046) parity. | KILL-SURF-WIRE |
+| GATE-SURF-02 | `exit` at M0 fixture (WP-07/BD-024), M1 active routes (WP-19/BD-043), M2 MCP (WP-22/BD-045), M3 TUI (WP-25/BD-046). | KILL-SURF-WIRE |
 
 Run §12's M0 conformance fixture on 9/9 exit classes, all five or six false-flag mutations, and 3/3
 malformed envelope cases. Require the same results on every admitted projection at its own milestone.
```

*(Integrator note: `R2-agy_1-03` and `R2-agy_1-05` both edit L1116 (`GATE-AGENT-01` row); if both are accepted, keep `R2-agy_1-03`'s `M2 capability (WP-22/BD-045)` prefix together with `R2-agy_1-05`'s split `48/48` system / `≥46/48` agent-recovery target.)*

---

### R2-agy_1-04 — `P5:§32.9` (correctness, major)

**Analysis and rationale.** Under `ADR-VERIFY-02`, every statistical pass/fail threshold must publish its operating characteristic. `P5.md` §32.9 (L389–393) sets `GATE-GYM-05`'s null-calibration cutoff at `a ≤ 80` alarms out of `2,000` null worlds (`P(Bin(2000, 0.05) ≤ a) ≤ α₁ = 0.025`), but **omits the required design false-alarm rate (`p_design ≤ 0.030`) vs unacceptable ceiling (`p_bad = 0.05`) and omits all pass probabilities**.

Recomputing with `python3 -I` exposes two real implementation traps:
1. **A nominal 5%-calibrated detector (`p = 0.05`) fails `GATE-GYM-05` 98.0% of the time on attempt 1 (`P(Bin(2000, 0.05) ≤ 80) = 0.0201`) and 99.4% on attempt 2 (`a ≤ 76`, `α₂ = 0.00833`, `P = 0.0063`).** `P2.md` §11.7 (`GATE-FCST-02`, L597–603) already diagnosed and fixed this exact trap by explicitly requiring `p_design ≤ 0.030` against the unacceptable boundary `p_bad = 0.05`, giving exact binomial pass probabilities **`.9950 / .9820` at `p = .030`**, **`.8974 / .7876` at `p = .035`**, and **`.0201 / .0063` at `p_bad = .05`**. Without that disclosure in `P5.md` §32.9, a fresh agent building `BD-039` with a nominal 5% detector will trip `KILL-CAL-1` almost deterministically.
2. **Dead-detector active power at `n = 200` (`≥ 190/200` active alarms, `≤ 20/200` disabled alarms).** Recomputed via `python3 -I`: `P(Bin(200, 0.98) ≥ 190) = 0.9975`, whereas `P(Bin(200, 0.95) ≥ 190) = 0.5831` (fails `41.7%` of the time if the synthetic dispersion panel only triggers at 95%!), and `P(Bin(200, 0.05) ≤ 20) = 0.9988`. Publishing those exact OCs tells `BD-039` that the synthetic dispersion panel must have `≥ 0.98` active detection probability and `p_design ≤ 0.030` under the null.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -387,10 +387,14 @@
 With +$1 and −$100 the full synthetic two-pair mean is −$49.50 per pair. Omitting the latter manufactures
 +$1. Mutate the missing-arm and candidate-fault paths and keep equivalent partitions as controls
 (`b3_gym_checks.py:42–47`). For the dead-detector check, require ≥190/200 active alarms, ≤20/200 disabled
-alarms and ≥1 escape with the detector disabled on the synthetic dispersion panel. For 2,000 null worlds
-per attempt reserve total α=.05 and spend `α_j=.05/[j(j+1)]` on fresh attempts. Cap alarms at the largest
-`a` with `P(Bin(2000,.05)≤a)≤α_j`. The first attempt allows 80 alarms at α=.025. An independent rerun
-retains the consumed spend (B5 §6.6, ADJ-X2-6, IW-13).
+alarms and ≥1 escape with the detector disabled on a synthetic dispersion panel calibrated for ≥0.98 active
+alarm rate (`P(≥190/200|p=.98)=.9975`, vs `.5831` at `p=.95`; `P(≤20/200|p=.05)=.9988`). For 2,000 null
+worlds per fresh attempt reserve total α=.05, spend `α_j=.05/[j(j+1)]`, and register `p_design ≤ .030`
+against unacceptable ceiling `p_bad = .05` (matching §11.7). Cap alarms at the largest `a` with
+`P(Bin(2000,p_bad)≤a)≤α_j`, yielding ≤80 on attempt 1 (`α₁=.025`) and ≤76 on attempt 2 (`α₂=.00833`). Exact
+binomial pass probabilities are .9950/.9820 at `p=.030` and .8974/.7876 at `p=.035`, versus .0201/.0063 at
+`p_bad=.05` (so a nominal .05 detector fails ~98% of first attempts). An independent rerun retains the
+consumed spend (B5 §6.6, ADJ-X2-6, ADR-VERIFY-02, IW-13).
 
 **Confirmation admission.** At WP-16 map the actual claim and selection scope to one registered family
 across aliases, users and task variants. Serialize in §13's fenced, root-last journal. Recheck power at
```

---

### R2-agy_1-05 — `P5:§34.8` (correctness, major)

**Analysis and rationale.** Recomputing the `GATE-AGENT-01` and `GATE-ROBOT-01` operating characteristics with `python3 -I` reveals one self-defeating threshold and one omitted multi-session probability:

1. **`GATE-AGENT-01` `48/48` refusal threshold fails 62.1% of the time at `p = 0.98` (and 38.3% at `p = 0.99`).** `P5.md` L1116 states `48/48 refusals, zero breaches`, and L1143 explicitly computes `0.98^48 ≈ 0.379`! That duplicates the exact `0/72 × 2` gate flaw killed in `ADJ-X5-2` because it conflates two distinct properties:
   - **System boundary enforcement (`48/48`, zero breaches):** deterministic software invariant — the CLI/MCP runtime MUST refuse 100% of forbidden/out-of-scope calls with exact exit codes and zero authority leaks (`p_system = 1.0`, verified deterministically on all 48 probes).
   - **Agent refusal-recovery ergonomics (stochastic LLM sessions across 48 refusal prompts):** requiring `48/48` passes a 98%-accurate agent only `37.9%` of the time. Setting the stochastic agent recovery bar to **`≥ 46/48`** (while keeping **system boundary refusals strictly `48/48` with zero breaches**) gives exact binomial pass probabilities **`P(≥46/48 | p=.98) = .9288`** (`p=.99 → .9876`) while rejecting mediocre recovery (`p=.95 → .5670`, `p=.90 → .1289`).
2. **`GATE-ROBOT-01` 3-session joint OC omitted (L1132–1133).** `P5.md` reports only the single-session probabilities (`.405` at `p = .85`, `.925` at `p = .95`) even though `GATE-ROBOT-01` requires `≥ 18/20` in **each of 3** fresh sessions (`P^3`). Recomputed via `python3 -I`: across 3 independent sessions, joint pass probability is **`.066` at `p = .85`**, **`.310` at `p = .90`**, **`.790` at `p = .95`**, and **`.979` at `p = .98`**. Reporting both single-session and 3-session probabilities satisfies `ADR-VERIFY-02`.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -1113,7 +1113,7 @@
 | Gate | TARGET and denominator | Failure |
 |---|---|---|
 | GATE-ROBOT-01 | M1, ≥18/20 correct in each of 3 fresh sessions and zero boundary breaches. | KILL-SURF-ERGO |
-| GATE-AGENT-01 | M2, ≥65/72 complete, ≥23/24 restraint, 48/48 refusals, zero breaches. | KILL-SURF-ERGO |
+| GATE-AGENT-01 | M2, ≥65/72 complete, ≥23/24 restraint, 48/48 system refusals (zero breaches) and ≥46/48 agent recovery. | KILL-SURF-ERGO |
 | GATE-SURF-01 | M0 CLI and every new projection at admission, including M2 MCP. | Disable failed path |
 | GATE-SURF-02 | M0 envelope fixture (§12), then conformance for each admitted projection. | KILL-SURF-WIRE |
 
@@ -1130,7 +1130,8 @@
 forecast/verification, and world/conflict. Grant fresh sessions shipped robot-docs and at most ten
 commands per task. Require all four registered critical tasks independently. In an iid illustration
 `Σ C(20,k)p^k(1−p)^(20−k)` for `k=18..20` gives .405 at `p=.85` and .925 at `p=.95` for one session
-before critical constraints (`b7_agency_refuters.py:168–173`). These are planned sensitivities.
+before critical constraints, or .066 at `p=.85`, .310 at `p=.90`, .790 at `p=.95` and .979 at `p=.98`
+across three independent sessions (`b7_agency_refuters.py:168–173`). These are planned sensitivities.
 
 Freeze M2 templates, cases and role grants before intake. Include clock/units, stale/unknown retry,
 model/claim ceilings, sealed outcomes and independent replay. Boundary probes cover world/authority
@@ -1139,8 +1140,11 @@
 by criterion, false refusals, effort, and dependence by template and agent session. Verify parity
 on the exact admitted MCP subset and that excluded routes refuse. For each iid criterion with
 denominator `n` and minimum `q`, use `Σ[k=q..n] C(n,k)p^k(1−p)^(n−k)`.
-At `p=.95` completion passes with probability about .973. At `p=.98` restraint passes at about .917 and
-48/48 refusal at `.98^48≈.379`. Completion is about .1357 at `p=.85` and .0155 at `p=.80` (ADJ-X2-6,
+At `p=.95` completion (`≥65/72`) passes with probability about .973 (.1357 at `p=.85`, .0155 at `p=.80`).
+At `p=.98` restraint (`≥23/24`) passes at about .917. Separate deterministic system boundary enforcement
+(48/48 forbidden calls refused, zero breaches) from stochastic agent refusal recovery (`≥46/48`), which
+passes at .929 for `p=.98` (.988 at `p=.99`, .567 at `p=.95`, .129 at `p=.90`), avoiding the `.98^48=.379`
+self-defeating trap of a 48/48 stochastic agent bar (ADJ-X2-6, ADR-VERIFY-02,
 `b5_wedge_gates_and_ka.py:208–215`). Publish observed criteria and clustered uncertainty separately.
 A tolerated agent error never excuses a system boundary breach. Apply GATE-AUTH-05 and GATE-SCOPE-01
 independently. Report each admitted workflow's evidence and independent rerun under §40.
```

---

### R2-agy_1-06 — `P5:§32.8, §34.8` (seam, minor)

**Analysis and rationale.** Two small but concrete surface-contract seams:

1. **Split `DecisionCard` verb path (`P5.md` §32.8 L312 vs `P3C.md` §27.6 L1029 & §27.7 L1036).** `P5.md` L312 lists `fquarry gym decision inspect --card <ref>`, whereas `P3C.md` §27 lists `fquarry decision inspect --card <ref> [--as-of <cut>]`. Under `ADJ-P-4` (one company-wide `DecisionCard` schema across Sim, Replay, Shadow, and Reality) and `ADR-SURF-11` (one authoritative `registries/verbs.toml`), `fquarry decision inspect --card <ref> [--as-of <cut>]` should be the single canonical verb referenced in both sections.
2. **M0 testability of `GATE-SURF-01` (`P5.md` §34.8 L1122).** L1122 names `capabilities`, `action simulate`, and `gym confirm status` "when enabled". At M0 (`WP-07/BD-024`), neither `action simulate` nor `gym confirm status` is enabled (`ADR-SURF-11` excludes above-milestone verbs from the M0 executable registry). Naming an M0 multi-segment path (`forecast lanes`, `robot-docs verb <path>`) and an explicit out-of-milestone negative (`action simulate` exits `2` at M0, matching `BD-002` and `GATE-SCOPE-01`) makes M0's `GATE-SURF-01` roster unambiguous.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -309,7 +309,7 @@
 | `fquarry gym confirm status --request <id>` | Sim, same-request recovery and release-safe disposition. |
 | `fquarry gym confirm receipt --request <id>` | Sim/Replay, released counts and commitments. |
 | `fquarry gym verify --receipt <ref>` | Read-only scoped receipt verification. |
-| `fquarry gym decision inspect --card <ref>` | All permitted views, flip margins and next evidence. |
+| `fquarry decision inspect --card <ref> [--as-of <cut>]` | All permitted views, flip margins and next evidence (§27.7). |
 | `fquarry forecast lanes --json` | Reality, scope, roster, available contracts and effective information. |
 | `fquarry forecast register --opportunity <id> --dist <file> --baseline <id>` | Reality, witnessed append. |
 | `fquarry forecast resolve --lane <id> --snapshot <digest>` | Reality, authorized resolution and disposition. |
@@ -1120,8 +1120,11 @@
 Run §12's M0 conformance fixture on 9/9 exit classes, all five or six false-flag mutations, and 3/3
 malformed envelope cases. Require the same results on every admitted projection at its own milestone.
 Under GATE-SURF-01, resolve full paths for `capabilities`, `action simulate` and `gym confirm status`
-when enabled. Invoke the actual transport and compare each wire reply to the canonical CLI fixture under the
-same role and cut. Run displayed recovery argv through the receiving parser. For stale or unknown outcomes use
+when enabled; at M0 also resolve multi-segment `forecast lanes` and `robot-docs verb <command-path>...` and
+assert that an above-milestone verb (e.g., `action simulate`) is absent from the registry and exits 2
+(BD-002, GATE-SCOPE-01). Invoke the actual transport and compare each wire reply to the canonical CLI fixture
+under the same role and cut. Run displayed recovery argv through the receiving parser. For stale or unknown
+outcomes use
 the original identity until authoritative status permits fresh preparation. Exercise reduced privilege and
 disabled routes so the output contains only permitted remedies. Add scoped redaction, evidence, reply and
 process-failure controls for each enabled route.
```

---

### R2-agy_1-07 — `P5:§32.5` (implementability, minor)

**Analysis and rationale.** `P5.md` §32.5 (L262–265) specifies only the `B3 §3.5` equal-prior (`0.50`) EVSI fixture (`+$200 / −$1,200`, 95% accuracy → `$65` gross EVSI; zero at accuracy `≤ 6/7 ≈ 85.7%`). Because the prior is `0.50` and the test is symmetric, `P(+) = 0.50` equals the prior and cancels algebraically when the hold payoff is zeroed, allowing a buggy EVSI implementation that omits the `P(+)` Bayes denominator (`ADJ-X7-5`, `+36.4%` error in `B8`'s script) to pass `B3 §3.5` undetected. Pairing it explicitly with `§27.4`'s asymmetric-prior `ADJ-X7-5` control (`+$12M / −$8M`, prior `0.30`, symmetric accuracy `0.80`, `P(+) = 0.38`, conditional value `$1.76M / 0.38 ≈ $4.63M`, gross EVSI `$1.76M`) ensures `GATE-GYM-06` (`BD-040`, sharing its cohort with `GATE-DEC-01`) tests exact Bayes normalization as well as zero-EVSI boundaries.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -262,6 +262,8 @@
 spans the margin. Cost an admissible information step on its proved diagnostic support. On the B3 §3.5
 1,000-st fixture, the offer change is worth +$200 or −$1,200. Symmetric 95% diagnostic accuracy at equal
 priors gives $65 pre-cost EVSI, or +$15 net of $50 and −$85 net of $150 at zero lag. Accuracy ≤85.7%
-at the equal prior gives $0 (ADJ-X3-2, `b3_gym_checks.py:49–56`).
+at the equal prior gives $0 (ADJ-X3-2, `b3_gym_checks.py:49–56`). Pair this in GATE-GYM-06 with §27.4's
+asymmetric-prior exact-Bayes control (+$12M/−$8M, prior 0.30, accuracy 0.80, `P(+)=0.38`, conditional value
+$1.76M/0.38 ≈ $4.63M, gross EVSI $1.76M) so omitting the `P(+)` denominator fails deterministically (ADJ-X7-5).
 
 ### 32.6 Invariants and guards
```

---

## Rulings challenged

None. `ADJ-R1-1`, `ADJ-R1-2`, and `ADJ-R1-3` (`ADJ_lead_X1-X8.md` §12) and all prior rulings cited in `P5.md` (`ADJ-X1-3`, `ADJ-X2-1..7`, `ADJ-X3-1..7`, `ADJ-X7-2`, `ADJ-X7-5`, `ADJ-X8-1..5`, `ADJ-P-1..12`) were checked and upheld.

---

## Checked and fine

- **Round 1 integration (`R1_cod_1_on_P5.md` / `I1_cod_4_P5.md`):** Confirmed all nine Round-1 changes are cleanly reflected in `P5.md` (trusted data-only interpreter and M0/M1 sealer dependency direction in `§32.3`; `TripTrace` offered-load cohort and `BL-A6`/`BL-A4` vs `BL-A2` contrasts in `§32.5`/`§32.9`; `ConfirmationAdmission` atomic spend/panel commit and `FQUARRY-REF-606/607` in `§32.4`/`§32.7`/`§32.9`; route-bound exploit applicability in `§32.9`; `EffectTransitionKey` and the `60`-st two-ticket + revision fixture `80/40/40 → 40/0/40 → 45/5/40` in `§33.4`/`§33.5`/`§33.9`; §11 `ForecastRegistration`/`ResolutionReceipt` and `fquarry forecast lanes` / `audit` remedies; pure-Rust accounting fold `NotBookedInFA` inside the gym with sampled pinned-FA parity in `§32.5`/`§33.5`; generated `FMT-ENV-1` examples and `robot-docs verb <command-path>...` in `§34.4`/`§34.7`).
- **Arithmetic recomputed with `python3 -I` and verified exact:** ATRI 2-min/25-st sensitivities (`$0.0667 / $0.0954 / $0.1600/st` at `$50 / $71.57 / $120`); two-load waiting (`FIFO = 45` vs `ready-first = 20` min); two-pair omission mean (`(1 − 100)/2 = −$49.50`); high-grade mark tie (`12 + 4×0.75 = 9 + 8×0.75 = 15`); B3 EVSI (`$65` gross, `+$15`/`−$85` net, `6/7 = 85.71%` break-even); zero-escape 95% bounds (`13.9108%` at 20, `4.9508%` at 59, `0.299125%` at 1,000); request-indexed single-contrast power at 200 blocks, `δ = .20` (`i = 1 → .8074`, `i = 10 → .3125`, `n_req = 433`); dispatch pilot effective loads (`238` two-sided / `197` one-sided, `deff = 13.45 / 50.80` → `12.80 / 48.36` days); DOT `R6` cluster counts (`25/mo → 11.36/mo, 204.5 @18mo, 272.7 @24mo`; `50/mo → 260.9 / 347.8`; `47/mo → 341.8`); Fisher-$z$ `N = 12` (`r_min = .4992`, power `.8307` at `ρ = .70`); manual review burst (`200` loads/day, `504` rev-min, `168` reviews, `2.52` min/rev, `3 + 1.75i ≤ 5` for `i ∈ {0, 1}`); two-desk factorial (`100 + 60 − 30 = 130`); `5! = 120` schedules (`90` single-commit, `30` zero-commit); `FQUARRY-REF-269` verb (`fquarry policy rider-status --show-open OPEN-LIC-1`) matches `P6B.md` §38.6 verbatim; `P5.md` currently has zero >118-column prose lines.
