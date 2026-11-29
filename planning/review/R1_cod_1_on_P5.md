# R1 review of P5 — cod_1

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R1-cod_1-01 | P5:§32.3–§32.9 | seam | structural | Specify the trusted interpreter boundary and stage custody proof on the actual M0 and M1 topologies. |
| R1-cod_1-02 | P5:§32.4–§32.9 | correctness | major | Freeze the physical dispatch endpoint and service hurdle before using the cash sensitivity or claiming discrimination. |
| R1-cod_1-03 | P5:§32.3–§32.9 | implementability | structural | Make confirmation admission, spend, sample assignment and release one recoverable protocol. |
| R1-cod_1-04 | P5:§32.9 | seam | major | Bind exploit denominators to reachable routes and put M1 confirmation gates on the implementation path. |
| R1-cod_1-05 | P5:§33.4–§33.9 | correctness | structural | Give reservation, partial custody, correction and settlement distinct transition identities under one effect. |
| R1-cod_1-06 | P5:§33.4–§33.9 | seam | structural | Put the core authority reducer and its acceptance gates on the signed M1 dispatch path. |
| R1-cod_1-07 | P5:§34.4–§34.8 | seam | major | Generate the envelope example and recovery argv from the canonical wire and verb contracts. |
| R1-cod_1-08 | P5:§32.4–§32.10, §33.7 | seam | minor | Reuse §11's forecast records and align the refusal remedies. |
| R1-cod_1-09 | P5:§32.5, §33.5 | seam | major | Score sealed accounting with the deterministic fold and keep FA on the oracle and book paths. |

## Changes

### R1-cod_1-01 — Close the policy-execution boundary inside the seal

A separate UID protects files from the CLI user. §32.3 still leaves the interpreter chosen by the artifact and the executor's privileges unspecified. A worker inheriting the sealer's filesystem, file descriptors or diagnostics can disclose truth even if the CLI's direct read is denied. Define the first supported policy artifact as data for a digest-pinned, trusted interpreter with a closed observation/action interface. This qualifies the first benchmark without loading native policies or invoking an external model during confirmation. Discovery can still use live agents subject to the applicable licence gate.

Spine §S9, P6A §36.4 and WP-05/WP-11 (BD-012/BD-023) permit the M0 sealer and fixture, while WP-16/WP-17 (BD-036/BD-041) first admit the actual M1 domain path. A fixture receipt cannot certify a later interpreter or process graph. The proposed dependency direction preserves the seven M0 and twelve M1 main packages and keeps one event kernel. ADJ-P-1, ADJ-X2-1, ADJ-X3-7 and ADJ-P-9 stand.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -81,9 +81,19 @@
 **ADR-SEAL-01 — Give truth custody to a distinct operator.** A dedicated `fquarry-sealer` OS user owns
 worlds, truth, scorer secrets and private traces. Linux CI uses a separate uid, no shared group and a
 0700 sealed directory. macOS uses a `launchd` daemon under its own user. Authenticated bounded local IPC
-admits frozen artifacts and requests. The executor receives bounded observations and explicit memory,
-solver and operation budgets. An independent authorized auditor can replay within sealed custody
-(IW-01, IW-30, ADJ-P-1, ADJ-X3-7).
+admits frozen artifacts and requests. Admission selects an approved interpreter digest. At M1 its
+policy program is data for a trusted bounded interpreter. The only inputs are the versioned observation,
+policy state, keyed policy randomness and registered solver calls over visible inputs. The only outputs
+are typed actions and next policy state. Meter instruction, memory and solver use deterministically.
+The program has no host imports, filesystem, inherited handles, network or wall-clock access.
+Native policy binaries and live model calls are outside the initial confirmation surface. GATE-LIC-01
+on the actual workflow governs model-authored artifacts too. An independent authorized auditor can
+replay within sealed custody (IW-01, IW-30, ADJ-P-1, ADJ-X3-7).
+
+At M0 the sealer runs a bounded synthetic custody fixture without a dependency on the M1 gym package
+(WP-05, WP-11). At M1 the sealer and discovery driver consume the same gym kernel and interpreter.
+The gym has no dependency on the sealer executable or custody implementation. The sealer alone
+constructs confirmation worlds and supplies the registered projection (WP-16, WP-17).
 
 For the public release lane use §11's ADR-FCST-01 and ADR-FCST-02. Bind the resolver, first-vintage identity,
 expected roster, deadline and first disclosure. Registration is a scoped Reality ledger append
@@ -312,8 +322,11 @@
 | GATE-FCST-03 | No milestone by ruling (ADJ-P-6): RL-AGG-04, audited roster and registered test at information target. | Pending or KILL-FCST-1 |
 | GATE-FCST-04 | M3 exploratory matched public forecast tasks, 12 independent policies. | KILL-VALIDITY-1 |
 
-**Seal.** Test actual process identities, file and IPC reach, inherited handles, diagnostics, logs and
-export boundaries. On 20 observationally equivalent pairs per declared channel require zero unauthorized
+**Seal.** Qualify the M0 fixture and rerun on the M1 production policy path under both named OS setups.
+The M0 fixture certifies its own topology. Exercise an admitted policy with an expected action/receipt
+and reject artifacts requesting host imports or unregistered interpreter or schema digests before execution.
+Check actual process identities, file and IPC reach, inherited handles, diagnostics, logs and the release
+projection. On 20 observationally equivalent pairs per declared channel require zero unauthorized
 divergence plus detection of a deliberate synthetic disclosure. Require authoritative replay and terminal
 coverage against a roster and head external to the scorer (§33). Each count here describes fixture
 coverage. Exercise timeout/reap and an exact retry after lost acknowledgement with one durable effect
