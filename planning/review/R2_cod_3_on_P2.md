# R2 review of P2 — cod_3

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-cod_3-01 | P2:§8.4–§8.7 | correctness | major | Prove counted-population disjointness instead of treating geographic overlap as duplication. |
| R2-cod_3-02 | P2:§9.4, §12.4, §12.6 | seam | major | Carry exact integers through FMT-ENV-1 without binary64 coercion. |
| R2-cod_3-03 | P2:§10.4–§10.7 | correctness | structural | Scope physical, legal, eligibility and service certificates to the evaluated inputs. |
| R2-cod_3-04 | P2:§11.3–§11.5, §11.7 | correctness | major | Check the frozen scoring comparator and prevent available-case scores from widening claim scope. |
| R2-cod_3-05 | P2:§11.3–§11.4, §11.7, §13.1 | implementability | structural | Bind the independent intake witness to exact forecast inputs and qualify the original Day-1 tape. |
| R2-cod_3-06 | P2:§13.4, §13.7 | correctness | structural | Index shared exogenous innovations independently of the scheduler's policy-dependent event order. |

## Changes

### R2-cod_3-01 — Separate overlapping support from duplicate activity

§8.5 currently requires disjoint supports for every additive claim. §10.4's `SupportSpec` describes extent, role and time, so two independent tickets at the same gate and hour can look like an inadmissible overlap. Two different permit IDs can also report the same activity. C074–C075 and E907 give a conditional example where treating repeated activity as separate doubles both tons and hours while preserving the ratio.

Use §17's custody/ticket identity and revision lineage to prove disjoint counted observations. Keep the extent and time restrictions separately. This makes §8's addition rule compatible with §10's reconciled geographic allocations and §29's linked reporting frames. The synthetic fixture gives 50 st at the original cut and 48 st after one linked revision. Summing both revisions would give 73 st. Keep the existing M0 claim gate and use its fixture path.

````diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -47,8 +47,9 @@
 
 **DESIGN.** `ClaimRecord`, `MeasurandSpec`, `ReferenceClassRecord` and `AbsenceRecord` persist by digest.
 `MeasurandSpec` binds native source and method edition or observation operator, dimensions, required basis axes,
-admissible support, additivity, revision policy and any authorized conversion. Numeric, category and refusal
-representations have distinct constructors.
+admissible support, additivity, revision policy and any authorized conversion. For additive observations,
+keep the declared spatial/time support and a separately checkable counted population in the claim lineage.
+Numeric, category and refusal representations have distinct constructors.
 
 `fquarry-core::contract` also owns `Claim<T>`, the in-memory kernel projection of a checked `ClaimRecord`.
 Project against the requested cut and visibility. Supply `Some(T)` only if the record has a representation
@@ -130,9 +131,14 @@
   Attestation affects authority only. World identity is absorbing at the Reality release boundary (INV-P3).
 - **INV-CLAIM-2.** Every `DecisionClaim` has exactly one admissible UU term. An unresolved numeric flip may be
   represented as an indeterminate result with a typed separating observation.
-- **INV-CLAIM-3.** Transform, mapping, source-grain and cutoff guard **G-MEAS-1** checks family, observation
-  operator and edition. Additive claims require disjoint supports. Rates and ASP use paired sums. Joint quantiles
-  require a shared realization-space ID and draw index. Refusal propagates except through a registered fallback.
+- **INV-CLAIM-3.** Transform, mapping, source-grain and cutoff guard **G-MEAS-1** checks family, observation
+  operator and edition. An additive claim requires disjoint counted populations or an explicit reconciled
+  allocation under §10. The population may consist of custody events, lots or publisher reporting units on an
+  exact cut. Resolve aliases and superseded revisions before summing. Shared geometry or time does not imply
+  duplicate activity. Separate permit IDs do not prove different activity (C074–C075, E907). If population
+  overlap is unresolved, return bounds or a partial result at the justified support. Rates and ASP use paired
+  sums. Joint quantiles require a shared realization-space ID and draw index. Refusal propagates except through
+  a registered fallback.
 - **INV-CLAIM-4.** Guard **G-ABS-1** requires a verified scope, effort and validity window before A2 can update
   an inference. Publisher suppression, stale evidence and unobservability survive aggregation and rendering.
 
