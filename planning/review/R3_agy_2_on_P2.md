# R3 plan review · agy_2 · P2

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-agy_2-01 | P2:§11.4, §11.7 | correctness | structural | Remove post-import `EvidenceCutId`/`JournalDigest` from Day-1 `ForecastCommitment` preimage and align `GATE-FCST-01` fallback to `P8` §45.3. |
| R3-agy_2-02 | P2:§10.4, §10.7 | correctness | structural | Make `DirectedLane` hold `DirectedLaneId` and per-scope `Vec<ScopedLaneCertificate>`, date `NotApplicable` rules, and align `GATE-GEO-04` to `P8`. |
| R3-agy_2-03 | P2:§9.4, §12.4–§12.6 | implementability | major | Pin `ExactRatio` two-field JSON wire shape, `unsigned_abs` for `i128::MIN`, `FQUARRY-REF-491` wire refusal, and a 14-case `GATE-SURF-02` decoder roster. |
| R3-agy_2-04 | P2:§8.4, §8.6–§8.7, §9.7 | implementability | major | Type `CountedPopulationRef` on `ClaimRecord`, map 73-st double-count vs alias-partial exits, and align `GATE-CLAIM-01` and `GATE-CORE-01` to `P8`. |
| R3-agy_2-05 | P2:§11.5, §11.7 | implementability | major | Enforce scoring-time `FQUARRY-REF-221`, clarify `GATE-FCST-02` fallback `−.30` vs no-fallback `Pending` (`FQUARRY-REF-223`), and cross-reference `GATE-FCST-03/04`. |
| R3-agy_2-06 | P2:§13.4, §13.7 | seam | major | Type domain-separated `ExogenousDrawKey` alongside `KernelCtl` and clarify that a `Pending` missing target keeps M1 `exit` `GATE-LEDGER-02` open. |
| R3-agy_2-07 | P2:§§8.3–13.3 | value | major | Add a concise one-sentence `*Why:*` rationale to the 18 `P2` ADRs lacking an explicit rationale (full 21-ADR audit included). |

## Changes

### R3-agy_2-01 — Make Day-1 `ForecastCommitment` ledger-independent (`BD-048` → `BD-020`) and align `GATE-FCST-01` to `P8` §45.3

Auditing R2's Day-1 tape integration (`I2_cod_4_P2.md` / `R2-cod_3-05`) against `P2` §9.4 and `P8_lead.md` §45.3–§47 exposes a structural preimage defect and an exit-fallback omission:

1. **Build-order impossibility in the `ForecastCommitment` preimage:** `P2` §11.4 binds `evidence cut` (`inputs: EvidenceCutId`) inside the canonical pre-witness commitment preimage and requires `BD-020` to recompute that exact digest from imported Day-1 bytes before testing chronology. However, `P2` §9.4 defines `EvidenceCut` with `recorded_head: JournalDigest` and `source_cut: CasRef`. Under `P8` §46.2–§47, Day-1 capture (`BD-048`, `Depends on: —`) runs *outside and before the build chain*, before `WP-03` (`fquarry-ledger`) exists — so no `JournalDigest` exists when the Day-1 intake witness signs the commitment. Including `EvidenceCutId` either blocks Day-1 commitment generation or invalidates the witness signature when `BD-020` imports the tape into CAS.
   - **Fix:** Define `ForecastCommitment` explicitly over ledger-independent fields (schema version, independent roster digest, opportunity/author/lane/segment/lead/unit/vintage/model/baseline/resolver, external cutoff timestamps `valid_at`/`known_at`, and immutable size+digest manifests of distribution, baseline and as-of input bytes), explicitly excluding `ForecastId`, commitment ID, post-import `recorded_head` (`EvidenceCutId`), witness and receipt metadata. On `BD-020` import, `fquarry-ledger` ingests the raw bytes verbatim, verifies the Day-1 `ForecastCommitment` digest + witness unchanged, and attaches the post-import `EvidenceCutId` referencing those CAS bytes and timestamps.
2. **Mixed-row `P8` §45.3 fallback alignment:** `P8` §45.3 (`GATE-FCST-01`, `M0 exit`, `WP-09 / BD-048, BD-020`) specifies `date moves on a missing original tape or an import/chronology failure; narrow: an evidenced missed-opportunity disposition under §11`. State `M0 exit`, the refusal codes (`FQUARRY-REF-308` / `222`, exit 8) for the seven negative controls, and that an evidenced missed-opportunity disposition closes only via a narrowed receipt leaving that forecast withheld (`ADJ-R1-2/3`).

~~~diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -530,6 +530,14 @@
 
 ```rust
 enum LeadClass { StrictForesight, RegisteredNowcast }
+struct ForecastCommitment { // canonical pre-witness manifest; ledger-independent for Day-1 BD-048
+    schema: FormatVersion, roster_digest: Digest, opportunity: OpportunityId, author: ForecasterId,
+    lane: LaneId, segment: ForecastSegmentId, lead_class: LeadClass, unit: UnitId,
+    target_vintage: OutcomeVintage, model: ModelDigest, distribution_digest: Digest,
+    baseline: ForecastBaselineId, baseline_manifest: ByteManifestDigest,
+    input_manifest: ByteManifestDigest, valid_at: ObservationTime, known_at: AvailabilityBound,
+    resolver: ResolverSpecId,
+}
 struct ForecastRegistration {
     id: ForecastId, opportunity: OpportunityId, author: ForecasterId, lane: LaneId,
     segment: ForecastSegmentId, lead_class: LeadClass, unit: UnitId, target_vintage: OutcomeVintage,
@@ -546,12 +554,14 @@
 }
 ```
 
-The versioned canonical commitment binds the independent roster digest, opportunity, author, lane, segment,
-lead class, unit, target vintage, model, distribution digest, baseline identity and bytes, evidence cut,
-resolver and exact as-of input bytes through an immutable manifest. Bind baseline and input sizes and digests
-in that manifest. Exclude the commitment's own ID, intake witness and receipt metadata from its preimage.
-The witness attests the commitment digest and forecast purpose. Recompute the digest from the exact imported
-bytes before testing chronology.
+The versioned `ForecastCommitment` binds the independent roster digest, opportunity, author, lane, segment,
+lead class, unit, target vintage, model, distribution digest, baseline identity, resolver, external cutoff
+timestamps (`valid_at`, `known_at`) and exact raw byte sizes and digests for baseline and as-of inputs.
+Exclude `ForecastId`, the commitment's own ID, post-import ledger `recorded_head` (`EvidenceCutId`), intake
+witness and receipt metadata from its preimage so pre-build Day-1 capture (`BD-048`, before `WP-03` exists)
+produces the exact bytes `BD-020` imports into CAS. The witness attests the commitment digest and forecast
+purpose. On import, recompute the digest verbatim from the imported bytes before testing chronology and bind
+the post-import `EvidenceCutId` to those same CAS bytes and cutoff timestamps.
 
 Verify segment, lead class, unit and target vintage against the frozen opportunity and resolver before intake.
 `--baseline` asserts the design's exact scoring baseline. An alternate comparator conflicts even when otherwise
@@ -622,14 +632,16 @@
 
 ### 11.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-FCST-01 (M0 TARGET).** Qualify the independently captured original Day-1 tape under WP-09