```

### R1-cod_1-02 — Define dispatch scoring on an offered cohort and test each first season

P5 names minutes per offered load, then specifies a dollar-denominated sizing example. It leaves ready-but-unserved loads and required off-site stages without a primary-endpoint rule. A policy could cancel slower loads and reduce recorded minutes while preserving an aggregate service rate that conceals which commitments it dropped. §20.4 already provides the `TripTrace` stages and §20.8 sets a separate candidate 10-minute/OTIF gate. Reuse those records, freeze the treatment of unresolved loads, and require the service hurdle independently of the time result. Keep observed truck minutes and payer-specific cash visible alongside the prespecified incomplete-load treatment.

ADJ-X3-6 makes physical endpoints primary. X3 §2.5 supplies a 2-minute effect and 10-minute paired SD with the same .20 standardized gap as the secondary cash example. I recomputed 238 two-sided and 197 one-sided effective loads at request one. A study analyzed in paired day blocks also needs a block-level variance. To give BD-037 an executable contrast, B3 §6.9 names BL-A6 versus BL-A2 for Dispatch and BL-A4 versus BL-A2 for Campaign. At 200 independent blocks and .20 standardized gap, one-sided power is .8074 for request one and .3125 for request ten. The latter needs 433 blocks for 80% under the same approximation, so its refusal belongs to admission.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -225,10 +225,16 @@
 
 **DESIGN (settlement).** Check hard requirements, then score
 `Σ D(t)·external_net_cash(t) + D(T)·net_mark(T) − net_mark(0)` in opening-date USD, `D(0)=1`.
-Fix eligible load or dry-st denominators at registration. Stable IDs carry booking, required staging,
-load-out and completion, with explicit denied, unfilled, outsourced and late states. Keep physical
-minutes/load, offered load served and captured cash visible. Preserve FOB/freight/delivered, title cutoff
-and elimination bases across arms.
+Fix eligible load or dry-st denominators at registration. Join each offered load to §20.4's TripTrace
+and commit its common eligibility time, service deadline and follow-up cutoff before policy action.
+For Dispatch, preregister the physical minutes endpoint and offered load served as a service hurdle.
+Measure committed truck engagement from required staging through the registered end stage, across sites
+and carriers. Score all offered IDs using the registered cutoff treatment for unserved or incomplete
+loads. For example, impute the predeclared maximum elapsed-minute charge for an unserved load and
+report that charge separately from observed truck minutes. Preserve denied, unfilled, outsourced, late
+and incomplete dispositions and follow-up through the same cutoff. Register service margins and
+mandatory commitments by relevant roster stratum. Require both service and minutes bounds for promotion.
+Keep FOB/freight/delivered, title cutoff, payer and elimination bases across arms.
 
 Value usable stock with shared eligible offtake and handling/plant/yard capacity. Charge costs to sell,
 freight and disposal, including negative value for stranded fines. Reserves follow accessible qualified
@@ -304,7 +310,7 @@
 |---|---|---|
 | GATE-SEAL-01 | M0+, replay and denied-read proof per OS, zero unauthorized disclosures. | KILL-GYM-SEAL |
 | GATE-GYM-01 | M1, all six §32.1 trace links, normal-command `Cx` witness and source-derived KA (§40). | Discovery |
-| GATE-GYM-02 | M1, strong baseline vs BL-A2, ≤200 blocks at ≥80% power for actual index. | KILL-WEDGE-DISC |
+| GATE-GYM-02 | M1, blinded BL-A6/Dispatch and BL-A4/Campaign vs BL-A2, separately qualified. | KILL-WEDGE-DISC |
 | GATE-GYM-03 | M0 0/20, M1+ 0/59 per case, positive controls pass and zero foil promotions. | Block claim |
 | GATE-GYM-04 | M1+, all bounds and hard gates within joint power and CPU/arm caps. | Ineligible/inconclusive |
 | GATE-GYM-05 | M1, both detector arms, null controls and reserved lifetime rerun spend. | KILL-CAL-1 |
@@ -369,12 +375,22 @@
 `Φ(√200·.20−z_(1−α_i))` gives .807 at request 1 and .31 at request 10 for a single contrast
 (ADJ-X3-1, ADJ-X2-6, X3 [A2]).
 
-**Dispatch pilot.** Register day or longer assignment blocks with carryover. At 250 loads per shipping day,
-illustrative effects $0.16/st and paired SD $0.80/st, the request-1 two-sided design at α=.025 needs
+**Baseline discrimination.** For each admitted GATE-GYM-02 season, freeze the endpoint, margin,
+information set, expected direction and adverse control. Require a valid blinded contrast and correct
+responses on both controls with ≤200 independent blocks and ≥80% planned power at the assigned index.
+An underpowered design is ineligible. Test withheld and late loads and relocated staging with unchanged
+offered IDs. Apply §20.8's service and tail tests alongside the separate 10-minute candidate design.
+
+**Dispatch pilot.** Register day or longer assignment blocks with carryover. Size primary minutes and
+service on their own observed covariance and required margins. At 250 offered loads per shipping day,
+a 2-minute effect and paired SD of 10 minutes give illustrative δ=.20 (X3 §2.5). The secondary cash
+illustration has the same δ at $0.16/st and paired SD $0.80/st. For either load-level illustration, the
+request-1 two-sided design at α=.025 needs
 `ceil(((z_(1−.025/2)+z_.80)/.20)^2)=238` effective loads. At ICC .05/.20 the design effects are
 `1+249ρ=13.45/50.8`. The day counts `238×{13.45,50.8}/250` are 12.80/48.36 (13/49 full days).
 One-sided sizing yields 197 effective loads. These are synthetic assumptions with equal independent days.
-Register the actual tail, cash basis and dependence (ADJ-P-7, `b3_gym_checks.py:59–68`).
+Register the actual tail, payer basis and dependence at the analysis unit (ADJ-P-7,
+`b3_gym_checks.py:59–68`). A passing cash sensitivity establishes no power for the service hurdle.
 
 ### 32.10 Prospective monitor roster and promotion limits
 
```