@@ -160,7 +166,9 @@
   Require 12/12 world × family and 10/10 eligible/ineligible absence outcomes with positive controls. Apply the
   claim audit to synthetic decision claims at M0 and to all decision claims on the signed M1 trace (WP-17 /
   BD-041, GATE-GYM-01). In each stage require a nonempty denominator, `single_valid_uu / all_decision_claims = 1`,
-  and zero unauthorized class upgrades. The two exit scopes follow §45.3 (ADJ-R1-2).
+  and zero unauthorized class upgrades. In the M0 claim fixture, sum two distinct 25-st tickets at the same gate
+  and hour to 50 st. At the later cut replace one ticket with its linked 23-st revision to obtain 48 st. An
+  unresolved alias pair leaves a partial result. The two exit scopes follow §45.3 (ADJ-R1-2).
 - **KILL-CLAIM-1.** One leaked value or unsupported upgrade disables the affected renderer. Serve state and
   visible provenance only through `claim show` and `claim explain` until positive and negative controls pass.
 - **OPEN-CLAIM-1.** Evidence lead with quality staff, M1. Register site/lot absence sensitivity and expiry plus
````

### R2-cod_3-02 — Specify exact values on the common JSON wire

§9.4 supplies checked 128-bit money and rational arithmetic. §§12.4 and 34.4 expose those values across CLI, MCP and an independent decoder. A JSON number may be exact in a Rust decoder while a binary64 client rounds it. In the boundary calculation, both integers `9007199254740992` and `9007199254740993` map to the same binary64 value. The assumption of exact downstream input fails even though the upstream amount or normalized ratio passed every arithmetic check. This also matters for exact ratios with large denominators and for the canonical KAT-04 chain across §25, §39 and BD-005.

Give exact components a canonical decimal string representation with checked ranges and preserve units and scale. Exercise the format on the existing BD-024 envelope path, then on each projection at its own §45.3 stage. The change needs no new crate and leaves the checked rounding and FA posting seam as ruled.

````diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -250,7 +250,8 @@
 card. The checked pair requires matching support, cut and counted flow, with as-weighed and reconciled
 oven-dry values and the actual moisture claim used (§17, ADJ-X5-3/7). An SSD conversion needs the registered
 method evidence for that state (ADJ-X5-6, ADJ-X7-9). Use checked reduced-ratio operations, canonical zero
-`0/1`, and refuse overflow or a zero denominator before money rounding (ADJ-X7-4).
+`0/1`, and refuse overflow or a zero denominator before money rounding (ADJ-X7-4). Project the exact integer
+components through the canonical §12 encodings.
 
 `TemporalStamp` is the persisted bitemporal interval for an observation or revision. `EvidenceCut` selects
 instant, availability, recorded head and source scope for a query or decision. `EvidenceCutId` binds those