-  (BD-048, BD-020). Import the original bytes and verify an eligible commitment or evidenced source disposition
-  for each due row of the independently fixed roster. Separately run one positive resolution and seven negatives:
-  late intake, pre-capture omission, early publication, wrong revision, future ancestor, valid time proof over
-  different as-of inputs, and valid time proof over a different opportunity. Require 1/1 correct resolution,
-  7/7 refusals or withheld scores, and `closed_dispositions / due_roster_rows = 1` on a nonempty fixture roster.
-  Missing original capture keeps the M0 exit open. Missing live outcomes leave their scores pending while
-  capture, import and fixture controls are judged on their own evidence (§45.3, ADJ-R1-2/3).
+- **GATE-FCST-01 (M0 exit TARGET, WP-09 / BD-048, BD-020).** Qualify the independently captured original Day-1
+  tape. Import the original bytes into CAS and verify an eligible `ForecastCommitment` or evidenced source
+  disposition for each due row of the independently fixed roster. Separately run one positive resolution and
+  seven negatives: late intake (`FQUARRY-REF-308`, exit 8), pre-capture omission, early publication, wrong
+  revision, future ancestor, valid time proof over different as-of inputs, and valid time proof over a different
+  opportunity (`FQUARRY-REF-222`, exit 8). Require 1/1 correct resolution, 7/7 refusals or withheld scores, and
+  `closed_dispositions / due_roster_rows = 1` on a nonempty fixture roster. Per §45.3, a missing original tape
+  or import/chronology failure leaves M0 open (`date moves`); an evidenced missed-opportunity disposition closes
+  only via a narrowed receipt leaving that forecast withheld, and absent live outcomes stay `Pending` while
+  capture, import and fixture controls are judged on their own evidence (ADJ-R1-2/3).
 - **GATE-FCST-02 (M1 TARGET).** Size within one registered lane using paired losses clustered at origin/letting
   or another justified shared-shock block. Permute paired losses only under valid exchangeability. For the
   calibration-monitor design, use 2,000 independent null simulations per fresh validation and a reserved lifetime
~~~

### R3-agy_2-02 — Support multi-scope `DirectedLane` certificates + `DirectedLaneId`, date `NotApplicable`, and align `GATE-GEO-04` to `P8`

Auditing R2's lane-witness integration (`R2-cod_3-03`) against `P4` §30.4 and `P8_lead.md` §45.3/§47 reveals three defects:

1. **Singular `ScopedLaneCertificate` blocks multi-vehicle / multi-use edges:** `P2` §10.4 defines `DirectedLane` with singular `legal`, `eligible` and `operable: ScopedLaneCertificate` fields and omits `id: DirectedLaneId` (referenced by `P4` §30.4 `LaneAssessment.path: DirectedLaneId`). One physical quarry-to-market road or rail edge routinely serves multiple truck axle configurations (§20), DOT products/uses (§18) and service schedules (§22); a singular field forces duplicating road geometry per `(vehicle × product × lot × shift)` or prevents holding more than one certificate per edge. Change `legal`, `eligible` and `operable` to `Vec<ScopedLaneCertificate>` keyed by `LaneCertificateScopeRef` (where no matching scope evaluates to `UnknownUnchecked` and withholds firm supply under `FQUARRY-REF-206`, exit 4), preserving R2's 2/2 operand-mismatch control cleanly.
2. **Undated `CertificateState::NotApplicable`:** `NotApplicable { rule: RuleRef }` omits `witness: EvidenceRef` and `valid: HalfOpenInterval`, even though `INV-GEO-3` requires a scope-matched dated rule for each inapplicable predicate (otherwise a seasonal posting or new DOT approval requirement cannot invalidate a prior exemption). Add `witness` and `valid` to `NotApplicable`.
3. **Single `P8` `M0–M1 capability` stage:** `P8` §45.3 and §47 (`BD-052`, `Depends on: BD-019`) define ONE `M0–M1 capability` row for `GATE-GEO-04` owned by `WP-08 / BD-052`, whereas `P2` §10.7 titles it `(M0 oracle artifact, M1 consumer parity TARGET)` as if `WP-15` owned a second M1 stage. Clarify `M0–M1 capability` (`WP-08 / BD-052`), with `WP-15`'s routing consumer exercising the artifact only when admitted so capability failure (`KILL-GEO-1`) never blocks `WP-15`'s M1 exit (`GATE-HAUL-01`).

~~~diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -392,13 +392,13 @@
     VerifiedFalse { witness: EvidenceRef, rule: RuleRef, valid: HalfOpenInterval, reason: RefusalReason },
     UnknownUnchecked { missing: Vec<EvidenceNeed> },
     Expired { expired_at: ObservationTime, prior_witness: EvidenceRef },