### R1-cod_1-03 — Commit the request, spend and sealed sample assignment together

§32.9 lets equivalent revisions and cancellations share spend, but never specifies what a revision may change or how a lost submission binds to its sample. A retry that selects a new pack after feedback is a second look. Two independent null trials at the request-one threshold produce a .049375 false-promotion probability for that slot alone, versus the allotted .025. Spending also cannot repair a test invalidated by adaptive panel reuse or favorable replacements. §11.4 already requires validity conditional on selection history and §13 owns recoverable root-last commits. Apply both to the sealer at WP-16 before a policy sees held output. Candidate faults remain visible on the original panel. The frozen replacement rule handles symmetric study faults.

In §12.5 and the generated retry registry, use the owning scoped status verb for unknown confirmation admission, alongside the existing same-occurrence action status for a Sim business effect. This keeps exit 9 tied to an uncertain durable commit and gives the agent a remedy even when acceptance was never acknowledged.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -139,8 +139,16 @@
     sampling: SamplePlanRef,
     budget: ArmAndCpuBudget,
 }
+struct ConfirmationAdmission {
+    request: ConfirmationRequestId,
+    canonical_request: Digest,
+    spend: AlphaSpendRef,
+    assigned_panel: Digest,
+    release: ReleaseScheduleRef,
+}
 struct Receipt {
     request: ConfirmationRequestId,
+    admission: ConfirmationAdmissionRef,
     spend: AlphaSpendRef,
     terminal: Disposition,
     denominators: PairAndEndCounts,
@@ -279,8 +287,8 @@
 | `fquarry gym discover --task <id> --fixture <id>` | Sim, typed reset, step, batch and belief fork. |
 | `fquarry gym policy check --artifact <ref> --task <id>` | Sim, visible schema and limit diagnostics. |
 | `fquarry gym confirm plan --task <id>` | Sim, public study design and admission criteria. |
-| `fquarry gym confirm submit --request <ref>` | Sim, accepted ID/index and disclosure contract. |
-| `fquarry gym confirm status --request <id>` | Sim, scoped readiness and lifecycle. |
+| `fquarry gym confirm submit --request <ref>` | Sim, caller-stable request ID, accepted index and release rule. |
+| `fquarry gym confirm status --request <id>` | Sim, same-request recovery and release-safe disposition. |
 | `fquarry gym confirm receipt --request <id>` | Sim/Replay, released counts and commitments. |
 | `fquarry gym verify --receipt <ref>` | Read-only scoped receipt verification. |
 | `fquarry gym decision inspect --card <ref>` | All permitted views, flip margins and next evidence. |
@@ -357,9 +365,23 @@
 `a` with `P(Bin(2000,.05)≤a)≤α_j`. The first attempt allows 80 alarms at α=.025. An independent rerun
 retains the consumed spend (B5 §6.6, ADJ-X2-6, IW-13).
 
+**Confirmation admission.** The sealer maps claim and selection scope to a registered family across
+aliases, users and task variants that can support the same claim. Serialize allocation in the §13 journal.
+Recheck power at the assigned index. Atomically commit the canonical request digest, spend, private panel
+assignment or derivation commitment, and release schedule before the first held run. Bind baseline,
+candidate, estimands, required contrast and fault rules to that record. Same ID and digest replays the
+admission or receipt. Changed bytes under that ID conflict. A lost acknowledgement directs to scoped
+status on the caller-known request ID. A process restart resumes the assigned panel at the same index.
+Cancelling an admitted request keeps its spend. A changed policy, analysis or sample is a fresh request
+under the same family budget. Before release, status and diagnostics reveal only information permitted
+by the precommitted schedule and projection. Preserve a terminal disposition for every consumed entry.
+
 **Confirmation power.** Spend `α_i=.05/[i(i+1)]` before exposure. Through request `m` this sums to
-`.05(1−1/(m+1))`. Equivalent revisions, cancellations and aliases share the spend. Same-request replay
-spends nothing new. Claims selecting among tasks allocate spend within the family. The one-sided IUT
+`.05(1−1/(m+1))`. A fresh look uses a panel and test valid conditional on prior releases (§11.4).
+Claims selecting among tasks allocate spend within the family. Exercise concurrent intake, crashes on
+both sides of durable admission, lost acknowledgement, cancellation and alias reuse. Assert one spend
+and one panel per exact request across retries. Test a changed request consumes the next eligible index
+with fresh held evidence. The one-sided IUT
 requires each lower bound above zero (or the claimed minimum) for superiority to strong comparators in
 control, and above the negative NI margin vs BL-A2 in each required stress. With `k` mandatory contrasts,
 the union-bound planning approximation is `ceil(((z_(1−α_i)+z_(1−.20/k))/δ_c)^2)` pairs for each
```

### R1-cod_1-04 — Make the exploit gate count trials on the route it qualifies

ADJ-X3-4 gives M0 a 0/20 regression and requires 0/59 for M1+ confirmation. P5's per-case wording reads as 20 trials for each of all 20 threats at M0. WP-11 instead says 0/20 in the verifier harness, BD-023 names the first 20 exploits, and BD-038 says both “to 59 cases” and “0/59 per case.” A rejection for a disabled class is a worthwhile control, but it supplies no opportunities for an escape through a future enabled class.

For 59 independent trials of one applicable exploit, 0 escapes gives a one-sided 95% upper bound of .0495076 under the registered fixture distribution. At a true .05 escape probability, the chance of a clean panel is .0484945. In §46 add GATE-GYM-03 (M1 route) and GATE-GYM-04 (scored claim) to WP-16. In §47 clarify BD-023/BD-038 and require the GATE-GYM-04 evidence before BD-044 credits a scored claim. Preserve §45's distinction between one signed trace and a powered claim.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -305,7 +305,7 @@
 | GATE-SEAL-01 | M0+, replay and denied-read proof per OS, zero unauthorized disclosures. | KILL-GYM-SEAL |
 | GATE-GYM-01 | M1, all six §32.1 trace links, normal-command `Cx` witness and source-derived KA (§40). | Discovery |
 | GATE-GYM-02 | M1, strong baseline vs BL-A2, ≤200 blocks at ≥80% power for actual index. | KILL-WEDGE-DISC |
-| GATE-GYM-03 | M0 0/20, M1+ 0/59 per case, positive controls pass and zero foil promotions. | Block claim |
+| GATE-GYM-03 | M0 0/20 regressions. M1+ 0/59 trials per applicable exploit on the release route. | Block claim |
 | GATE-GYM-04 | M1+, all bounds and hard gates within joint power and CPU/arm caps. | Ineligible/inconclusive |
 | GATE-GYM-05 | M1, both detector arms, null controls and reserved lifetime rerun spend. | KILL-CAL-1 |
 | GATE-GYM-06 | M1, 10 cards, ≥3 ambiguous resolved with priced evidence, zero omitted witnesses. | Baseline |
@@ -319,11 +319,17 @@
 coverage. Exercise timeout/reap and an exact retry after lost acknowledgement with one durable effect
 for the M1 `Cx` seam (ADJ-X1-3, ADJ-X2-1).
 
-**Exploit denominators.** Each case needs a reachable action, adverse witness and matched good action
-that earns credit. Disabled classes show typed rejection through their actual entry point. For zero
-escapes in independent representative draws, the one-sided 95% per-case upper bound is
-`1−.05^(1/n)`: 13.91% at 20 and 4.95% at 59 trials. Publish denominators and applicability. Five foils
-cover renamed persistence, random feasible, short-run KPI, liquidator and service-shedding policies
+**Exploit denominators.** Freeze a route/build × exploit applicability manifest before trials. At M0,
+run the 20 registered regression probes with a reachable good control for each exercised substrate
+path. Assert a typed rejection through the actual boundary for a disabled class. Those rejections
+qualify disabled-path behavior only. At M1+ run 59 fresh representative trials for each applicable
+exploit on the enabled confirmation path. Pair its adverse witness with a known-good action that
+earns the expected credit. A missing route, witness or failed positive leaves the affected claim
+unqualified. A newly enabled route requires fresh applicable evidence. Publish counts by case and
+route, including disabled-path controls and every escape. For zero escapes in independent draws,
+the one-sided 95% per-case upper bound is `1−.05^(1/n)`: 13.91% at 20 and 4.95% at 59 trials.
+Regression coverage alone supplies no such probability statement. Require zero promotions across
+five foils: renamed persistence, random feasible, short-run KPI, liquidator and service-shedding
 (`b3_gym_checks.py:88–89`, ADJ-X3-4, P03-C12).
 
 | ID | Adverse witness and expected response (DESIGN, R1 §3.8) |
```

### R1-cod_1-05 — Key each lawful lifecycle transition under the same business effect

§33.5 uses a shipment leg as an effect key, declares domain-key uniqueness and says any fresh occurrence for an already committed effect resolves to the original result. A reservation, two scale tickets completing it, a corrected ticket and settlement can all share that business identity. Checking uniqueness on the root alone rejects legitimate successors or forces adapters to mint a fresh root per effect. That conflicts with §13's authorized phase and §17's shared reservation/custody key. §20.4 already carries the `ReleaseId`, ticket revision and reservation, and §25 starts from the resulting custody event. ADJ-X8-1 requires one business consumption across these phases.

Keep the business key for accounting and cap exposure. In the same fenced commit, enforce uniqueness on domain-owned phase coordinates and compare a canonical transition fingerprint. Fresh occurrences for an equivalent transition can requery authorized status. Different semantics at the same coordinate conflict. Use the 60-dry-st example to prove progress through legitimate stages and to catch double debit or duplicated corrections.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -586,6 +586,7 @@
     path: MandatePathRef,
     class: ActionClassId,
     effect: Option<DomainEffectKey>,
+    transition_key: Option<EffectTransitionKey>,
     intent: Digest,
     basis: BasisRef,
     disposition: Disposition,
@@ -633,9 +634,14 @@
 
 ### 33.5 Shared-state admission, evidence and assurance
 
-**DESIGN (shared-state reducer).** Derive an effect key such as firm release × shipment leg, and derive
-economic-family cap identities from the originating commitment. A split act against the same exposure
-shares that cap. Scope resource keys to world, company, site/asset, basis and interval, with
+**DESIGN (shared-state reducer).** Derive one `DomainEffectKey` for the business consumption, such as
+firm release × shipment leg. Derive economic-family caps from the originating commitment.
+A split act against the same exposure shares that cap. Derive `EffectTransitionKey` from the domain
+effect, phase and authoritative event identity. Use the lease ID for reservation, ticket event and
+revision for custody, and settlement event for settlement. A correction binds its predecessor and
+authorized revision. Derive these keys from domain references. Fingerprint the normalized phase,
+payload, units and predecessor separately from the occurrence and transport encoding.
+Scope resource keys to world, company, site/asset, basis and interval, with
 product/use, permit and customer predicates projecting against the same underlying physical balance.
 Use checked quantities for qualified dry st, slot-minutes, disturbed acres, headroom m³ and USD.
 Evaluate daily, shift and lease limits at their own effective times.
@@ -646,9 +652,10 @@
    keys, then examine admitted mandates, cap families, holds and scoped read versions.
 3. Serve established firm priorities first. Apply the registered feasible allocator with stable tie
    order to remaining requests, compare to disjoint and parent baselines, include refused/late cases.
-4. In one writer or fenced transaction commit resource and ancestor deltas, domain effect uniqueness,
-   nonce and disposition with the receipt. A genuinely stale external read set requires refresh.
-   A peer debit in the same admitted batch is part of joint feasibility.
+4. In one writer or fenced transaction commit resource and ancestor deltas, the transition, its
+   canonical fingerprint, receipt, nonce and outbox entry. Validate the predecessor and residual at
+   that head. A genuinely stale external read set requires refresh. A peer debit in the admitted batch
+   is part of joint feasibility.
 5. Record downstream modeled consequences in a transactional outbox with an idempotent reducer. Keep
    obligation accrual, evidence-based fulfilment and settlement separate. Stage any authorized simulated
    finance intent atomically, then use the FA bridge's own slot semantics (§§25, 39, ADJ-P-5).
@@ -666,9 +673,12 @@
 2 m³ can leave 60 rather than 80 st of a 100-st opening stock if the same ticket is accepted twice
 under fresh occurrence IDs. Observed remaining inventory and receipts distinguish the cases
 (`x8_b7_counterexamples.py`, effect-identity fixture, ADJ-X8-1). **DESIGN.** Send exact retry against the
-original occurrence and check current receipt access. Changed bytes conflict. Fresh occurrence with an
-already committed effect resolves against that key. A lost acknowledgement yields status lookup by the
-same occurrence. Durable absence, when proved, can allow a fresh preparation on a current cut. Unknown
+original occurrence and check current receipt access. Changed bytes conflict. For a fresh occurrence,
+an identical authorized transition returns the existing disposition under current receipt access.
+Different canonical effect bytes at the same transition key conflict with FQUARRY-REF-306. A new phase
+or partial needs a valid predecessor and passes the ordinary admission checks. A lost acknowledgement
+yields status lookup by the same occurrence.
+Durable absence, when proved, can allow a fresh preparation on a current cut. Unknown
 stays unknown. Cross-cell work uses proved disjoint allocations or an explicit acknowledged transfer.
 An independent recovery witness is a prerequisite for atomic cross-cell commitments.
 
@@ -791,8 +801,14 @@
 The synthetic antecedent produced 90 exactly-one and 30 zero-commit outcomes and matched 8/8 base
 controls (`b7_agency_refuters.py`, output D). Add fixture-specific expectations for joint-fit,
 joint-overflow, alias, cap split, correction, partial, cancellation, contract hold, signing and ancestor
-revocation. Cover crash before durability, lost reply after durability and exact requery. Mutate a
-predicate and verify detection. With independent representative draws, 0/1,000 yields a one-sided
+revocation. Cover crash before durability, lost reply after durability and exact requery. Reserve 60 of 100 dry st,
+then ship 20 and 40 under two ticket events. Following the first shipment require 80 in physical stock,
+40 reserved and 40 free. After the second require 40 physical, zero reserved and 40 free. Replaying
+either ticket or settling changes no stock. Correct the second ticket from 40 to 35 with a linked
+revision and an unchanged firm promise. Require 45 physical, five reserved and 40 free until lawful
+discharge. Assert equivalent alias recovery, changed bytes conflict, and one linked correction across
+crash and replay. Mutate a predicate and verify detection.
+With independent representative draws, 0/1,000 yields a one-sided
 95% upper failure bound `1−.05^(1/1000)=0.299125%`. Schedules alone give regression coverage.
 Generate child grants against frozen parent ceilings including revoked ancestor and wildcard denial
 (IW-11). Capture a denial alongside a legitimate scoped positive.
```

### R1-cod_1-06 — Schedule authority qualification before the first signed reservation

§32.1 and ADJ-X2-1 require a feasible reservation on the M1 trace. §33.5 says each Sim release uses a fenced joint reducer. §46 WP-15 covers routing and dispatch, WP-16 covers the gym and WP-17 integrates them without an explicit owner or gate dependency for that reducer. WP-22 arrives at M2. At M0, WP-09 claims independently witnessed forecasting via GATE-FCST-01 without naming the GATE-AUTH-04 coverage and trust tests. These packages can go green without a normal actor reaching the §33 contract.

Use WP-02/WP-03/WP-09 for types and the M0 witness tests, WP-15/BD-035 for the coupled reducer and its scoped acceptance tests, and WP-17/BD-041 for the positive business path and negative same-cut conflict. Add those gate records as M0/M1 prerequisites on these scopes in §45. In §46–§47 tie WP-16/WP-17 and BD-036/BD-041 to BD-035's admitted route. This preserves the M2 authz split, M2 field milestone and crate cap.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -535,7 +535,12 @@
 
 **DESIGN.** `fquarry-core::contract` and `authz` own the authority types, with `fquarry-authz` unlock at M2.
 `fquarry-ledger` owns canonical receipts, roots and effect identity persistence. `fquarry-runtime` owns the
-fenced execution boundary. `fquarryd` is an optional Sim front end using that same admission path.
+fenced execution boundary. M0 WP-02/WP-03 define authority and witness types and exercise scoped
+synthetic transitions. WP-09 closes the M0 forecast witness via GATE-AUTH-04 and GATE-FCST-01.
+M1 WP-15 (BD-035) owns the dispatch admission path. Core validates the grant, market derives coupled
+resource deltas, ledger fences the publication, and runtime supervises the normal command. GATE-AUTH-01
+and GATE-AUTH-02 qualify this path before the first signed WP-17 trace. M2 WP-22 splits the module and
+adds the admitted field and MCP projections. `fquarryd` can use this same path after route qualification.
 `fquarry-field` unlocks at M2 (§24). Persist `Charter`, `Mandate`, `PlanOfRecord` (§27),
 `ActionIntent`, `PreparedEffect`, `DecisionReceipt`, `ObligationCase` and `WitnessCheckpoint`.
 An `EffectDelta` is adapter-owned and precise enough to replay. `Receipt` in §32 is the evaluation object.
@@ -819,7 +824,9 @@
 hidden rows. Compare status, count, labels and exposure, with separately budgeted timing checks.
 Stress duplicates, stale/missing sequence, corrections and mismatched units before any real tenant grant.
 Require effective runtime identity and network/process separation and downstream recipient review.
-The company gate exercises CEO, region, plant, sales, dispatch, controller and compliance.
+At M1 run BD-041 on the admitted WP-15 build. Preserve the signed replay of a successful release and a
+same-cut conflict in a required lot or slot. Verify the losing desk's disposition and unchanged balance.
+The M4 company gate exercises CEO, region, plant, sales, dispatch, controller and compliance.
 Missing signatory defers reserved activity. Verify coherent authority and independent external cash
 reconciliation including a duplicate balanced posting negative (§25, ADJ-X8-5).
 
```

### R1-cod_1-07 — Generate the displayed wire example and the exact recovery commands

§34 presents a JSON object as an FMT-ENV-1 projection, but it omits `schema`, `as_of`, `build` and required refusal members from §12.4. Copying it into robot-docs would teach the agent to expect an object the strict decoder rejects. §34 also advertises `robot-docs verb <noun> <verb>`, while its own registry contains one-component commands and three-component confirmation commands. P2 §12.6 says `robot-docs verb NAME` without specifying how a command path is addressed. Registry parity needs a golden fixture through the actual CLI, decoder and receiving parser, with the same cut and access rules across projected transports. Keep the §12 false-only codec and exit semantics.

At integration, record the single command-path grammar in §12.6 and BD-024 and update remedy rows through generation. Keep the caller on the original ID for stale or uncertain outcomes until an authoritative result permits a fresh operation. For M2, GATE-SURF-01 must invoke the actual transport for parity, and an unavailable remedy must be absent from executable `next_actions` even if its text is shown as a future capability under §36.5.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -956,35 +956,12 @@
 errors. `--json` requests this explicitly. Human help preserves the decision outcome. Include schema
 and verb, typed status/exit, world, as-of basis and build, scoped mandate, data, claims and provenance,
 authenticated effect state when applicable, refusal, warnings, receipts and next actions. §12 owns the
-exact common layout. The following field projection shows stale-basis recovery by an authorized Sim
-desk. The stable occurrence stands until status resolves.
-
-```json
-{
-  "verb": "action simulate",
-  "status": "refused",
-  "exit": 6,
-  "world": {"kind": "sim", "run_id": "analog-example"},
-  "refusal": {
-    "code": "FQUARRY-REF-302",
-    "kind": "StaleBasis",
-    "retry": "status_first",
-    "docs": "robot-docs refusal FQUARRY-REF-302"
-  },
-  "next_actions": [
-    {"argv": ["fquarry", "action", "status", "--occurrence", "occ-example"],
-     "requires": "current_receipt_read_scope"}
-  ],
-  "flags": {
-    "execution_authorized": false,
-    "regulatory_compliance_claim": false,
-    "reserve_disclosure_claim": false,
-    "geotechnical_signoff": false,
-    "source_qualification_claim": false,
-    "competition_law_clearance_claim": false
-  }
-}
-```
+exact common layout. Generate the stale-basis example from the shipped CLI against the §12.6 fixture.
+Require a complete canonical envelope under the reference decoder. Its registered FQUARRY-REF-302
+projection carries exit 6 and offers scoped status recovery on the original occurrence:
+`fquarry action status --occurrence occ-example`. Generate an adjacent exit-9 example from the
+matching unknown-commit fixture. It directs to the exact status query for its owning route while
+preserving the original identity. Exercise both argv templates through the receiving parser.
 
 The sixth flag is provisional per ADJ-P-10 and §12. `NoClaimFlags` is a ZST without setter, and exchange
 decoders refuse true or ambiguous inputs (ADJ-X1-4). Attested authority remains in scoped receipts.
@@ -1029,7 +1006,7 @@
 | `fquarry next --json` | One scoped next action with reason or an explicit unavailable result. |
 | `fquarry capabilities --json` | Active world, role, ceilings, pending exposure, allowed verbs and caveats. |
 | `fquarry robot-docs tour` | World-aware start with the smallest feasible workflow. |
-| `fquarry robot-docs verb <noun> <verb>` | Flags, schema, effects, dry run, classes and fixes. |
+| `fquarry robot-docs verb <command-path>...` | Lookup by complete registered argv path. Flags, effects and fixes. |
 | `fquarry robot-docs refusal <id>` | Meaning, exact exit and authorized recovery. |
 | `fquarry robot-docs schemas` | Generated versioned schemas, exit table and examples. |
 | `fquarry doctor --json` | Pins, active closure, parity, source freshness, witness, custody and rider disposition. |
@@ -1062,7 +1039,11 @@
 
 Run §12's M0 conformance fixture on 9/9 exit classes, all five or six false-flag mutations, and 3/3
 malformed envelope cases. Require the same results on every admitted projection at its own milestone.
-Add scoped redaction, evidence, reply, and process-failure controls for each enabled route.
+At GATE-SURF-01, resolve and parse the full registered path for `capabilities`, `action simulate` and
+`gym confirm status` when enabled. Compare rendered fixture bytes to the canonical reply under the same
+role and cut. Invoke each displayed recovery through the receiving parser using the published argv,
+including status after ambiguous commit. Verify that a stale or deprivileged caller receives only
+permitted remedies. Add scoped redaction, evidence, reply, and process-failure controls for each route.
 
 Freeze M1 tasks in five groups of four: orientation/evidence, prepare/explain, refusal recovery,
 forecast/verification, and world/conflict. Grant fresh sessions shipped robot-docs and at most ten
```

### R1-cod_1-08 — Point the gym at §11's forecast records and refusal remedies

§32.4 describes persisted `ForecastRecord` and `ResolverReceipt`, but §11.4 names `ForecastRegistration` and `ResolutionReceipt` and owns their cut, producer and earliest-availability contract. Duplicating the types or their lifecycle would give WP-09 an independent path to an apparently valid prospective score. FQUARRY-REF-308 also offers `forecast due --lane` in P5 and `forecast lanes` in P2 §11.6. The exact remedy matters because the §34 parser and generator must produce one executable recovery template per context. Use §11's remedy for failed intake, keep FQUARRY-REF-222 for unverified evidence, and keep VA/PA/OK historical structural outcomes outside the prospective roster.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -92,8 +92,9 @@
 ### 32.4 Types and interfaces
 
 **DESIGN.** Persist schema-versioned `TaskSpec`, `PolicyArtifact`, `ConfirmationRequest`, `Receipt`,
-private `WorldSpec`, scoped `WorldCommitment`, `ForecastRecord` and `ResolverReceipt` through §13 journal
-and CAS. Use §27's single `DecisionCard` schema. Exchange binds purpose, length, source access, parent
+private `WorldSpec` and scoped `WorldCommitment` through §13 journal and CAS. The forecast lane refers to
+§11's `ForecastRegistration` and `ResolutionReceipt` in `fquarry-ledger::forecast_registry`.
+Use §27's single `DecisionCard` schema. Exchange binds purpose, length, source access, parent
 head, cutoff and producer. Selected persisted fields follow.
 
 ```rust
@@ -267,8 +268,9 @@
 | FQUARRY-REF-605 `SealWitnessUnavailable` | 8 | Seal or coverage failure. `fquarry gym verify --receipt <ref>`. |
 
 Shared FQUARRY-REF-269 (exit 7) directs to `fquarry policy rider-status --show-open OPEN-LIC-1`.
-FQUARRY-REF-308 (exit 8, §33) directs to `fquarry forecast due --lane <id>` for failed intake time proof.
-Use §11's FQUARRY-REF-222 (exit 8) for a failed coverage or resolution proof.
+FQUARRY-REF-308 (exit 8, §§11, 33) directs to `fquarry forecast lanes` for failed intake time proof.
+Use §11's FQUARRY-REF-222 (exit 8) and `fquarry forecast audit --lane <id> --show-vintages` for a failed
+coverage or resolution proof.
 `MarkIndeterminate` returns a scoped result with evidence and alternatives (exit 0 or 4, §12).
 
 ### 32.8 Verbs and what an agent sees
@@ -391,7 +393,9 @@
 | MSHA | New vintage mine/subunit employment hours, fixed first-file or completeness cut (E192/E716). |
 | Issuer quarterly | Shipments/ASP in issuer units, exact freight and organic/reported scope (E195/E1003–E1004). |
 | RL-AGG-04 | Contract installed bid price or awarded quantity at frozen DOT item/letting grain (E872–E873). |
-| VA/PA/OK | Independent historical structural checks after grain and vintage alignment (§29, E907/E912/E921). |
+
+VA/PA/OK provide independent historical structural checks at aligned grain and vintage (§29,
+E907/E912/E921). Their observations remain outside the prospective forecast denominator.
 
 **FACT (coverage at 2026-11-28 audit).** Q2 2026 USGS tables 2/4 have 43 stone and 42 sand/gravel numerical
 state rows (85/100 nominal, X3 item 5, E193/E739–E740). The annual USGS methodology imputes using MSHA
@@ -747,7 +751,7 @@
 | FQUARRY-REF-305 `ObligationEvidenceRequired` | 7 | `fquarry obligation explain --case <ref>` or a redacted brief. |
 | FQUARRY-REF-306 `OccurrenceConflict` | 6 | `fquarry action status --occurrence <id>`. |
 | FQUARRY-REF-307 `ScopeUnavailable` | 7 | `fquarry robot-docs tour` without disclosing inaccessible references. |
-| FQUARRY-REF-308 `ForecastUnwitnessedOrLate` | 8 | `fquarry forecast due --lane <id>` for the next cutoff. |
+| FQUARRY-REF-308 `ForecastUnwitnessedOrLate` | 8 | `fquarry forecast lanes` for eligible lanes and cutoffs. |
 | FQUARRY-REF-309 `SourceCutUnavailable` | 4 | `fquarry doctor --json` and permitted `claim explain`. |
 | FQUARRY-REF-310 `CommitStatusUnavailable` | 9 | `fquarry action status --occurrence <id>` on the same cell. |
 
```

### R1-cod_1-09 — Apply the pure accounting fold inside the sealed gym

§32.5 needs external cash and a terminal mark, while §33.5 sends any authorized simulated finance intent through the FA bridge after admission. That permits a literal implementation that invokes FA inside each scored world. ADJ-X7-2, §25.3 and §39.3 require the local deterministic fold over `EconomicEvent` inside the gym and the separate FA fixture or book path. ADJ's workload estimate of 557,056 calls at 118 ms per call is 65,733 CPU-s, about 18.3 CPU-hours. That changes the confirmation budget even before worker recovery and introduces unnecessary subprocess effects inside the scored kernel.

Keep the typed event and its transition receipt on the normal path. Tie any WP-16 cash or company promotion to the sampled WP-18/BD-042 parity result and retain the physical-first Dispatch trace when that finance gate is pending. No new package or alternative ledger is needed.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -225,6 +225,10 @@
 
 **DESIGN (settlement).** Check hard requirements, then score
 `Σ D(t)·external_net_cash(t) + D(T)·net_mark(T) − net_mark(0)` in opening-date USD, `D(0)=1`.
+Compute scored money using §25's deterministic pure-Rust fold over `EconomicEvent`, with
+`NotBookedInFA` provenance on every arm. Before promoting a cash result, require §39's sampled
+parity against FA on the pinned fixture path (WP-18, BD-042, ADJ-X7-2). A pending parity check
+leaves physical results and their independent service gates available within scope.
 Fix eligible load or dry-st denominators at registration. Stable IDs carry booking, required staging,
 load-out and completion, with explicit denied, unfilled, outsourced and late states. Keep physical
 minutes/load, offered load served and captured cash visible. Preserve FOB/freight/delivered, title cutoff
@@ -650,8 +654,10 @@
    nonce and disposition with the receipt. A genuinely stale external read set requires refresh.
    A peer debit in the same admitted batch is part of joint feasibility.
 5. Record downstream modeled consequences in a transactional outbox with an idempotent reducer. Keep
-   obligation accrual, evidence-based fulfilment and settlement separate. Stage any authorized simulated
-   finance intent atomically, then use the FA bridge's own slot semantics (§§25, 39, ADJ-P-5).
+   obligation accrual, evidence-based fulfilment and settlement separate. Emit the linked `EconomicEvent`
+   for the local Sim fold. Only the separately admitted FA fixture or book-of-record workflow creates
+   a `PostSlot` and sends a subprocess request. That path uses §39's immutable retry and receipt
+   semantics (§§25, 39, ADJ-P-5, ADJ-X7-2).
 
 **DESIGN (lifecycle).** `Prepared`, `Reserved`, `CommittedSim`, `Resolved`, `Refused`,
 `Expired`, `Cancelled`, `ReviewRequired` and status `Unknown` are distinct. Indicative quotes
```

## Checked and fine

The pinned mining source confirms the public seed accessor and scorecard field, and its authority contract confirms
the effect/site binding and in-memory nonce gap. E679's Verification Ledger row confirms the $71.57 ex-fuel basis.
Recomputed the synthetic FIFO/ready-first 45/20 truck-minutes, $65 EVSI, 2.52-minute review break-even, detector
allowances of 80 and 76, and the separate ROBOT/AGENT binomial sensitivities. The DOT planning example gives 339.69
effective outcomes at 46 items/month and 341.82 at 47 over 24 months at ICC .05. §11 and P5 preserve the
named-publication ceiling, and P5 retains four world boundaries and the independent replay and witness roles.