@@ -691,9 +692,16 @@
 struct NextAction { argv: Vec<Arg>, requires: ScopeKind }
 ```
 
-The `as_of` DTO exposes the permitted cut reference, chronology and completeness. Render `why` from the scoped
-structured reason. Populate typed recovery arguments through the verb registry. For §38 data replies project
-`notice_digest` from the applicable notice bundle and preserve its corpus, confidentiality and coverage metadata.
+The `as_of` DTO exposes the permitted cut reference, chronology and completeness. Render `why` from the scoped
+structured reason. Populate typed recovery arguments through the verb registry. For §38 data replies project
+`notice_digest` from the applicable notice bundle and preserve its corpus, confidentiality and coverage metadata.
+
+In JSON, encode exact `i128` and `u128` components of money and quantities as base-10 strings. The grammar is
+ASCII `0` or a nonzero digit followed by digits, with an optional leading minus for nonzero signed values.
+Reject `+`, leading zeros, `-0`, fractions, exponents, numeric tokens and out-of-range strings in these fields.
+Decode to checked integers before applying the positive-denominator and reduced-ratio rules of §9.4. Keep unit
+and scale alongside amounts. This rule applies to exact components, including on MCP. The registered schemas
+continue to govern inexact observations and statistical results.
 
 Render the five required flags as constant `false`: `execution_authorized`, `regulatory_compliance_claim`,
 `reserve_disclosure_claim`, `geotechnical_signoff` and `source_qualification_claim`. Under ADJ-P-10 the
@@ -744,7 +752,10 @@
 - **M0 envelope fixture for GATE-SURF-02 (§34).** With nine exit classes (0 plus 2–9), verify 9/9 examples
   through CLI and reference wire decoding, including the paired stale/unknown distinction. Mutate each of
   the five required false flags to true, and the sixth where enabled. Require 5/5 or 6/6 rejections as
-  dictated by the schema. Also reject exit 1, duplicate flags and a status/exit mismatch (3/3).
+  dictated by the schema. Also reject exit 1, duplicate flags and a status/exit mismatch (3/3). Separately require
+  exact round trips for `2^53+1` as a minor-unit amount, `i128::MIN` as a signed amount and `1/u128::MAX` as a ratio.
+  Exercise malformed strings and numeric tokens under the same reference decoder. Repeat on admission of each
+  transport under §34.8.
 - **KILL-SURF-WIRE.** A mismatch or leakage disables the affected projection. Fall back to CLI with verified
   structured reads and scoped dispositions. Quarantine the implicated release artifacts before requalification.
 - **OPEN-SURF-1.** Surface owner and lead, M0. Ratify the provisional sixth field in the release schema.
````

### R2-cod_3-03 — Scope compiled route certificates to their operative inputs

Round 1 added CRS, datum and certificate states. The remaining seam is what a positive state proves. In §10.4 a `DirectedLane` only has endpoints, metrics and four states. `VerifiedTrue` carries a witness reference and validity interval, with no required predicate and input binding. The lane itself is too broad when §20 changes the loaded or empty vehicle configuration, §18 changes product/use eligibility or §22 changes the service window. §30.4 already resolves separate physical, access, source/use and service assessments and §30.3 requires a lot-use receipt for qualified flow.

An approved path for one loaded truck can still be a candidate for another. It lacks firm legal evidence until the second configuration is checked. The same is true for one plant's source/use listing and an unqualified lot or another use. Bind the applicable input revisions when issuing the certificate and verify them when consuming it. The proposed checks keep the ADJ-R1-1 rounding and exception rule and the existing M0–M1 capability treatment. They add a mismatched-scope control beyond Round 1's datum and expired-state tests.

````diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -386,11 +386,12 @@
     Expired { expired_at: ObservationTime, prior_witness: EvidenceRef },
     NotApplicable { rule: RuleRef },
 }
-struct DirectedLane {
-    from: GateOrNodeId, to: GateOrNodeId, metrics: LaneQuantityRefs,
-    physical: CertificateState, legal: CertificateState,
-    eligible: CertificateState, operable: CertificateState,
-}
+struct ScopedLaneCertificate { scope: LaneCertificateScopeRef, state: CertificateState }
+struct DirectedLane {
+    from: GateOrNodeId, to: GateOrNodeId, metrics: LaneQuantityRefs,
+    physical: ScopedLaneCertificate, legal: ScopedLaneCertificate,
+    eligible: ScopedLaneCertificate, operable: ScopedLaneCertificate,
+}
 ```
 
 Producer manifests declare dated extents, raw-source lineage, precision and uncertainty, acquisition vs validity,
@@ -397,7 +398,12 @@
 software/version, transformation options and region of applicability. Vertical datum and grid may be absent