-    NotApplicable { rule: RuleRef },
+    NotApplicable { witness: EvidenceRef, rule: RuleRef, valid: HalfOpenInterval },
 }
 struct ScopedLaneCertificate { scope: LaneCertificateScopeRef, state: CertificateState }
 struct DirectedLane {
-    from: GateOrNodeId, to: GateOrNodeId, metrics: LaneQuantityRefs,
-    physical: ScopedLaneCertificate, legal: ScopedLaneCertificate,
-    eligible: ScopedLaneCertificate, operable: ScopedLaneCertificate,
+    id: DirectedLaneId, from: GateOrNodeId, to: GateOrNodeId, metrics: LaneQuantityRefs,
+    physical: ScopedLaneCertificate, legal: Vec<ScopedLaneCertificate>,
+    eligible: Vec<ScopedLaneCertificate>, operable: Vec<ScopedLaneCertificate>,
 }
 ```
 
@@ -406,10 +406,13 @@
 software/version, transformation options and region of applicability. Vertical datum and grid may be absent
 only where the compiled use does not require them. Each lane certificate has a canonical scope with predicate,
 directed path revision, world, input revisions and applicability window. Its evidence witnesses the state for
-that scope. Physical scope binds the compiled topology and endpoints. Legal scope binds loaded and empty
-vehicle revisions and the §20 access predicates. Eligibility binds the product/use, approval and any lot
-qualification required for firm flow (§18). Operability binds modes, schedule, capacity and service window (§22).
-Validate the witness, exact operands and their availability on the requested cut.
+that scope. Physical scope binds the compiled topology and endpoints. Because one physical edge serves multiple truck
+configurations, products/uses and service schedules, `legal`, `eligible` and `operable` store per-scope
+certificates keyed by `LaneCertificateScopeRef` (an absent scope evaluates to `UnknownUnchecked` and withholds
+firm supply under `FQUARRY-REF-206`, exit 4). Legal scope binds loaded and empty vehicle revisions and §20
+access predicates; eligibility binds product/use, approval and any lot qualification for firm flow (§18);
+operability binds modes, schedule, capacity and service window (§22). Validate each witness, exact operands,
+validity interval (including `NotApplicable` exemptions) and availability on the requested cut.
 
 A one-epoch surface supports geometry at its date. A two-epoch enclosure requires a common footprint, ground
 alignment, compatible datums, exclusions, error bounds and an auditable difference operation. Use datum-aligned
@@ -455,15 +458,16 @@
 
 ### 10.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-GEO-04 (M0 oracle artifact, M1 consumer parity TARGET).** At M0 compile and independently read one bounded
-  case through the oracle lane (WP-08, BD-052, GATE-DATA-03). At M1 exercise that artifact when admitted through
-  WP-15's routing consumer. The directed fixture connects a yard and a truck gate and excludes an otherwise
-  shorter unqualified origin. Require 1/1 qualified connection and 4/4 refusals for wrong datum, reversed direction,
-  stale restriction and wrong purpose despite a valid digest. Log physical, legal, eligible and operable states.
-  Separately require `UnknownUnchecked` to block firm supply on applicable predicates. On the same path, retain
-  the certificates while changing the vehicle and then the product/use in separate cases. Both mismatches must
-  withhold firm supply (2/2) and the matching control stays qualified. The §45.3 capability window stands
-  (ADJ-R1-2).
+- **GATE-GEO-04 (M0–M1 capability TARGET, WP-08 / BD-052).** Compile and independently read one bounded case
+  through the oracle lane (`WP-08 / BD-052`, separate from M0 exit `GATE-DATA-03`); when admitted, `WP-15`'s M1
+  routing consumer exercises the artifact without blocking `WP-15`'s M1 exit (`GATE-HAUL-01`). The directed
+  fixture connects a yard and a truck gate and excludes an otherwise shorter unqualified origin. Require 1/1
+  qualified connection and 4/4 refusals (`FQUARRY-REF-130`/`207`) for wrong datum, reversed direction, stale
+  restriction and wrong purpose despite a valid digest. Log physical, legal, eligible and operable states.
+  Separately require `UnknownUnchecked` to block firm supply on applicable predicates (`FQUARRY-REF-206`, exit 4).
+  On the same path, retain the certificates while changing the vehicle and then the product/use in separate
+  cases: both scope mismatches must withhold firm supply (2/2) while the matching control stays qualified.
+  Failure invokes `KILL-GEO-1` inside the §45.3 capability window (ADJ-R1-2).
 - **KILL-GEO-1.** A native producer that fails its use-specific oracle, volume or route parity remains outside
   the admitted lane. Fall back to the qualified external compiler, or to tabular candidate topology where the
   external artifact fails. The associated spatial claim stays pending (B1 §6.7, X2, ADJ-X1-7).
~~~

### R3-agy_2-03 — Pin `ExactRatio` wire shape, `i128::MIN` `unsigned_abs`, `FQUARRY-REF-491`, and a 14-case `GATE-SURF-02` decoder roster

Auditing R2's exact decimal-string codec (`R2-cod_3-02`) against `P2` §9.4, `P7` `ADR-VERIFY-02` and `P8` §45.3 (`BD-024`) shows four implementability gaps:

1. **Unspecified `ExactRatio` JSON object shape:** §12.4's decimal-string grammar forbids `/`, yet §12.6 tests `1/u128::MAX` as a ratio without stating whether `ExactRatio` encodes as `{"num":"<i128>","den":"<u128>"}` or a slash string. Pin the two-field object form explicitly (recomputed literals: `2^53+1 = 9007199254740993`, `i128::MIN = -170141183460469231731687303715884105728`, `u128::MAX = 340282366920938463463374607431768211455`).
2. **`i128::MIN` overflow trap in `gcd`:** In Rust `i128::MIN.abs()` panics; pin `num.unsigned_abs()` (`u128`) in §9.4 and §12.4 so `i128::MIN` reduces safely.
3. **Missing wire refusal mapping:** State explicitly that malformed decimal strings, JSON numeric tokens, range breaches and non-canonical ratios fail wire decode with `FQUARRY-REF-491` (exit 8), distinct from domain arithmetic overflow/zero-denominator (`FQUARRY-REF-104`, exit 3).
4. **Open-ended negative decoder roster (`ADR-VERIFY-02`):** §12.6 lists exact counts (`9/9`, `5/5 or 6/6`, `3/3`) for other envelope controls but gives no fixed count for the new negative decoder checks. Pin a deterministic `3/3` positive + `14/14` negative decoder roster covering every grammar, range and ratio-reduction clause (`+1`, `01`, `-0`, `1.5`, `1e3`, `" 1"`, JSON number `9007199254740993`, `i128::MAX+1`, `i128::MIN-1`, `-1` for `u128`, `u128::MAX+1`, `den="0"`, unreduced `{"num":"2","den":"4"}`, non-canonical `{"num":"0","den":"2"}`), mark `M0 exit` (`WP-07 / BD-024`, `date moves`), and align the M1/M2/M3 `GATE-SURF-02` repeats to `P8` §45.3.

~~~diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -256,9 +256,10 @@
 Mass state is a quantity axis. The moisture-fraction convention belongs to the conversion claim and its
 card. The checked pair requires matching support, cut and counted flow, with as-weighed and reconciled
 oven-dry values and the actual moisture claim used (§17, ADJ-X5-3/7). An SSD conversion needs the registered
-method evidence for that state (ADJ-X5-6, ADJ-X7-9). Use checked reduced-ratio operations, canonical zero
-`0/1`, and refuse overflow or a zero denominator before money rounding (ADJ-X7-4). Project exact integer
-components through the canonical §12 codec.
+method evidence for that state (ADJ-X5-6, ADJ-X7-9). Use checked reduced-ratio operations (`num.unsigned_abs()`
+so `i128::MIN` never overflows `abs()`), canonical zero `0/1`, and refuse overflow or a zero denominator
+(`FQUARRY-REF-104`, exit 3) before money rounding (ADJ-X7-4). Project exact integer components through the
+canonical §12 decimal-string codec.
 
 `TemporalStamp` is the persisted bitemporal interval for an observation or revision. `EvidenceCut` selects
 instant, availability, recorded head and source scope for a query or decision. `EvidenceCutId` binds those
@@ -740,11 +741,14 @@
 `notice_digest` from the applicable notice bundle and preserve its corpus, confidentiality and coverage metadata.
 
 For CLI, MCP and other FMT-ENV-1 JSON projections, encode exact `i128` or `u128` money and quantity components
-as decimal strings. The ASCII grammar permits `0`, a nonzero digit followed by zero or more digits, and a
-leading minus on nonzero signed values only. Reject plus signs, leading zeros, `-0`, fractions, exponents,
-numeric tokens and values outside the checked signed or unsigned range. Decode exactly before validating
-§9.4's positive denominator and reduced ratio. Preserve units and scale. Inexact observations and statistics
-use their registered schemas. FA worker payloads follow FMT-FAINTENT-1 (§39).
+as base-10 strings; encode `ExactRatio` as two decimal-string fields `{"num":"<i128>","den":"<u128>"}` (never
+a float or slash string). The ASCII grammar permits `0`, a nonzero digit followed by zero or more digits, and a
+leading minus on nonzero signed values only. Reject plus signs, leading zeros, `-0`, whitespace, fractions,
+exponents, JSON numeric tokens and values outside the checked signed or unsigned range. Decode exactly before
+validating §9.4's `den > 0`, canonical `0/1` and `gcd(num.unsigned_abs(), den) == 1`. Any malformed string,
+numeric token, range breach or non-canonical ratio fails wire decode with `FQUARRY-REF-491` (exit 8), distinct
+from domain-arithmetic `FQUARRY-REF-104` (exit 3). Preserve units and scale. Inexact observations and
+statistics use their registered schemas. FA worker payloads follow FMT-FAINTENT-1 (§39).
 
 Render the five required flags as constant `false`: `execution_authorized`, `regulatory_compliance_claim`,
 `reserve_disclosure_claim`, `geotechnical_signoff` and `source_qualification_claim`. Under ADJ-P-10 the
@@ -782,7 +786,7 @@
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
 | FQUARRY-REF-490 | 3 | Wording exceeds supported assurance or scope | `fquarry claim explain --ref ID` |
-| FQUARRY-REF-491 | 8 | Wire, flag or status invalid | `fquarry robot-docs refusal FQUARRY-REF-491` |
+| FQUARRY-REF-491 | 8 | Wire, flag, exact-number or status invalid | `fquarry robot-docs refusal FQUARRY-REF-491` |
 | FQUARRY-REF-310 | 9 | Sim commit status temporarily unavailable (§33) | `fquarry action status --occurrence ID` |
 
 ### 12.6 Verbs, gates, kills, OPEN and what it does not claim
@@ -792,13 +796,18 @@
 modeled commit under mandate. Replay reports the recorded one. Shadow holds private drafts and Reality
 serves public analysis and scoped forecast intake. A released receipt never performs an external action.
 
-- **M0 envelope fixture for GATE-SURF-02 (§34).** With nine exit classes (0 plus 2–9), verify 9/9 examples
-  through CLI and reference wire decoding, including the paired stale/unknown distinction. Mutate each of
-  the five required false flags to true, and the sixth where enabled. Require 5/5 or 6/6 rejections as
-  dictated by the schema. Also reject exit 1, duplicate flags and a status/exit mismatch (3/3).
-  Add exact round trips for `2^53+1` as a minor-unit amount, `i128::MIN` as a signed amount and
-  `1/u128::MAX` as a ratio. Use the same decoder for malformed strings, out-of-range values and numeric tokens.
-  Repeat exact-number conformance for each admitted projection at its §45.3 stage (WP-07 / BD-024 for M0).
+- **M0 exit envelope fixture for GATE-SURF-02 (`WP-07 / BD-024`, `date moves`; §34, §45.3).** With nine exit
+  classes (0 plus 2–9), verify 9/9 examples through CLI and reference wire decoding, including the paired
+  stale/unknown distinction. Mutate each of the five required false flags to true, and the sixth where enabled.
+  Require 5/5 or 6/6 rejections as dictated by the schema. Also reject exit 1, duplicate flags and a status/exit
+  mismatch (3/3). Require 3/3 exact round trips for `2^53+1` (`9007199254740993`), `i128::MIN`
+  (`-170141183460469231731687303715884105728`) and `1/u128::MAX` as `ExactRatio`
+  `{"num":"1","den":"340282366920938463463374607431768211455"}`, plus 14/14 `FQUARRY-REF-491` (exit 8) decoder
+  rejections for `+1`, `01`, `-0`, `1.5`, `1e3`, `" 1"`, JSON number `9007199254740993`, `i128::MAX+1`,
+  `i128::MIN-1`, `-1` for `u128`, `u128::MAX+1`, `den="0"`, unreduced `{"num":"2","den":"4"}` and
+  non-canonical `{"num":"0","den":"2"}` (ADR-VERIFY-02). Repeat exact-number conformance across M1 CLI
+  (`WP-19/BD-043`), M2 MCP (`WP-22/BD-045`) and DecisionCard (`WP-24/BD-045`), and M3 TUI (`WP-25/BD-046`)
+  `GATE-SURF-02` exit stages.
 - **KILL-SURF-WIRE.** A mismatch or leakage disables the affected projection. Fall back to CLI with verified
   structured reads and scoped dispositions. Quarantine the implicated release artifacts before requalification.
 - **OPEN-SURF-1.** Surface owner and lead, M0. Ratify the provisional sixth field in the release schema.
~~~

### R3-agy_2-04 — Type `CountedPopulationRef` on `ClaimRecord`, map double-count vs alias exits, and align `GATE-CLAIM-01` & `GATE-CORE-01` to `P8`

Auditing R2's counted-population integration (`R2-cod_3-01`) and §9.7 against `P8` §45.3/§47:

1. **Untyped counted population on `ClaimRecord`:** `ADR-CLAIM-01` and §8.4 require a "separately checkable counted population", yet `ClaimRecord` omits any typed population field (leaving membership and alias-resolution state hidden in opaque `ProvenanceRef`). Add `PopulationResolution` (`Disjoint`, `ReconciledAllocation`, `UnresolvedAlias`), `CountedPopulationRef` and `population: Option<CountedPopulationRef>` on `ClaimRecord`.
2. **Unspecified refusal and exit codes for the R2 M0 fixtures:** §8.7 rejects the 73-st double-counted sum (`25 + 25 + 23`) and leaves an unresolved alias as a partial result without stating which refusal/exit applies. Bind double-counting to `FQUARRY-REF-101` (exit 3) in §8.6–§8.7 and bind unresolved alias overlap to a degraded partial/bounded return (exit 4 with `DegradeReason`, never silent exit 0).
3. **`P8` §45.3 stage/WP alignment:** Add explicit `M0 exit` (`WP-02 / BD-006`) and `M1 exit` (`WP-17 / BD-041`, `date moves`) labels to `GATE-CLAIM-01`, and add `M0 exit`, `WP-02 / BD-004`, `date moves`, `FQUARRY-REF-102` (exit 3) and companion `BD-005` (`KAT-AGG-04` exact money) to `GATE-CORE-01` (§9.7).

~~~diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -66,10 +66,14 @@
     CatchAll { model: ResidualModelId, floor: RegisteredFloorId },
     FlipMargin { assumption: AssumptionId, threshold: TypedThreshold, probability: NotStated },
 }
+enum PopulationResolution { Disjoint, ReconciledAllocation { mapping: SupportMappingId }, UnresolvedAlias }
+struct CountedPopulationRef {
+    grain: PopulationGrain, members_digest: Digest, resolution: PopulationResolution,
+}
 struct ClaimRecord {
     world: WorldKind, subject: SubjectRef, measurand: MeasurandId,
-    support: SupportRef, time: TemporalStamp, cut: EvidenceCutId, representation: Representation,
-    origin: OriginRef, evidence: ComputedEvidence, knowledge: KnowledgeState,
+    support: SupportRef, population: Option<CountedPopulationRef>, time: TemporalStamp, cut: EvidenceCutId,
+    representation: Representation, origin: OriginRef, evidence: ComputedEvidence, knowledge: KnowledgeState,
     calibration: CalibrationRef, absence: Option<AbsenceRecordId>, uu: Option<UuTerm>,
     lane: ClaimLane, determinism: DeterminismClass, forecast: Option<ForecastId>,
     lineage: ProvenanceRef, access: AccessClass, supersedes: Option<ClaimId>,
@@ -145,7 +149,7 @@
 
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
-| FQUARRY-REF-101 | 3 | Measurand operator, family, support or edition mismatch | `fquarry claim explain --ref ID` |
+| FQUARRY-REF-101 | 3 | Measurand, support, edition or population overlap | `fquarry claim explain --ref ID` |
 | FQUARRY-REF-201 | 3 | A verb demands a number where the support is unobservable | `fquarry claim absence --id ID` |
 | FQUARRY-REF-202 | 3 | Missing UU term or reference class | `fquarry claim explain --ref ID --show-flip` |
 | FQUARRY-REF-203 | 6 | Claim observations conflict or are stale | `fquarry claim trace --id ID --known-at T` |
@@ -161,13 +165,15 @@
 
 ### 8.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-CLAIM-01 (M0 fixtures, M1 deployed trace TARGET).** Run the M0 standalone fixture at WP-02 / BD-006.
-  Require 12/12 world × family and 10/10 eligible/ineligible absence outcomes with positive controls. Apply the
-  claim audit to synthetic decision claims at M0 and to all decision claims on the signed M1 trace (WP-17 /
-  BD-041, GATE-GYM-01). In each stage require a nonempty denominator, `single_valid_uu / all_decision_claims = 1`,
-  and zero unauthorized class upgrades. In the M0 claim fixture two distinct 25-st tickets at one gate and hour
-  sum to 50 st. At the later cut replace one with its linked 23-st revision for 48 st. Reject the 73-st sum that
-  counts both versions. An unresolved alias leaves a partial result. The exit scopes follow §45.3 (ADJ-R1-2).
+- **GATE-CLAIM-01 (M0 exit `WP-02 / BD-006`, M1 exit `WP-17 / BD-041`; `date moves`, TARGET).** Run the M0
+  standalone fixture (`WP-02 / BD-006`) requiring 12/12 world × family and 10/10 eligible/ineligible absence
+  outcomes with positive controls. Apply the claim audit to synthetic decision claims at M0 and to all decision
+  claims on the signed M1 trace (`WP-17 / BD-041`, `GATE-GYM-01`). In each stage require a nonempty denominator,
+  `single_valid_uu / all_decision_claims = 1`, and zero unauthorized class upgrades. In the M0 counted-population
+  fixture, two distinct 25-st tickets at one gate and hour sum to 50 st; at the later cut, replacing one with its
+  linked 23-st revision gives 48 st; summing both versions to 73 st refuses with `FQUARRY-REF-101` (exit 3); and
+  an unresolved alias returns a degraded partial/bounded result (exit 4 with `DegradeReason`, never silent exit 0)
+  matching §45.3 (ADJ-R1-2).
 - **KILL-CLAIM-1.** One leaked value or unsupported upgrade disables the affected renderer. Serve state and
   visible provenance only through `claim show` and `claim explain` until positive and negative controls pass.
 - **OPEN-CLAIM-1.** Evidence lead with quality staff, M1. Register site/lot absence sensitivity and expiry plus
@@ -316,10 +322,11 @@
 
 ### 9.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-CORE-01 (M0 TARGET).** For the moisture fixture require `24+1=25 st` and the exact metric result
-  above. For the ASP fixture require each of the four headline values ($17/st, $22/st, −$1/st, −$280,000 change).
-  Test each case once with a missing basis and require 2/2 refusals. For two DST occurrences, a late recovery
-  and a superseded approval, match 4/4 independently specified eligible cuts on repeated replay.
+- **GATE-CORE-01 (M0 exit TARGET, `WP-02 / BD-004`, `date moves`; `BD-005` pairs exact `KAT-AGG-04` money).**
+  For the moisture fixture require `24+1=25 st` and the exact metric result `21.77243376 t`. For the ASP fixture
+  require all four headline values ($17/st, $22/st, −$1/st, −$280,000 change). Test each case once with a missing
+  basis and require 2/2 `FQUARRY-REF-102` (exit 3) refusals. For two DST occurrences, a late recovery and a
+  superseded approval, match 4/4 independently specified eligible cuts on repeated replay (§45.3, ADJ-R1-2/3).
 - **KILL-CORE-1.** Any false compatibility, duplicate settlement amount or look-ahead disables the implicated
   crosswalk or adapter. Fall back to displaying typed native values and the last independently verified cut.
 - **OPEN-CORE-1.** Core and FA bridge owners, M1. Pin the unit/scale and rounding crosswalk at the bridge.
~~~

### R3-agy_2-05 — Clarify `GATE-FCST-02` scoring-time comparator refusal, fallback vs no-fallback omission branches, and `GATE-FCST-03/04`

Auditing R2's forecast baseline/omission integration (`R2-cod_3-04`) against §11.5–§11.7 and `P8` §45.3:

1. **Scoring-time comparator enforcement:** §11.4 enforces `FQUARRY-REF-221` (exit 6) when `--baseline` conflicts at `forecast register` intake, but neither §11.5 nor §11.7 states that offering an alternate comparator at `forecast score` / confirmation time also refuses `FQUARRY-REF-221` (exit 6). Bind both intake and scoring to `FQUARRY-REF-221` (exit 6).
2. **Omission fixture clarity (`+.10` and `−.30`):** §11.7 states `"omit a candidate forecast on a resolved opportunity... With equal-weight improvements +.10 and −.30, the complete mean is −.10 and the first result alone is +.10"` without clarifying that `−.30` is the **registered fallback's** score on the omitted opportunity (proving complete mean `−.10` vs spurious available-case `+.10`), whereas in the **no-fallback** branch the whole-cohort claim stays `Pending` (`FQUARRY-REF-223`, exit 4). State both branches explicitly.
3. **`P8` §45.3 alignment:** Explicitly label `GATE-FCST-02` as M1 `capability` (`WP-09 / BD-050`) and cross-reference §32.9's `monitor` rows `GATE-FCST-03` (`M0`, `WP-09 / BD-020`) and `GATE-FCST-04` (`M3`, `WP-25 / BD-046`) so §11.7 accounts for all four `GATE-FCST-*` entries in `P8` §45.3.

~~~diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -593,11 +593,12 @@
   mappings and transitive input availability are pinned at the same cut. Check that the intake witness binds
   the exact forecast commitment. Resolution cannot rewrite that cut.
 - **INV-FCST-2.** Keep omitted and failed submissions in assigned coverage. Forecast and baseline score the same
-  registered outcomes. For a whole-cohort claim, use only the prespecified fallback for candidate omissions
-  on resolved outcomes. Without that fallback, keep the whole-cohort claim pending and label available-case
-  scores descriptive. A selective-policy claim uses the predeclared selection rule, matching and coverage floor.
-  Apply the registered treatment for missing publisher outcomes. Report scheduled, submitted, resolved and
-  withheld/outage counts, raw and effective sample, and frozen weights.
+  registered outcomes, and any alternate comparator offered at intake or scoring time refuses `FQUARRY-REF-221`
+  (exit 6). For a whole-cohort claim, supply candidate omissions on resolved outcomes only via the prespecified
+  fallback; without that fallback, hold the whole-cohort claim `Pending` (`FQUARRY-REF-223`, exit 4) and label
+  available-case scores descriptive. A selective-policy claim uses the predeclared selection rule, matching and
+  coverage floor. Apply the registered treatment for missing publisher outcomes. Report scheduled, submitted,
+  resolved and withheld/outage counts, raw and effective sample, and frozen weights.
 - **INV-FCST-3.** **G-FCST-2** makes eligibility computed. No historical backfill, support transfer, score pooling
   across unrelated lanes or unregistered look can satisfy a prospective gate. A region/actor changes its
   calibration state only on its eligible record. Record each monitor's statistical assumptions and alarm budget.
@@ -640,12 +641,14 @@
   about 98% of first validations. An illustrative alternative boundary of .07 gives cutoffs ≤117/≤112 and
   pass probabilities .9611/.8986 at .05 and .0221/.0066 at .07. That sensitivity does not qualify a .05 ceiling
   claim. Record the registered design and operating characteristic (ADR-VERIFY-02, ADJ-X2-6). Measure detection
-  and sharpness separately. Try an alternate comparator and omit a candidate forecast on a resolved opportunity.
-  For an event that occurs, candidate .60 yields Brier improvement −.12 against the frozen .80 baseline and
-  +.33 against .30. Only the frozen comparator qualifies. With equal-weight improvements +.10 and −.30, the
-  complete mean is −.10 and the first result alone is +.10. An available-case score needs its own declared scope
-  and leaves the whole-cohort claim pending unless the registered fallback supplies the missing forecast.
-  Keep the lane descriptive if calibration fails. Verify this under WP-09 / BD-050 on the §45.3 capability row.
+  and sharpness separately. Mutate the comparator and omit a candidate forecast on a resolved opportunity: for an
+  event that occurs, candidate .60 yields Brier improvement −.12 against the frozen .80 baseline and +.33 against
+  .30 — offering .30 at intake or scoring must refuse `FQUARRY-REF-221` (exit 6). On two equal-weight resolved
+  opportunities where the submitted forecast improves +.10 and the registered fallback for the omitted second
+  opportunity scores −.30, require complete-cohort mean −.10 (refusing promotion on the +.10 available-case
+  subset), and in the no-fallback branch keep the whole-cohort claim `Pending` (`FQUARRY-REF-223`, exit 4).
+  Keep the lane descriptive if calibration fails. Claim this M1 `capability` stage under `WP-09 / BD-050` (§45.3;
+  separate from §32.9 `monitor` rows `GATE-FCST-03` M0 `WP-09 / BD-020` and `GATE-FCST-04` M3 `WP-25 / BD-046`).
 - **DERIVATION.** DOT sensitivity assumes equal monthly clusters, negligible intermonth dependence, `m` qualifying
   items per month and within-month loss ICC `ρ=.05`. Thus `n_eff(T)=T×m/[1+(m−1)ρ]`. At 25 to 50 items/month:
   204.55–260.87 effective observations by month 18 and 272.73–347.83 by month 24. The provisional sizing input
~~~

### R3-agy_2-06 — Type domain-separated `ExogenousDrawKey` with `KernelCtl` and align `GATE-LEDGER-01/02` exit semantics to `P8`

Auditing R2's paired-innovation integration (`R2-cod_3-06`) against §13.4, §13.7 and `P8` §45.1/§45.3:

1. **Typed key and domain separation:** `KernelCtl` currently exposes only a single `rng_namespace: RngNamespaceId`, leaving the five-tuple exogenous innovation key `(realization, process, entity, scenario_opportunity, draw_slot)` and its separation from policy randomness prose-only. Add `RngNamespaceKind` (`Exogenous`, `Policy`), `ExogenousDrawKey`, and `rng_kind: RngNamespaceKind` on `KernelCtl`, forbidding `AggTime::sequence` or call order from entering exogenous draw keys.
2. **Exit-stage semantics for missing target runs (`P8` §45.1 & §45.3):** `GATE-LEDGER-02` is an **M1 `exit`** (`WP-17 / BD-041`, `date moves (KILL-LEDGER-1)`), and `P8` §45.1 explicitly puts `GATE-LEDGER-01/02` in the safety/integrity list that never closes a milestone on fallback. Saying only `"Missing target runs stay pending"` risks misreading `Pending` as allowing M1 exit on a single OS target; clarify that missing target runs stay `Pending` and keep the M1 exit open (`date moves`), and add explicit `exit` (`date moves`) tags to `GATE-LEDGER-01` (`WP-03 / BD-008`, `WP-15 / BD-035`) and `GATE-AUTH-04` (`WP-03 / BD-009`, `narrow:` fallback).

~~~diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -880,10 +880,15 @@
     input_cut: EvidenceCutId, build: BuildDigest, class: DeterminismClass,
     target: RuntimeTarget, disposition: ReplayDisposition, output: Option<CasRef>,
 }
+enum RngNamespaceKind { Exogenous, Policy } // domain-separated; never shares counters
+struct ExogenousDrawKey {
+    realization: RealizationId, process: ProcessId, entity: EntityId,
+    opportunity: ScenarioOpportunityId, slot: DrawSlotIndex,
+}
 struct KernelCtl { // fquarry-core::kernelctl
     determinism: DeterminismClass, time: AggTime, calendar: SiteCalendarId,
-    rng_namespace: RngNamespaceId, budget: ComputeBudget, tie_break: TieBreakPolicy,
-    max_threads: u16,
+    rng_namespace: RngNamespaceId, rng_kind: RngNamespaceKind, budget: ComputeBudget,
+    tie_break: TieBreakPolicy, max_threads: u16,
 }
 ```
 
@@ -910,10 +915,11 @@
 | `DeterministicPerIsa` | Same output within admitted target/build/thread policy. Scoped solver replay |
 | `ThreadVariant` | Exploration only. No certification or confirmation |
 
-Key shared exogenous innovations by the sealed realization, registered process, entity, stable scenario
-opportunity and draw slot. For example, a scheduled demand slot has a scenario-defined ID independent of
-policy actions, scheduler sequence and call order. Response laws may react to the arm's state while the
-shared innovation stays fixed. Policy randomness has its own namespace (§32, INV-GYM-2). Pin the RNG revision,
+Key shared exogenous innovations by `ExogenousDrawKey` under `RngNamespaceKind::Exogenous` (never by
+`AggTime::sequence` or call order). For example, a scheduled demand slot has a scenario-defined
+`ScenarioOpportunityId` independent of policy actions and scheduler sequence. Response laws may react to the
+arm's state while the shared innovation stays fixed. Policy randomness uses `RngNamespaceKind::Policy`
+(§32, INV-GYM-2). Pin the RNG revision,
 key/counter mapping, fixed reductions and tie-breakers for replay. Reject nonfinite inputs for affected
 kernels. Store authorized outputs where a weaker class cannot reproduce a portable digest. Independently check
 feasibility and error bounds before exposing a certified decision that uses a solver.