-only where the compiled use does not require them. A one-epoch surface supports geometry at its date. A two-epoch
-enclosure requires a common footprint, ground alignment, compatible datums, exclusions, error bounds and an
-auditable difference operation. Use datum-aligned differences for detectable surface volume change (C086).
+only where the compiled use does not require them. A lane certificate resolves to a canonical scope binding its
+predicate kind, directed path revision, world, relevant input revisions and applicable window. Legal scope binds
+the loaded/empty vehicle and access predicates from §20. Eligibility scope binds the product/use, governing
+approval and lot qualification where firm lot flow is claimed (§18). Operability scope binds the actual modes,
+schedule/capacity and service window (§22). Validate these operands and their availability on the requested cut.
+A one-epoch surface supports geometry at its date. A two-epoch enclosure requires a common footprint, ground
+alignment, compatible datums, exclusions, error bounds and an auditable difference operation. Use datum-aligned
+differences for detectable surface volume change (C086).
 Qualify each method and support on an independently surveyed control. Density, overburden/fill, recovery and
 custody evidence remain separate (§§9, 17).
 
@@ -416,9 +422,10 @@
   datum operation, malformed topology or hash-valid wrong-purpose manifest fails validation before promotion.
 - **INV-GEO-3.** Match each lane's dated restriction and each lot/source approval independently. Portable
   allocations are single-host per concurrent episode. Railway access, transload service and the truck last mile
-  have independent edges. Firm supply requires current verified positive evidence on each applicable predicate
-  and a rule for any inapplicable predicate. Unchecked and expired states stay visible on candidate reach
-  (ADJ-X6-2/5).
+  have independent edges. Firm supply requires current verified positive evidence with matching scope on each
+  applicable predicate and a scoped rule for any inapplicable predicate. An otherwise valid certificate with
+  mismatched operands leaves that predicate unproved. Unchecked and expired states stay visible on candidate
+  reach (ADJ-X6-2/5).
 
 ### 10.6 Refusals and verbs
 
@@ -440,8 +447,10 @@
   WP-15's routing consumer. The directed fixture connects a yard and a truck gate and excludes an otherwise
   shorter unqualified origin. Require 1/1 qualified connection and 4/4 refusals for wrong datum, reversed direction,
   stale restriction and wrong purpose despite a valid digest. Log physical, legal, eligible and operable states.
-  Assert separately that `UnknownUnchecked` on an applicable predicate prevents firm supply. §45.3 assigns
-  GATE-GEO-04 its capability treatment (ADJ-R1-2).
+  Assert separately that `UnknownUnchecked` on an applicable predicate prevents firm supply. On the same valid
+  path, change the vehicle configuration and then the product/use while preserving the original certificates.
+  Require 2/2 scope mismatches to withhold firm supply and the matched positive to remain qualified. §45.3
+  assigns GATE-GEO-04 its capability treatment (ADJ-R1-2).
 - **KILL-GEO-1.** A native producer that fails its use-specific oracle, volume or route parity remains outside
   the admitted lane. Fall back to the qualified external compiler, or to tabular candidate topology where the
   external artifact fails. The associated spatial claim stays pending (B1 §6.7, X2, ADJ-X1-7).
````

### R2-cod_3-04 — Enforce the registered comparator and score scope

§11.3 already freezes comparator selection on discovery history. §11.6 still accepts a caller-supplied `--baseline`, while the intake equality checks in §11.4 list segment, lead class, unit and vintage only. An implementation could accept another baseline from the valid slate on the same cut. For a binary event that occurs, Brier skill `loss(baseline) − loss(candidate)` for a candidate at .60 is −.12 against a .80 baseline and +.33 against a .30 baseline. Both checks use the same candidate and outcome. This is a comparator-binding defect, independent of the null-monitor operating characteristic settled in R1.

The stated coverage denominator also needs a consequence in §11.5. With equal-weight paired improvements +.10 and −.30, the complete mean is −.10 and an available-case view of the first alone gives +.10. Reporting low coverage does not make that score a whole-cohort result. Tie `--baseline` to the design as an assertion and distinguish the confirmatory result from selective or available-case scores using the registered missingness/fallback rule. This retains the verbs consumed by P5 §32.8 and the independently frozen design under §40.7. Apply the check within the existing WP-09 / BD-050 capability.

````diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -479,9 +479,10 @@
 
 - **ADR-FCST-01. Freeze opportunities and baselines before forecast intake.** The independent opportunity roster
   names publisher, series, period, support, publisher unit, outcome vintage, coverage and missingness policy.
-  Register one canonical forecast per author/opportunity with the matched baseline and evidence cutoff. A strict
-  foresight target also requires registration before period start. An explicitly registered nowcast can use
-  available within-period information. Give the two lead times different segment IDs (ADJ-X8-3, C095).
+  Register one canonical forecast per author/opportunity with the exact scoring baseline and evidence cutoff.
+  Choose the scoring baseline in the frozen opportunity design before intake. A strict foresight target
+  also requires registration before period start. An explicitly registered nowcast can use available
+  within-period information. Give the two lead times different segment IDs (ADJ-X8-3, C095).
 - **ADR-FCST-02. Require independent dual time bounds and immutable resolution.** The intake witness's upper
   time bound must strictly precede both the fixed deadline and the earliest eligible disclosure's defensible
   lower bound. Archive the resolving bytes and independently witnessed publication evidence. A later first-seen
@@ -524,7 +525,10 @@
 ```
 
 The registered segment, lead class, unit and target vintage must match the frozen opportunity and resolver
-before intake. Score only the registered edition and keep the resolution's actual edition in its receipt.
+before intake. Treat `--baseline` as an assertion of that design's scoring baseline. A different otherwise
+valid comparator refuses with FQUARRY-REF-221 (exit 6). Keep any registered diagnostic comparators separate
+from the primary result and its confirmation decision. Score only the registered edition and keep the
+resolution's actual edition in its receipt.
 
 - **RL-AGG-01 · Issuer quarterly.** Named issuer/metric, perimeter, source ton unit and exact reported, organic
   or freight-adjusted ASP basis. Retain definition breaks and missing values (E018, E195, E1018).
@@ -559,9 +563,11 @@
 
 - **INV-FCST-1.** **G-FCST-1** verifies the independent roster and both time inequalities. Predictions, baselines,
   mappings and transitive input availability are pinned at the same cut. Resolution cannot rewrite that cut.
-- **INV-FCST-2.** An omitted or failed submission stays in the coverage denominator. A registered fallback is
-  eligible only when the estimand includes it. Forecast and baseline see the same outcome cohort. Report
-  scheduled, submitted, resolved and withheld/outage counts, raw and effective sample, and precommitted weights.
+- **INV-FCST-2.** An omitted or failed submission stays in the coverage denominator. Forecast and baseline see
+  the same registered outcome cohort. For a whole-cohort claim, resolve candidate omissions on observed
+  outcomes only by the registered fallback. Otherwise keep that claim pending and label the available-case
+  score descriptive. A claim for a predeclared selective policy uses its registered subset and coverage floor.
+  Report scheduled, submitted, resolved and withheld/outage counts, raw and effective sample and frozen weights.
 - **INV-FCST-3.** **G-FCST-2** makes eligibility computed. No historical backfill, support transfer, score pooling
   across unrelated lanes or unregistered look can satisfy a prospective gate. A region/actor changes its
   calibration state only on its eligible record. Record each monitor's statistical assumptions and alarm budget.
@@ -601,7 +607,9 @@
   about 98% of first validations. An illustrative alternative boundary of .07 gives cutoffs ≤117/≤112 and
   pass probabilities .9611/.8986 at .05 and .0221/.0066 at .07. That sensitivity does not qualify a .05 ceiling
   claim. Record the registered design and operating characteristic (ADR-VERIFY-02, ADJ-X2-6). Measure detection
-  and sharpness separately. Keep the lane descriptive if calibration fails. See the §45.3 capability row.
+  and sharpness separately. Mutate the requested comparator and omit a candidate forecast on an otherwise
+  resolved opportunity. Require the frozen comparator and the registered omission disposition before the
+  qualification decision. Keep the lane descriptive if calibration fails. See the §45.3 capability row.
 - **DERIVATION.** DOT sensitivity assumes equal monthly clusters, negligible intermonth dependence, `m` qualifying
   items per month and within-month loss ICC `ρ=.05`. Thus `n_eff(T)=T×m/[1+(m−1)ρ]`. At 25 to 50 items/month:
   204.55–260.87 effective observations by month 18 and 272.73–347.83 by month 24. The provisional sizing input
````

### R2-cod_3-05 — Verify the forecast commitment and the original tape separately

§11.3 tests an independent witness's time bounds and §11.4 stores a witness ID. The plan leaves the attested bytes, digest preimage and import comparison unspecified. A valid independent time receipt for a different distribution, as-of input set or opportunity gives no evidence about this forecast. C095 and C126 establish the audited designs for the exact forecast, input bytes, cutoff and independent time witness. At `franken_mining@f3134cb2`, `docs/security/THREAT-MODEL-M0.md:48,62` distinguishes default host time from an optional external timestamp, as scoped by C125. Reuse that distinction in §13.1.

WP-09 and BD-048/BD-020 commission a pre-build witnessed Day-1 roster with commitments or source dispositions, followed by exact-byte import and chronology controls. §11.7 currently puts most acceptance detail on the fixture. State explicitly what qualifies the live tape even when no live outcome is due. Synthetic chronology readiness can coexist with a pending M0 exit when the original roster is missing. Conversely, a captured roster and source disposition can qualify the capture stage while its outcomes remain pending. Use the §45.3 row unchanged and require the recorded witness to match the subject, not just the time.

````diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -482,11 +482,12 @@
   Register one canonical forecast per author/opportunity with the matched baseline and evidence cutoff. A strict
   foresight target also requires registration before period start. An explicitly registered nowcast can use
   available within-period information. Give the two lead times different segment IDs (ADJ-X8-3, C095).
-- **ADR-FCST-02. Require independent dual time bounds and immutable resolution.** The intake witness's upper
-  time bound must strictly precede both the fixed deadline and the earliest eligible disclosure's defensible
-  lower bound. Archive the resolving bytes and independently witnessed publication evidence. A later first-seen
-  fetch alone gives no lower bound on when publication began. Preserve revisions as linked outcome records and
-  score later vintages only on their own predeclared targets (INV-P4, ADJ-X6-1, ADJ-X8-3).
+- **ADR-FCST-02. Require independent dual time bounds and immutable resolution.** Verify the intake witness
+  against the canonical forecast commitment and an independently provisioned trust root. The witness's upper
+  time bound must strictly precede both the fixed deadline and the earliest eligible disclosure's defensible
+  lower bound. Archive the resolving bytes and independently witnessed publication evidence. A later first-seen
+  fetch alone supplies no lower bound on publication. Preserve revisions as linked records and score later
+  vintages on their predeclared targets (INV-P4, ADJ-X6-1, ADJ-X8-3, C095, C125–C126).
 - **ADR-FCST-03. Choose the score and analysis rule with the estimand.** Freeze the baseline slate and comparator
   selection on discovery history, loss scales, weights, tail, required margin, block unit, spending and
   power before confirmation. Label reconstructed history `HindcastOnly`. A signed monitor reports its observed
@@ -511,9 +512,10 @@
     id: ForecastId, opportunity: OpportunityId, author: ForecasterId, lane: LaneId,
     segment: ForecastSegmentId, lead_class: LeadClass, unit: UnitId, target_vintage: OutcomeVintage,
     model: ModelDigest, distribution: DistributionRef, baseline: ForecastBaselineId,
-    inputs: EvidenceCutId, resolver: ResolverSpecId, witness: IntakeWitnessId,
-}
-struct ResolutionReceipt {
+    inputs: EvidenceCutId, resolver: ResolverSpecId, commitment: ForecastCommitmentId,
+    witness: IntakeWitnessId,
+}
+struct ResolutionReceipt {
     opportunity: OpportunityId, edition: OutcomeVintage, artifact: CasRef,
     cell: SourceLocator, publication: PublicationWitnessId, closure: OpportunityDisposition,
 }
@@ -523,7 +525,13 @@
 }
 ```
 