@@ -955,7 +961,8 @@
 
 ### 13.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-LEDGER-01 (M0 standalone fixture, M1 deployed trace TARGET).** In the M0 ledger fixture (WP-03, BD-008)
+- **GATE-LEDGER-01 (M0 exit `WP-03 / BD-008`, M1 exit `WP-15 / BD-035`; `date moves`, TARGET).** In the M0
+  ledger fixture (`WP-03 / BD-008`)
   reserve and fulfill the same synthetic 60 st. Require a single 60-st custody decrement, zero unclosed reservations
   and zero duplicate debit. Require 6/6 expected dispositions for the normal path, pre-publication interruption, lost
   acknowledgment, exact retry, changed payload and a new occurrence for the same transition. Reserve and fulfill are
@@ -963,15 +970,16 @@
   tally and market paths (WP-15, BD-035; WP-17 composes it into GATE-GYM-01). INT-AS-001 has its own M0 native intake
   and M1 wedge stages, including the ordinary `Cx` route, root-last durable retry and native timeout/reap evidence at
   the applicable scope (§35, §45.3, ADJ-X1-3, ADJ-X8-1, ADJ-R1-2).
-- **GATE-LEDGER-02 (M1 TARGET).** M0 builds independent roster and time/terminal witness controls under
-  GATE-AUTH-04 (WP-03, BD-009). For this M1 stage (WP-17, BD-041), retain the independent roster and signed
-  terminal expectation. Require 1/1 valid control and 4/4 detections for a truncated range, pre-capture omission,
-  valid bytes with the wrong purpose and a divergent checkpoint. Require `portable_matches / portable_fixtures = 1`
+- **GATE-LEDGER-02 (M1 exit TARGET, `WP-17 / BD-041`; `date moves`).** M0 builds independent roster and
+  time/terminal witness controls under M0 exit `GATE-AUTH-04` (`WP-03 / BD-009`; `narrow:` local replay and
+  historical lane). For this M1 exit stage (`WP-17 / BD-041`), retain the independent roster and signed terminal
+  expectation. Require 1/1 valid control and 4/4 detections for a truncated range, pre-capture omission, valid
+  bytes with the wrong purpose and a divergent checkpoint. Require `portable_matches / portable_fixtures = 1`
   across macOS arm64 and Linux x86-64 on a nonempty registry. In a synthetic paired fixture insert an unrelated