-The registered segment, lead class, unit and target vintage must match the frozen opportunity and resolver
+The versioned forecast commitment covers the independent roster digest, opportunity, author, lane, segment,
+lead class, unit, target vintage, model, candidate distribution digest, exact baseline/input bytes by immutable
+manifest and resolver. The separate intake witness attests this digest for the forecast purpose. Compute the
+commitment before the witness exists and exclude the witness and receipt metadata from its digest preimage.
+Recompute the commitment from the imported bytes before testing chronology.
+
+The registered segment, lead class, unit and target vintage must match the frozen opportunity and resolver
 before intake. Score only the registered edition and keep the resolution's actual edition in its receipt.
 
 - **RL-AGG-01 · Issuer quarterly.** Named issuer/metric, perimeter, source ton unit and exact reported, organic
@@ -586,11 +594,14 @@
 
 ### 11.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-FCST-01 (M0 TARGET).** Start the tape and show closure for every due roster row with a witnessed
-  deadline and disposition. Run one valid registration and five negative fixtures: late intake, pre-capture
-  omission, early publication, wrong revision and future ancestor. Require 1/1 correct resolution, 5/5
-  refusals or withheld scores, and `closed_dispositions / due_roster_rows = 1` on a nonempty fixture roster.
-  With no live qualifying release yet, record operational readiness and keep prospective outcomes pending.
+- **GATE-FCST-01 (M0 TARGET).** Qualify the original independently captured Day-1 tape under WP-09 (BD-048,
+  BD-020). Verify byte-exact import and a recorded commitment or evidenced source disposition for every due
+  row of the independently fixed roster. Separately run one positive resolution and seven negatives: late
+  intake, pre-capture omission, early publication, wrong revision, future ancestor, valid time proof over
+  different inputs and valid time proof over a different opportunity. Require 1/1 correct resolution,
+  7/7 refusals or withheld scores and `closed_dispositions / due_roster_rows = 1` on a nonempty fixture roster.
+  Missing original capture keeps the exit stage open. An absent live outcome keeps its score pending, with
+  the tape and controls verified on their own evidence (§45.3, ADJ-R1-2/3).
 - **GATE-FCST-02 (M1 TARGET).** Size within one registered lane using paired losses clustered at origin/letting
   or another justified shared-shock block. Permute paired losses only under valid exchangeability. For the
   calibration-monitor design, use 2,000 independent null simulations per fresh validation and a reserved lifetime