-  policy event before the same demand and weather opportunities. Require identical shared keys and innovation
-  bytes across traces, and a different key for the changed-opportunity control. Keep secret keys and draws
-  within authorized replay scope. Missing target runs stay pending. Truth custody also requires GATE-SEAL-01
-  with positive replay and denied-read evidence.
+  policy event before the same demand and weather opportunities: require identical `ExogenousDrawKey` and
+  innovation bytes across traces, and a different key for the changed-opportunity control. Keep secret keys and
+  draws within authorized replay scope. Missing target runs stay `Pending` and leave the M1 exit open (`date
+  moves` per §45.1/§45.3). Truth custody also requires `GATE-SEAL-01` with positive replay and denied-read evidence.
 - **KILL-LEDGER-1.** Any duplicate business effect, published corrupted artifact or verified incomplete
   witness halts that lane's promotion. Fall back to read-only audit at the last independently verified head or
   a fresh synthetic discovery branch. Preserve the incident and requalify before re-enabling mutations.
~~~

### R3-agy_2-07 — Add a concise one-sentence `*Why:*` rationale to all 18 `P2` ADRs lacking an explicit rationale

Audit of all 21 ADRs in `P2.md` against `PLAN_SPINE.md` §S6 and the Round 3 ADR-rationale check:

| ADR | Section | Rationale status before R3 | Action |
|---|---|---|---|
| `ADR-CLAIM-01` | §8.3 | Present ("Separating them prevents the same numerical value from silently acquiring a different operational meaning") | Keep |
| `ADR-CLAIM-02` | §8.3 | Missing explicit Why (states origin/adoption and weakest-input rules without explaining silent authority laundering) | Add 1-sentence `*Why:*` |
| `ADR-CLAIM-03` | §8.3 | Missing explicit Why (omits downward belief bias from treating unsearched/insensitive omissions as zeros) | Add 1-sentence `*Why:*` |
| `ADR-CLAIM-04` | §8.3 | Partial ("exposes what can change the choice"; omits capital overcommitment under hidden model risk) | Add 1-sentence `*Why:*` |
| `ADR-CORE-01` | §9.3 | Missing explicit Why (omits silent tonnage/ASP/gradation corruption across wet/dry, short/metric, sieve series) | Add 1-sentence `*Why:*` |
| `ADR-CORE-02` | §9.3 | Missing explicit Why (omits float drift, premature rounding and netted-freight margin distortion) | Add 1-sentence `*Why:*` |
| `ADR-CORE-03` | §9.3 | Present ("A later rediscovery can improve a retrospective report without retroactively changing a prospective snapshot") | Keep |
| `ADR-GEO-01` | §10.3 | Missing explicit Why (omits permit/portable-episode/gate mixing across colocated entities and stale boundaries) | Add 1-sentence `*Why:*` |
| `ADR-GEO-02` | §10.3 | Missing explicit Why (omits isolating main's crate budget and deterministic replay from PROJ/GDAL/PDAL drift) | Add 1-sentence `*Why:*` |
| `ADR-GEO-03` | §10.3 | Missing explicit Why (omits why shortest path or gross weight still violates axle limits, DOT approval or windows) | Add 1-sentence `*Why:*` |
| `ADR-FCST-01` | §11.3 | Missing explicit Why (omits post-outcome selection of opportunities, baselines or cutoffs flipping skill positive) | Add 1-sentence `*Why:*` |
| `ADR-FCST-02` | §11.3 | Missing explicit Why (omits host clocks, swapped input manifests or cherry-picked revised prints fabricating foresight) | Add 1-sentence `*Why:*` |
| `ADR-FCST-03` | §11.3 | Missing explicit Why (omits unbudgeted looks, post-hoc metrics and ignored clustering inflating false promotions) | Add 1-sentence `*Why:*` |
| `ADR-FCST-04` | §11.3 | Missing explicit Why (omits hidden failure from overwritten history and bypassing prospective qualification) | Add 1-sentence `*Why:*` |
| `ADR-SURF-01` | §12.3 | Present ("each demand a different next action. Clients consume the code and retry class, never parse display text.") | Keep |
| `ADR-SURF-02` | §12.3 | Missing explicit Why (omits misreading a Sim commit as compliance, reserve or live authority via settable flags) | Add 1-sentence `*Why:*` |
| `ADR-SURF-03` | §12.3 | Missing explicit Why (omits existence leakage from inconsistent error shapes and stranding agents without recovery) | Add 1-sentence `*Why:*` |
| `ADR-LEDGER-01` | §13.3 | Missing explicit Why (omits torn writes, split writers and request-key retries double-debiting coupled state) | Add 1-sentence `*Why:*` |
| `ADR-LEDGER-02` | §13.3 | Missing explicit Why (omits valid-byte replay under wrong purpose, stale cutoff or stripped licence/confidentiality) | Add 1-sentence `*Why:*` |
| `ADR-LEDGER-03` | §13.3 | Missing explicit Why (omits reporter-supplied segments passing hash integrity while hiding pre-capture omissions) | Add 1-sentence `*Why:*` |
| `ADR-LEDGER-04` | §13.3 | Missing explicit Why (omits host I/O, thread drift and readable seeds breaking counterfactual replay and seal custody) | Add 1-sentence `*Why:*` |

~~~diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -34,14 +34,17 @@
   A signed agent assertion remains an assertion. An independent measurement or registered reconciliation can
   create a new claim with its own parents and class. A transformation cannot improve the weakest material input
   or its card. Every claimed calibration belongs to an exact resolution contract with its own record (§11).
+  *Why:* otherwise an agent assertion or cached transform could silently launder itself into measured authority.
 - **ADR-CLAIM-03. Publish negative evidence with effort and applicability.** A missing source in a partial DOT
   collection gives no negative update. A dated sensitive search can narrow an inference inside its sampled
   extent and sensitivity. Carry the expiry and fail closed when sensitivity, effort or scope cannot be proved
-  (E700–E701, ADJ-X6-5).
+  (E700–E701, ADJ-X6-5). *Why:* treating an unsearched or insensitive omission as a zero biases supply and
+  compliance beliefs downward.
 - **ADR-CLAIM-04. Require one UU term before a claim enters a decision.** A residual model, a registered
   reference-class contamination bound or a probability-free flip margin exposes what can change the choice.
   An unpriced unknown can justify deferral or a named measurement. Prior-free regret remains available when EVSI
-  is indeterminate (E118, E148–E150, ADJ-X3-2).
+  is indeterminate (E118, E148–E150, ADJ-X3-2). *Why:* point estimates without an explicit unknown term hide
+  model risk and overcommit capital when one check would reverse the decision.
 
 ### 8.4 Types and interfaces
 
@@ -205,10 +208,12 @@
 - **ADR-CORE-01. Make quantity basis part of its type.** Every mass, rate and price names the counted flow and
   its measurement basis. Store conversion cards, method editions and expiry with the evidence. Preserve sieve
   aperture and standard instead of comparing a screen designation, a lab sieve name and a mesh count as strings.
+  *Why:* wet/dry mass, short/metric tons and mismatched sieve series silently corrupt tonnage, ASP and gradation.
 - **ADR-CORE-02. Keep posted money exact and cost attribution explicit.** Accept money as checked `i128` minor
   units under a registered FA unit and scale. Unit rates and allocations use checked ratios before settlement,
   with one specified rounding and reconciled residual at the posting boundary. Freight billing, carrier cost and
-  product revenue take separate legs. FA's receipt governs posted money (§25, §39, ADJ-P-5).
+  product revenue take separate legs. FA's receipt governs posted money (§25, §39, ADJ-P-5). *Why:* float drift,
+  early rounding and netted freight break cent-exact reconciliation and distort unit margins.
 - **ADR-CORE-03. Replay the effective state and the information cut separately.** Validity answers what applies
   at the queried event. First availability bounds what could have been known. Recorded time preserves what was
   actually in a named ledger head. A later rediscovery can improve a retrospective report without retroactively
@@ -357,16 +362,19 @@
 - **ADR-GEO-01. Bind support to a versioned compiled geography.** A lot, pile, extraction footprint, fixed
   plant, portable operating episode, permit, owner, truck gate, lane and demand cell get typed references
   even when colocated. County/metro membership is dated and purpose-specific. A changed gate, footprint or
-  boundary triggers a new artifact and stale-basis detection for dependent claims (ADJ-X6-1/2, IW-06).
+  boundary triggers a new artifact and stale-basis detection for dependent claims (ADJ-X6-1/2, IW-06). *Why:*
+  conflating colocated entities or stale boundaries mixes distinct permits, portable episodes and access gates.
 - **ADR-GEO-02. Compile outside the kernel and verify by intended use.** Preserve horizontal and vertical
   reference systems, transform, grid and tool digests in protected producer provenance. Main sees bounded
   metric quantities, topological IDs and certificates. M0–M1 exercises the external oracle producer.
-  A qualified use can later unlock `fquarry-geo` in ingest (ADJ-P-1, ADJ-X1-7).
+  A qualified use can later unlock `fquarry-geo` in ingest (ADJ-P-1, ADJ-X1-7). *Why:* keeping raw GIS out of
+  main protects crate scope and deterministic replay from PROJ/GDAL/PDAL drift while verifying intended use.
 - **ADR-GEO-03. Keep gate and lane certification separate from distance.** Store snap tolerance, candidate
   ambiguity, direction, grade/turn constraints, posted restrictions and effective permit scope. State legal
   payload is a dated predicate over axle groups, spacing, postings, vehicle and route. Check product, source
   approval and schedule on their own dimensions. Consume §20's table-parity and exception evidence, with FHWA
-  values rounded to the nearest 500 lb and exact ties down (ADJ-R1-1). No gross weight grants clearance.
+  values rounded to the nearest 500 lb and exact ties down (ADJ-R1-1). No gross weight grants clearance. *Why:*
+  a physically shorter lane or gross-weight check can still violate axle limits, DOT approval or service windows.
 
 ### 10.4 Types and interfaces
 
@@ -504,21 +512,25 @@
   Freeze the exact scoring baseline in the opportunity design. Register one canonical forecast per
   author/opportunity with that baseline and evidence cut. Strict foresight requires intake before period start.
   A registered nowcast can use available within-period information under a separate segment (ADJ-X8-3, C095).
+  *Why:* choosing opportunities, baselines or cutoffs after observing outcomes flips negative skill positive.
 - **ADR-FCST-02. Require independent dual time bounds and immutable resolution.** Verify the intake witness
   against the canonical forecast commitment and an independently provisioned trust root. Its upper time bound
   must strictly precede the fixed deadline and the earliest eligible disclosure's defensible lower bound.
   Archive resolving bytes and independently witnessed publication evidence. A later first-seen fetch alone
   supplies no lower bound on publication. Preserve linked revisions and score them on their own predeclared
-  targets (INV-P4, ADJ-X6-1, ADJ-X8-3, C095, C125–C126).
+  targets (INV-P4, ADJ-X6-1, ADJ-X8-3, C095, C125–C126). *Why:* host clocks, swapped input bytes or picking a
+  revised print after release can fabricate foresight without genuine pre-disclosure skill.
 - **ADR-FCST-03. Choose the score and analysis rule with the estimand.** Freeze the baseline slate and comparator
   selection on discovery history, loss scales, weights, tail, required margin, block unit, spending and
   power before confirmation. Label reconstructed history `HindcastOnly`. A signed monitor reports its observed
   resolution history. A separate prespecified fixed-sample test or a validated sequential rule governs any
-  claim of superiority (ADJ-P-6/7).
+  claim of superiority (ADJ-P-6/7). *Why:* unbudgeted looks, post-hoc metrics or ignored clustering inflate
+  false promotions far above the nominal error ceiling.
 - **ADR-FCST-04. Treat surprise as evidence for an investigation.** Persist the alarm, raw and corrected forecast
   segments, the suspected unsupported regime and the observation that could distinguish it. Keep affected
   forecasts visible. A verified correction starts a new version with its own prospective record. Alarm, improved
   coverage or revised weights confer no new mandate and leave gym stresses in force until separately qualified.
+  *Why:* overwriting alarmed history hides failure and turning a diagnostic fix into mandate skips qualification.
 
 ### 11.4 Types and interfaces
 
@@ -700,11 +712,13 @@
 - **ADR-SURF-02. Emit no-claim flags through a false-only codec.** Use the `NoClaimFlags` type on every
   normal and refused envelope across CLI, service and admitted MCP projection. Enforce the same
   scope in human text, machine fields, rendered artifacts and diagnostics. A proof of a modeled action can
-  say `CommittedSim` while every external-assurance flag remains false (INV-P3, INV-P6, ADJ-P-10).
+  say `CommittedSim` while every external-assurance flag remains false (INV-P3, INV-P6, ADJ-P-10). *Why:*
+  settable booleans or loose prose let callers misread a Sim commit as compliance, reserve or live authority.
 - **ADR-SURF-03. Validate replies against current world and visibility.** Return only authorized evidence,
   receipts and next actions. Unknown, private and unavailable data use consistent projections. Repair hints
   cannot grant privileges or disclose suppressed facts. A blocked operation always has an inspectable next
   safe read or a reason to seek the named human decision through the authorized workflow (ADJ-X8, ADJ-P-8).
+  *Why:* inconsistent error shapes or unvetted hints leak hidden existence while stranding agents without recovery.
 
 ### 12.4 Types and interfaces
 
@@ -839,20 +853,24 @@
   Fence competing epochs and compare the expected parent. Consume coupled quantity, capacity and obligation
   changes atomically in the same Sim company cell. Protect retries by occurrence and domain effect key.
   Where a send is ambiguous, recover the recorded disposition before another effect (ADJ-X1-3/4, ADJ-X8-1).
+  *Why:* torn writes, split writers or request-key retries double-debit custody or publish partial coupled state.
 - **ADR-LEDGER-02. Bind content to schema, scope and applicable time.** A BLAKE3 CAS reference identifies
   versioned canonical bytes. Promotion checks the purpose, size, schema, evidence cutoff, expected parent,
   producer and source access. Record raw-source digest and algorithm where permitted. A no-copy source keeps
   its locator and allowed metadata. Licenses and confidentiality propagate across derivation (ADJ-X1-4,
-  ADJ-X2-5, ADJ-P-8/9). A read index cannot invent authority or a more recent cutoff.
+  ADJ-X2-5, ADJ-P-8/9). A read index cannot invent authority or a more recent cutoff. *Why:* digest equality
+  alone cannot stop valid bytes from being replayed under the wrong purpose, stale cut or stripped licence.
 - **ADR-LEDGER-03. Check journal coverage against an independent roster.** The verifier
   takes an expected head, sequence range, signer/key lineage, time bounds and expected roster/terminal
   dispositions from independent inputs. A complete return for the supplied segment is scoped as integrity.
   Coverage includes events omitted before capture and reconciles the roster against the observed journal