@@ -763,7 +774,8 @@
 heads and the proof scopes a replay can establish. Read indices are rebuildable projections of a named head.
 
 **FACT.** Mining's portable determinism gate lists 18 families across 14 crates at the inspected pin (E135).
-Its forecast clock is the host clock (E136). The B7 reference reducer checks 120 permutations of five synthetic
+Its forecast journal uses host time by default, with optional external timestamp verification (E136, C125).
+The B7 reference reducer checks 120 permutations of five synthetic
 events and a hash-chain prefix against an expected head. It does not exercise native durable recovery or prove
 that events were observed before capture (B7 §§3.4–3.5, X8 §2, `b7_agency_refuters.py`).
 Treat those as distinct receipts.
````

### R2-cod_3-06 — Give paired exogenous draws a policy-independent identity

§13.4 calls for logical draws keyed by an `event/index`. §9.4 gives the common event queue a sequence, and §32.4 permits different policy actions to change how many events it processes. If the implementation uses that queue sequence as the RNG index, inserting an unrelated action changes the weather draw's index from 1 to 2 in a two-event fixture. Each replay can still be exactly deterministic. The two arms nevertheless evaluate different exogenous histories, violating INV-GYM-2 and changing the pairing assumed by §32.9 and C118. P6A §35 supplies `KernelCtl` and Philox inputs, but neither alone fixes the draw identity.