-  (ADJ-X8-3/5). A retrospective recovery keeps its real availability.
+  (ADJ-X8-3/5). A retrospective recovery keeps its real availability. *Why:* checking only a reporter-supplied
+  segment passes hash integrity even when inconvenient events were truncated or omitted before capture.
 - **ADR-LEDGER-04. Separate replay guarantees by determinism and custody.** Pin schemas, build, platform,
   budgets, calendar and reduction order. Pure kernels take `KernelCtl` and typed inputs. Only runtime owns
   `Cx`. Content stores, scheduling, timing and the supervisor remain outside mathematical kernels. The OS
   sealer retains secret seeds and reconstructs privileged worlds only under authorized custody (INV-P1, INV-P5).
+  *Why:* host I/O, thread drift or agent-readable seeds break counterfactual replay and expose sealed truth.
 
 ### 13.4 Types and interfaces
 
~~~

## Rulings challenged

None. All adjudicated rulings (`ADJ-X1..X8`, `ADJ-P-1..12`, `ADJ-R1-1..3`) are upheld; `R3-agy_2-01` through `R3-agy_2-07` enforce `ADJ-R1-1`, `ADJ-R1-2`, `ADJ-R1-3`, `ADJ-X8-3` and `ADR-VERIFY-02`.

## Checked and fine

Independently recomputed every numeric value in `P2.md` with `python3 -I` (and executed `b7_agency_refuters.py`, `rc=0`): §8.4 `C117`/`C118` break-even `$8,000 / $20,000 = 0.40` (`+$12,000` vs `−$8,000`); §8.7 counted populations (`25 + 25 = 50 st`, `25 + 23 = 48 st`, double-count `73 st`); §9.1/§9.4 moisture & metric (`25 × 0.96 = 24 dry st`, `1 st` water, dry-basis `d = 1/24`, `24 × 0.90718474 = 21.77243376 t`) and `C111` ASP/contribution (`$17/st → $22/st`, matched `−$1/st`, `$440,000 → $160,000`, `−$280,000` change); §10.3 FHWA Bridge Formula rounding (`42,750 → 42,500 lb` tie down, `55,333⅓ → 55,500 lb` round up) and §10.4 OD margins (`[[40,10],[10,40]]` vs `[[10,40],[40,10]]`, `30 st` difference); §11.4 Brier vintage polarity (`−.56` vs `+.24`), `1 − 0.95^14 = 51.23%`, and telescoping `α_i = 0.05/[i(i+1)]`; §11.7 `GATE-FCST-02` exact `Bin(2000, p)` cutoffs and pass rates (`≤80/≤76` at `.05`: `.9950/.9820` at `.030`, `.8974/.7876` at `.035`, `.0201/.0063` at `.05`; `≤117/≤112` at `.07`: `.9611/.8986` at `.05`, `.0221/.0066` at `.07`), comparator mutations (`−.12` vs `+.33`), omission means (`−.10` vs `+.10`), DOT `n_eff` (`204.55–260.87` at 18m, `272.73–347.83` at 24m, `ceil(46.61) = 47` items/mo for `341 = 155 × 2.2`), and USGS `n_eff` (`152/(1+37×0.30) × 0.70/1.30 = 6.76/yr`); §12.6 exact integer bounds (`float(2^53) == float(2^53+1)` at `9007199254740993`, `i128::MIN`, `u128::MAX`); and §13.1 `5! = 120` reducer permutations. All `44` `E###` anchors resolve cleanly in `MOR_CASE.md` (`0` missing, `0` corrected/disproved mismatches), all `18` `C###` anchors are `VERIFIED` in `MOR_CLAIMS.jsonl`, `franken_mining/crates/fmine-ledger/src/verify.rs:31@f3134cb2` matches §12.1 verbatim, `P2.md` has `0` lines `> 118` columns, and Round 1/2 settled decisions were not re-proposed.