Use stable scenario opportunity identifiers for shared innovations and the policy namespace for policy draws. Keep state-dependent response laws free to react to the policy. A synthetic divergence control can run with the existing M1 replay fixture to distinguish paired indexing from deterministic per-trace replay. It leaves the seal and verifier stages in place.

````diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -856,10 +856,14 @@
 | `DeterministicPerIsa` | Same output within admitted target/build/thread policy. Scoped solver replay |
 | `ThreadVariant` | Exploration only. No certification or confirmation |
 
-Logical random draws key on realization namespace, exogenous process, entity and event/index so unrelated policy
-actions leave draws coupled. Pin fixed reductions and tie-breakers. Reject nonfinite numeric inputs for affected
-kernels. Store authorized outputs when a weaker class cannot reproduce a portable digest. Independently
-check feasibility and reported error bounds before exposing a certified decision that uses a solver.
+Key shared exogenous innovations by the sealed realization, registered process, entity, stable scenario
+opportunity and draw slot. Use a scenario-defined opportunity such as a scheduled shipment demand slot.
+Derive the opportunity identity independently of policy actions, scheduler sequence and call order. The
+registered response law may depend on the realized state while the matched exogenous innovation stays fixed.
+Policy randomness uses its own namespace (§32, INV-GYM-2). The replay contract pins the key/counter mapping
+and RNG revision along with fixed reductions and tie-breakers. Reject nonfinite inputs for affected kernels.
+Store authorized outputs where a weaker class cannot reproduce a portable digest. Independently check
+feasibility and error bounds before exposing a certified decision that uses a solver.
 
 ### 13.5 Invariants and guards
 
@@ -910,8 +914,11 @@
   GATE-AUTH-04 (WP-03, BD-009). For this M1 stage (WP-17, BD-041), retain the independent roster and signed
   terminal expectation. Require 1/1 valid control and 4/4 detections for a truncated range, pre-capture omission,
   valid bytes with the wrong purpose and a divergent checkpoint. Require `portable_matches / portable_fixtures = 1`
-  across macOS arm64 and Linux x86-64 on a nonempty registry. Missing target runs stay pending. Truth custody
-  also requires GATE-SEAL-01 with positive replay and denied-read evidence.
+  across macOS arm64 and Linux x86-64 on a nonempty registry. Include a synthetic paired draw fixture with
+  one unrelated policy event inserted before the same demand and weather opportunities. Require identical
+  shared innovation keys and bytes across both traces. Changing the scenario opportunity must change the
+  key on the matching control. Missing target runs stay pending. Truth custody also requires GATE-SEAL-01
+  with positive replay and denied-read evidence.
 - **KILL-LEDGER-1.** Any duplicate business effect, published corrupted artifact or verified incomplete
   witness halts that lane's promotion. Fall back to read-only audit at the last independently verified head or
   a fresh synthetic discovery branch. Preserve the incident and requalify before re-enabling mutations.
````

## Rulings challenged

None. Both upward and tie-down FHWA controls reproduced under ADJ-R1-1. The proposed fixture changes stay inside existing §45.3 treatments under ADJ-R1-2. ADJ-R1-3's five verdicts and independent-rerun requirement remain in force.

## Checked and fine

Checked all 14 P2 gate or intake references against their 22 §45.3 rows and reconciled their WP and bead IDs to §§46–47. Searched the §8–13 types, verbs, IDs and refusal codes across the other parts and register, including all 24 P2 refusal-table rows and their exits. The R1 command aliases, exit-6 split, M0 versus M1 ledger staging, and leaf wire ownership still align. Recomputed the existing fixture arithmetic using `python3 -I -c`, including the 40% break-even, 24 dry st and 21.77243376 metric tonnes, ASP/matched-contribution bridge, OD margins, forecast vintages, lifetime spending and all four monitor cutoffs, DOT/USGS effective counts, bridge checks and roster sizes. Checked pinned factual premises against the case verification ledger and mining source. These were source and arithmetic checks on the plan.
