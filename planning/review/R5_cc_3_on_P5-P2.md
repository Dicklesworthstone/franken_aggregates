# R5 review — cc_3 on P5 (§§32–34) and P2 (§§8–13)

Reviewer: cc_3 (Claude). Round 5. Method: MO-PLAN-REVIEW plus MO-R5-NOTE (E1 integration, applied seams, §45.3 /
§47 register, steady state). Part text judged, not the integrators' reports. Scratch and recomputation scripts:
`/Volumes/SANDISK_SSD/tmp/franken_aggregates_review/cc_3/` (`p5_checks.py`, `p2_checks.py`).

Steady-state verdict. Both parts implement their E1 rulings concretely: typed contracts, invariants, refusals with
exits, gates with milestones, known answers with exact arithmetic and *Why:* lines. Every recomputed number
reproduces (see "Checked and fine"). The defects that remain are narrow. One is a real security hole in the hiding
commitment contract: the published context digest carries the payload's byte length. The others are seams. Two
§45.3 fallbacks in the home text of P5 §33.9 were missed by the seam pass. Three stage/bead edges in P8 are missing.
One delivered-capability claim has no gate behind it. P2 is otherwise converged. P5 is converged except for
-01 and -02.

## 1. Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R5-cc_3-01 | P2:§13.4, P5:§32.4/§32.9, P8:§45.3/§47 | correctness | major | Public commitment context hashes the byte length, so unequal-length worlds are distinguishable; publish a menu-invariant context only, and test it |
| R5-cc_3-02 | P5:§33.9 | seam | major | GATE-AUTH-05 and GATE-AUTH-06 home fallbacks are broader than §45.3 and P3C (narrowing on failures that move the date); `audit_fallbacks.py` cannot see mixed-row drift |
| R5-cc_3-03 | P5:§32.9, P8:§45.3/§46.2/§47 | seam | minor | No stage produces the GATE-GYM-03 receipt that GATE-GYM-08 M4 requires on the inference route; PX-AGG-24 trials (BD-038) and the signed trace (BD-041) lack an edge to the commitment bead BD-060 |
| R5-cc_3-04 | P5:§32.9, P8:§45.3 | value | minor | §45.2 promises an M2 "FA-1 week through a storm" yet the season's Weather episode waits for M3 although its storm witness (GATE-WASH-02, KA-AGG-20) is M2 |
| R5-cc_3-05 | P2:§13.7, P8:§47 | seam | minor | Cockpit v0 (BD-063) measures restore and storage objectives without depending on the restore/checkpoint bead BD-059; the GATE-LEDGER-03 M1 exit cites a "measured field workload" that does not exist at M1 |
| R5-cc_3-06 | P5:§§32.9, 34.8; P2:§13.7 | implementability | minor | E1 gate rows omit WP/BD on their defining lines (GATE-SEAL-02, GATE-GYM-07/08/09, GATE-SURF-03, GATE-LEDGER-03) |
| R5-cc_3-07 | P5:§§32.4–32.5 | seam | minor | Season and research receipts declare an `EvaluationDesign` with no `EvaluationEvidence` (INV-STUDY-2); KA-AGG-28 cited to P3B §21.5 instead of §18.8/§21.8; undefined `ConfirmationReceiptRef` |

## 2. Changes

### R5-cc_3-01 — The published commitment context must not carry truth-dependent length (major, correctness)

**Analysis.** ADJ-E1-40 requires domain-separated randomized commitments so that a candidate cannot compute the
public value for each world on an enumerable menu and match it. P2 §13.4 defines the published object as

```
context: CommitmentContextDigest,   // domain separator, schema, purpose, run context, byte length, framing
```

The struct's own comment says it is "the published value only". This context digest is a deterministic, unsalted
hash of low-entropy fields, and one of those fields is the canonical byte length. If two worlds on the public menu
serialize to different lengths, the attacker computes the context digest for each candidate length and identifies
the drawn world. That is exactly the PX-AGG-24 dictionary attack, carried through a side field instead of the value.
The randomizer protects `value` and does nothing for `context`. Three texts disagree about this field:

- P2 prose: "Keep the randomizer, body length if sensitive, and raw digest within authorized custody."
- P5 §32.4: "Keep the byte length and context fields that depend on truth under the release policy."
- The P2 struct publishes the length inside `context`.

An implementer codes the struct. The GATE-SEAL-02 fixture (P5 §32.9) uses "two canonical synthetic worlds with an
identical policy view and distinct hidden payloads". It does not require the two lengths to differ, so the gate can
pass while this channel stays open. Real held worlds (a pass/fail lot, a bias sign, a capacity case) serialize to
different lengths whenever a field is optional or variable-width.

The fix makes a general rule out of the special case. The public context may contain only fields that are identical
for every world in the published menu. The exact length and any truth-dependent context enter only the hashed
preimage. G-COMMITMENT-1 recomputes the public context across the menu and refuses publication on any difference.
Padding to a registered length class is needed only where another public surface reveals size, such as a transcript.

Two small seams sit in the same lines and are fixed with it:

- `CasPublication::ProtectedCommitment(WorldCommitment)` makes a ledger type (M0) depend on a gym type (§32.4, M1),
  a back-edge against spine §S9. It should hold the §13.4 `PublicHidingCommitment`, which `WorldCommitment`
  already wraps.
- P5 cites "§13.4's `SealedOpening`", a type defined nowhere. P2 calls it the sealer-owned opening record.

*Why it matters:* GATE-SEAL-02 is a non-waivable M1 exit (§45.1). As written, its contract and its fixture both
admit a leak that ADJ-E1-40 exists to prevent.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -1363,9 +1363,10 @@
 ```rust
 enum CasPublication {
-    PublicDigest(PublicArtifactDigest), ScopedHandle(ScopedObjectHandle), ProtectedCommitment(WorldCommitment),
+    PublicDigest(PublicArtifactDigest), ScopedHandle(ScopedObjectHandle),
+    ProtectedCommitment(PublicHidingCommitment), // §32.4's WorldCommitment adds the gym purpose label
 }
 struct PublicHidingCommitment {         // the published value only; randomizer and opening stay in sealer custody
     scheme: CommitmentSchemeId,         // pinned algorithm, hiding and binding argument, randomizer size
-    context: CommitmentContextDigest,   // domain separator, schema, purpose, run context, byte length, framing
-    value: CommitmentValue,
+    context: CommitmentContextDigest,   // menu-invariant fields only: domain separator, schema, purpose, run, framing
+    value: CommitmentValue,             // preimage adds exact byte length, truth-dependent context and randomizer
 }
 ```
@@ -1379,9 +1380,13 @@
 The registered scheme binds a domain separator, schema, purpose, run context, byte length and canonical body
-with unambiguous framing. Pin the algorithm and its hiding and binding argument, including the randomizer
-size and secret lifetime. Keep the randomizer, body length if sensitive, and raw digest within authorized
-custody. Verify an opening against the exact committed context and an authorized opening receipt. Only
-authorized disclosure includes the required opening bytes. GATE-SEAL-02 exercises PX-AGG-24 and rejects
-wrong randomizer, context, body and cross-run replay. The finite control is a regression witness.
+with unambiguous framing. The public `context` digest covers only fields that are identical for every world in
+the published menu. The exact byte length and any truth-dependent context enter only the hashed preimage. Where
+another public surface reveals size, pad the canonical body to a registered length class and refuse publication
+above it. Pin the algorithm and its hiding and binding argument, including the randomizer size and secret
+lifetime. Keep the randomizer, exact body length and raw digest within authorized custody. Verify an opening
+against the exact committed context and an authorized opening receipt. Only authorized disclosure includes the
+required opening bytes. GATE-SEAL-02 exercises PX-AGG-24, including two menu worlds of unequal canonical length,
+and rejects wrong randomizer, context, body and cross-run replay. The finite control is a regression witness.
@@ -1451,3 +1456,4 @@
 - **INV-LEDGER-5.** **G-COMMITMENT-1** keeps protected CAS identities private and enforces purpose-bound,
   authorized openings. Read metadata remains subject to the same scope check.
+  It recomputes the public context for every world in the published menu and refuses publication on any difference.
```

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -337,5 +337,7 @@
-Construct commitments in the sealer with §13.4's `SealedOpening` and an admitted versioned scheme. The proposed
-SHA-256 scheme uses a fresh independent 256-bit OS-CSPRNG randomizer. Hash a length-delimited encoding of domain
-tag, scheme, purpose, schema, context, byte length, randomizer and canonical artifact bytes. Keep the byte length and
-context fields that depend on truth under the release policy. The admission evidence states the binding assumption
-(hash collision resistance) and the hiding argument under the hash-as-random-oracle model with a secret independent
+Construct commitments in the sealer with §13.4's sealer-owned opening record and an admitted versioned scheme. The
+proposed SHA-256 scheme uses a fresh independent 256-bit OS-CSPRNG randomizer. Hash a length-delimited encoding of
+domain tag, scheme, purpose, schema, public context, exact byte length, truth-dependent context, randomizer and
+canonical artifact bytes. Publish only the menu-invariant context digest of §13.4. The exact length and every
+truth-dependent field stay inside the preimage under the release policy. The admission evidence states the
+binding assumption (hash collision resistance) and the hiding argument under the hash-as-random-oracle model with
+a secret independent
 randomizer. A signature authenticates the commitment and scope. Recompute from canonical bytes under the original
@@ -653,3 +655,6 @@
 **Hiding commitments (GATE-SEAL-02, M1).** PX-AGG-24 uses two canonical synthetic worlds with an identical policy
 view and distinct hidden payloads. The deliberately unsalted negative control distinguishes both cases (2/2).
+A second pair differs only by one byte of canonical length. A control that hashes the length into the public context
+distinguishes it (2/2). The proposed protocol publishes identical public contexts and fixed-size values for both
+pairs, and G-COMMITMENT-1 refuses a menu whose recomputed public contexts differ.
 The proposed protocol exports zero internal digests and zero randomizers across the public snapshot, CAS links,
@@ -716 +721 @@
-| PX-AGG-24 | Enumerable hidden worlds remain opaque. A deliberately unsalted control is distinguishable. |
+| PX-AGG-24 | Enumerable worlds, incl. unequal lengths, stay opaque. Unsalted or length-bearing controls are caught. |
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -163 +163 @@
-| M1 | GATE-SEAL-02 | domain-separated randomized commitments for hidden truth, assignments and sensitive transcripts; PX-AGG-24 dictionary attack; protected CAS projections consumed by §13.4; authorized openings on Linux and macOS | exit | WP-16 | BD-060 | date moves (KILL-GYM-SEAL) |
+| M1 | GATE-SEAL-02 | domain-separated randomized commitments for hidden truth, assignments and sensitive transcripts; PX-AGG-24 dictionary attack incl. the unequal-length pair (menu-invariant public context); protected CAS projections consumed by §13.4; authorized openings on Linux and macOS | exit | WP-16 | BD-060 | date moves (KILL-GYM-SEAL) |
@@ -417 +417 @@
-| BD-060 | Hiding commitments and authorized openings | BD-012, BD-023, BD-036 | GATE-SEAL-02: domain-separated randomized commitments, the PX-AGG-24 dictionary attack refused, protected CAS projections and authorized openings on Linux and macOS |
+| BD-060 | Hiding commitments and authorized openings | BD-012, BD-023, BD-036 | GATE-SEAL-02: domain-separated randomized commitments, the PX-AGG-24 dictionary attack refused incl. the unequal-length pair, protected CAS projections and authorized openings on Linux and macOS |
```

### R5-cc_3-02 — P5 §33.9 must restate the §45.3 mixed fallbacks for GATE-AUTH-05 and GATE-AUTH-06 (major, seam)

**Analysis.** P5 §33.9 is the home of both gates (its PART-REGISTERS define them). Its text is older than the
register:

| Gate | P5 §33.9 (home) | P8 §45.3 and P3C §§24.8, 27.8 |
|---|---|---|
| GATE-AUTH-05 M2 exit | "a write or visibility breach moves the date. Other failures narrow under KILL-FIELD-1 to independently verified fixtures/Replay" | "date moves on isolation or mandatory fixture failure; narrow: independently proved fixtures/Replay after a connector-only shortfall" |
| GATE-AUTH-06 M4 exit | Failure cell: "narrow: desk tier" (unconditional) | "date moves on authority, integrity or reconciliation breach; narrow: independently verified desk tier on a company-only coverage shortfall" |

SEAMS_OPEN rows R3_cod_4-03 (lines 43 and 45) fixed this drift in P3C, but the gates' own home in P5 was never
listed, so the I5 seam pass did not touch it. `audit_fallbacks.py` reports a home `narrow:` only when every §45.3 row
is a pure `date moves`. Mixed rows pass however their triggers differ, so the lint cannot catch this.

The drift matters in practice. §47 builds bead bodies from "the matching stage row with adjacent acceptance prose".
BD-045 and BD-047 would therefore carry two contradictory failure rules. P5's version narrows a failed
coverage/correction fixture to "independently verified fixtures", which is incoherent when the fixture is what
failed. Under §45.1 that failure is the named safety failure of a mixed row. *Why:* the stage register governs
(ADJ-R1-2), and the home text should say the same thing so that an implementing agent cannot pick the permissive
version.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -1382,8 +1382,12 @@
 | GATE-AUTH-05 | M2 exit, WP-22/BD-045 | 0/20 outbound effects, 1,000 paired reads. | Mixed, see below. |
 | GATE-AUTH-05 | M2–M3 capability, WP-26/BD-046 | Tenant-gated MVC-2 physical-claim controls. | KILL-FIELD-1 |
-| GATE-AUTH-06 | M4 exit, WP-27/BD-047 | Closed outcomes, unique effects, zero unexplained USD. | narrow: desk tier |
+| GATE-AUTH-06 | M4 exit, WP-27/BD-047 | Closed outcomes, unique effects, zero unexplained USD. | Mixed, see below. |
 
-For the M2 GATE-AUTH-05 exit, a write or visibility breach moves the date. Other failures narrow under
-KILL-FIELD-1 to independently verified fixtures/Replay. The tenant-gated capability has its own receipt (§24.8).
+For the M2 GATE-AUTH-05 exit, any write, visibility or mandatory fixture failure (coverage, correction or isolation
+controls) moves the date. Only a connector-only shortfall narrows, under KILL-FIELD-1, to independently proved
+fixtures/Replay with its own receipt and the failed verdict retained. The tenant-gated capability has its own
+receipt (§24.8). For the M4 GATE-AUTH-06 exit, an authority, integrity or reconciliation breach (non-unique effects,
+open dispositions or unexplained USD) moves the date. Only a company-only coverage shortfall narrows to an
+independently verified desk tier with its own exact-scope receipt (§§27.8, 45.3).
 Local replay and history after a failed M0 witness predicate are qualified containment. The prospective exit stays
```

### R5-cc_3-03 — Give the M4 inference route its own exploit stage, and wire the commitment bead into its consumers (minor, seam)

**Analysis.** There are two gaps, both in the plumbing between P5 §32.9 and P8.

1. **The inference route has no GATE-GYM-03 stage.** P5 §32.9 says "Freeze applicability by route and build" and
   "Rerun the applicable battery on the M4 inference confirmation route before promotion". GATE-GYM-08 M4 (P5
   §32.9 and P8 row 231) requires "the applicable GATE-GYM-03/04/05 and GATE-SEAL-02 receipts". The only M4
   GATE-GYM-03 row (P8 row 227; P5 §32.9) is scoped to "company or Franchise pricing or efficiency" routes and
   PX-AGG-01..24. So no stage produces the GATE-GYM-03 receipt for a broker route, and the M4 battery never
   includes PX-AGG-25, the canary that defines this route. GATE-GYM-04 is per request and GATE-GYM-05 is per
   family, so those two already have producers. Only GATE-GYM-03 is missing.
2. **BD-060 is not wired to its consumers.**
   - BD-038's done-when includes PX-AGG-24 on the M1 confirmation route. P5 §32.9 says "PX-AGG-24 [applies] to any
     public held commitment". That route publishes `ConfirmationAdmission.assigned_panel` and
     `Receipt.transcript_commitment`, both `WorldCommitment`.
   - BD-041's signed six-link trace ends in a receipt that carries `transcript_commitment`.
   - Neither bead has a path to BD-060 (which depends on BD-012, BD-023 and BD-036), the bead that builds and
     qualifies the commitment scheme. Without the edge, BD-038 can run PX-AGG-24 trials on an unqualified scheme and
     BD-041 can sign a receipt over one. Adding BD-060 creates no cycle.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -625,2 +625,3 @@
 | GATE-GYM-03 | M4 capability, WP-27/BD-047 | Company/Franchise pricing/efficiency, same 0/59. | Withhold promotion |
+| GATE-GYM-03 | M4 capability, WP-37/BD-047 | Inference confirmation route, PX-AGG-01..25, same 0/59. | Keep interpreter. |
 | GATE-GYM-04 | M1 capability, WP-16/BD-037 | Hard gates, power and selected support. | Ineligible or inconclusive |
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -227,2 +227,3 @@
 | M4 | GATE-GYM-03 | admitted company or Franchise pricing or efficiency route: 0/59 per applicable exploit of PX-AGG-01..24 incl. PX-AGG-21 with matched controls | capability | WP-27 | BD-047 | withhold affected promotion |
+| M4 | GATE-GYM-03 | FP-6 inference confirmation route: 0/59 per applicable exploit of PX-AGG-01..25, incl. the PX-AGG-25 canary on each enabled broker route | capability | WP-37 | BD-047 | withhold model-in-loop promotion; the interpreter remains |
 | M4 | GATE-CAP-03 | FP-5 coupled capital portfolio and plant-topology synthesis on one cash ledger and a persistent regime path (KA-AGG-30), consuming §16.8 topology, sequence, screen/storage and water-complement receipts; feasible incumbent and bound on timeout | capability | WP-38 | BD-047 | withhold portfolio/topology promotion; keep single-case GATE-CAP-02 comparisons and the verified incumbent and bound (KILL-PROG-PORTFOLIO on its trigger) |
@@ -298 +299 @@
-| WP-37 | model-in-loop evaluation (FP-6) and the fictional multi-firm research lane | `fquarry-gym::inference`, `fquarry-gym::research` | WP-16, WP-22, WP-35 | GATE-GYM-08 (M3, M4), GATE-GYM-09 (M4) | M3–M4 |
+| WP-37 | model-in-loop evaluation (FP-6) and the fictional multi-firm research lane | `fquarry-gym::inference`, `fquarry-gym::research` | WP-16, WP-22, WP-35 | GATE-GYM-08 (M3, M4), GATE-GYM-03 (M4 inference route), GATE-GYM-09 (M4) | M3–M4 |
@@ -395 +396 @@
-| BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037 | GATE-GYM-03 M1: 0/59 independently generated trials per applicable case of PX-AGG-01..24 (PX-AGG-21: a pure price transfer earns zero efficiency credit while the matched resource-saving control stays positive), with positive controls and foil dispositions |
+| BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037, BD-060 | GATE-GYM-03 M1: 0/59 independently generated trials per applicable case of PX-AGG-01..24 (PX-AGG-21: a pure price transfer earns zero efficiency credit while the matched resource-saving control stays positive; PX-AGG-24 on the admitted commitment scheme), with positive controls and foil dispositions |
@@ -398 +399 @@
-| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049, BD-061 | GATE-GYM-01 six links with the qualified tour; INT-AS-001 on the wedge; GATE-SEAL-01 M1 production path; GATE-LEDGER-02 incl. stable paired innovations and the changed-opportunity control; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
+| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049, BD-060, BD-061 | GATE-GYM-01 six links with the qualified tour; INT-AS-001 on the wedge; GATE-SEAL-01 M1 production path; GATE-LEDGER-02 incl. stable paired innovations and the changed-opportunity control; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
```

### R5-cc_3-04 — Run the Weather episode at M2, where its storm witness and the delivered job already are (minor, value)

**Analysis.** P8 §45.2's M2 delivered capability is "a person and a fresh agent plan an FA-1 week through a storm
with reclaim, assay and duty limits". P5 §32.9 schedules the season's Weather episode ("One storm changes feed,
water, roads and orders. Replan all on that same held shock") from M3. So at M2 no connected gate checks the property
E1 §VI wants: one coherent storm drives every affected system, and no desk can pick its own favourable draw.

The episode's own fixture is KA-AGG-20 (50 mm × 10 ha × 0.8 = 4,000 m³ against 2,000 m³ of headroom). ADJ-E1-05 and
P8 row 193 already qualify that fixture at M2 under GATE-WASH-02 on the FA-1 site water network. Roads and orders
use the M1 haul and dispatch paths, and WP-35 already depends on WP-21, which carries GATE-WASH-02 M2. Neither the
integrator's report nor the P5 text gives a reason to wait for FA-3. Moving the episode keeps capital as the only
M3-deferred row (its portfolio gate is M4).

If the lead prefers not to widen M2, the alternative is to remove "through a storm" from the §45.2 M2 cell. The
plan should not promise a storm-week job that no M2 receipt tests. *Why (preferred fix):* the M2 integrated receipt
then backs the M2 job it advertises, and GATE-GYM-07 at M2 catches desk-by-desk weather cherry-picking.

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -840,4 +840,4 @@
 **Integrated season (GATE-GYM-07, M2/M3).** Use a single synthetic dated site-to-market ledger and access-scoped
-views. The M2 manifest targets the ten rows marked M2, frozen before testing with the corresponding domain receipts.
-List the two scheduled M3 episodes as deferred in the full roster. A missing prerequisite for one of the frozen M2
+views. The M2 manifest targets the eleven rows marked M2, frozen before testing with the corresponding domain receipts.
+List the scheduled M3 capital episode as deferred in the full roster. A missing prerequisite for one of the frozen M2
 episodes leaves that stage pending. M3 requires 12/12 through the same handoffs and exact expected dispositions.
@@ -851 +851 @@
-| Weather | M3 | One storm changes feed, water, roads and orders. Replan all on that same held shock. |
+| Weather | M2 | One storm changes feed, FA-1 site water, roads and orders. Replan all on that same held shock. |
@@ -867,2 +867,2 @@
-For the weather control carry `50 mm × 10 ha × 0.8 = 4,000 m³` into a pond with 2,000 m³ of headroom and reflect the
-same blocked-road and reduced-order scenario. A supported 2,000 m³ diversion/storage increment covers the gap
+For the weather control carry KA-AGG-20's `50 mm × 10 ha × 0.8 = 4,000 m³` into a pond with 2,000 m³ of headroom
+(the GATE-WASH-02 M2 witness) and reflect the same blocked-road and reduced-order scenario. A supported 2,000 m³ diversion/storage increment covers the gap
```

(Integrator: reflow the last added line to ≤ 118 columns; it is shown unwrapped so the diff stays anchored.)

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -199 +199 @@
-| M2 | GATE-GYM-07 | integrated season: ten frozen M2 episodes with matched positives. Complete every useful positive on time with zero invalid accepted actions and zero unsupported asserted claims (§32.9). Missing episode evidence is Pending. | capability | WP-35 | BD-045 | withhold the season claim; component gates keep their own dispositions |
+| M2 | GATE-GYM-07 | integrated season: eleven frozen M2 episodes with matched positives, incl. the storm episode on the GATE-WASH-02 M2 site water witness (KA-AGG-20). Complete every useful positive on time with zero invalid accepted actions and zero unsupported asserted claims (§32.9). Missing episode evidence is Pending. | capability | WP-35 | BD-045 | withhold the season claim; component gates keep their own dispositions |
```

### R5-cc_3-05 — Order the M1 durability and service-objective stages (minor, seam)

**Analysis.**

- **Missing bead edge.** GATE-SURF-03 M1 (P5 §34.8; BD-063) measures "all seven objective workloads". Three of
  them depend on the restore and import machinery that BD-059 (GATE-LEDGER-03 M1) qualifies:
  - `RestoreReplayTime`, "failure or recovery start to verified usable head";
  - `StoragePerSiteYear`, "ledger, checkpoints and authorized derivative artifacts";
  - the interrupted-export/reconnect control.

  BD-063 depends only on BD-024 and BD-041, and neither reaches BD-058 or BD-059. So the cockpit capability can
  publish restore and storage thresholds measured on an unqualified restore path.
- **Home text vs bead.** P2's GATE-LEDGER-03 M1 read-cut controls say "Run a burst and a long-history case on the
  measured field workload (§§24, 34)". No field workload exists at M1, because field import is the M2 GATE-AUTH-05
  stage (WP-22). Workload thresholds are set by the §34.8 M1 measurements, which this change orders after BD-059.
  BD-059 already reads "on a ledger-level fixture import". The home text should say the same. The non-waivable
  durability exit then rests on stipulated fixtures, and the capability stage measures and registers thresholds on
  top of the qualified path, with no circular dependency.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -1544 +1544,2 @@
-  Run a burst and a long-history case on the measured field workload (§§24, 34).
+  Run a burst and a long-history case on registered synthetic fixtures with a ledger-level import; this exit
+  sets no service threshold. §34.8 measures thresholds on this qualified path; field workloads rerun under GATE-AUTH-05.
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -420 +420 @@
-| BD-063 | Cockpit v0 | BD-024, BD-041 | GATE-SURF-03 M1 (§34.8): seven measured workloads, burst/reconnect and freshness controls, 2/2 on-time useful completions and zero escapes. On the paired job show 60 → 70 dry st served and +$20 contribution. |
+| BD-063 | Cockpit v0 | BD-024, BD-041, BD-059 | GATE-SURF-03 M1 (§34.8): seven measured workloads (restore/replay and storage growth on BD-059's qualified checkpoint and restore path), burst/reconnect and freshness controls, 2/2 on-time useful completions and zero escapes. On the paired job show 60 → 70 dry st served and +$20 contribution. |
```

(Reflow the P2 added line to ≤ 118 columns at integration.)

### R5-cc_3-06 — Put WP/BD on the defining lines of the E1 gates (minor, implementability)

**Analysis.** Every pre-E1 stage row in P5 §§32.9, 33.9 and 34.8, and every P2 gate except one, names its WP and
bead on the defining line (for example "M1 exit, WP-17/BD-041"). The E1 additions do not. §45.3 has the values,
and they agree with the home milestone, treatment and fallback in every case I checked. A fresh agent reading the
home section, or a bead body generated from it, cannot see the owner. Pure alignment, values from §45.3:

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -619 +619 @@
-| GATE-SEAL-02 | M1 exit | Hiding commitments and scoped openings, both OSs. | date moves (KILL-GYM-SEAL) |
+| GATE-SEAL-02 | M1 exit, WP-16/BD-060 | Hiding commitments and scoped openings, both OSs. | date moves (KILL-GYM-SEAL) |
@@ -629,5 +629,5 @@
-| GATE-GYM-07 | M2 capability | Connected M2 episode roster and matched useful decisions. | Withhold stage. |
-| GATE-GYM-07 | M3 capability | Full 12-episode season and matched useful decisions. | Withhold stage. |
-| GATE-GYM-08 | M3 capability | Licensed broker, replay, budgets and canary controls. | Keep interpreter. |
-| GATE-GYM-08 | M4 capability | Fresh costed inference confirmation on common offers. | Keep interpreter. |
-| GATE-GYM-09 | M4 capability | Isolated fictional adaptive-rival research. | Keep single-firm benchmark. |
+| GATE-GYM-07 | M2 capability, WP-35/BD-045 | Connected M2 episode roster and matched useful decisions. | Withhold stage. |
+| GATE-GYM-07 | M3 capability, WP-35/BD-046 | Full 12-episode season and matched useful decisions. | Withhold stage. |
+| GATE-GYM-08 | M3 capability, WP-37/BD-046 | Licensed broker, replay, budgets and canary controls. | Keep interpreter. |
+| GATE-GYM-08 | M4 capability, WP-37/BD-047 | Fresh costed inference confirmation on common offers. | Keep interpreter. |
+| GATE-GYM-09 | M4 capability, WP-37/BD-047 | Isolated fictional adaptive-rival research. | Keep single-firm benchmark. |
@@ -1764,3 +1764,3 @@
-| GATE-SURF-03 | M1 capability v0 | Read-only CLI view and measured workload deadlines. | Keep proved CLI reads. |
-| GATE-SURF-03 | M2 capability | Cards, service objectives and bounded parcel exchange. | Keep qualified v0. |
-| GATE-SURF-03 | M3 capability | TUI parity, service and cut visibility. | Keep qualified CLI/cards. |
+| GATE-SURF-03 | M1 capability v0, WP-19/BD-063 | Read-only CLI view and measured workload deadlines. | Keep proved CLI reads. |
+| GATE-SURF-03 | M2 capability, WP-24/BD-045 | Cards, service objectives and bounded parcel exchange. | Keep qualified v0. |
+| GATE-SURF-03 | M3 capability, WP-25/BD-046 | TUI parity, service and cut visibility. | Keep qualified CLI/cards. |
```

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -1511,2 +1511,3 @@
-- **GATE-LEDGER-03 (M0 exit and M1 exit, TARGET).** A required profile, recovery or lifecycle failure moves
-  the applicable date. Keep only independently verified scoped reads under KILL-LEDGER-1.
+- **GATE-LEDGER-03 (M0 exit `WP-03 / BD-058`, M1 exit `WP-03 / BD-059`, TARGET).** A required profile, recovery
+  or lifecycle failure moves the applicable date. Keep only independently verified scoped reads under
+  KILL-LEDGER-1.
```

### R5-cc_3-07 — Three small §32 seam corrections (minor, seam)

**Analysis.**

- **Missing `EvaluationEvidence` on two receipts.** P3C §24.5 INV-STUDY-2 requires that every evaluation declare one
  `EvaluationDesign` "and link one `EvaluationEvidence` whose variant equals that design". P5's `Receipt` does this.
  `IntegratedSeasonReceipt` and `MultiFirmResearchAcceptanceReceipt` declare `evaluation: EvaluationDesign` with no
  evidence, so they cannot satisfy the invariant that the I5 seam pass adopted for the P5 `Receipt`.
- **Wrong KA-AGG-28 citation.** §32.5 cites "KA-AGG-28 (P3B §21.5)". KA-AGG-28 is defined in P3A §18.8
  (GEN_registers, P8 row 196). The $35 installed-removal remedy control that P5 restates is in P3B §21.8, and §21.5
  is P3B's invariants subsection. Inside one plan the reference is by section number.
- **Undefined type name.** `InferenceAcceptanceReceipt.confirmation: ConfirmationReceiptRef` names a type that does
  not exist. The object is §32.4's `Receipt` (ADJ-P-4 vocabulary).

```diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -283,3 +283,3 @@
 struct InferenceAcceptanceReceipt {
-    confirmation: ConfirmationReceiptRef,
+    confirmation: ReceiptRef, // the §32.4 confirmation Receipt
     artifact: InferencePolicyArtifactRef,
@@ -300,4 +300,5 @@
 struct IntegratedSeasonReceipt {
     manifest: IntegratedSeasonManifestRef,
     evaluation: EvaluationDesign,
+    evaluation_evidence: EvaluationEvidence, // §24.4; variant equals `evaluation` (INV-STUDY-2)
     completed: CompletedOpportunityRosterRef,
@@ -320,4 +321,5 @@
 struct MultiFirmResearchAcceptanceReceipt {
     charter: ResearchCharterRef,
     evaluation: EvaluationDesign,
+    evaluation_evidence: EvaluationEvidence, // §24.4; variant equals `evaluation` (INV-STUDY-2)
     rivals: IndependentPolicyRosterRef,
@@ -500 +502 @@
-KA-AGG-28 (P3B §21.5) checks the quality-remedy marks. The $50 credit leaves $250 of matched revenue. The
+KA-AGG-28 (§18.8, with the §21.8 remedy control) checks the quality-remedy marks. The $50 credit leaves $250. The
```

## 3. Rulings challenged

None. ADJ-E1-40 is right. R5-cc_3-01 applies it to a field the integration overlooked.

## 4. Checked and fine

**E1 integration, P5 (ADJ-E1-13, -15, -19, -20, -27, -31, -40, -44, -45, -46, -50; FP-6, FP-8; PX-AGG-22…25).**

- Present: typed contracts, invariants (INV-GYM-4…9, INV-SEAL-1, INV-SURF-13/14), guards, refusals 609/610 with
  exits, the verbs and *Why:* lines.
- The §40.7 replacement sentence appears verbatim.
- The M1 interpreter path and the BL-A8 diagnostic are preserved.
- GATE-LIC-01 and KILL-PROG-LIC fail closed on inference routes.
- Only -40 has a defect (R5-cc_3-01).

**E1 integration, P2 (ADJ-E1-13, -14, -15, -16, -20, -39, -40, -42, -43, -46; A04; Clauses 4, 5, 10).**

- INV-CLAIM-1 is E1's replacement sentence verbatim.
- `UncertaintySpec`/`DecisionBoundary`/`EvidenceRelations` keep the four relations separate.
- `BoundReceipt` has both receipts and five orthogonal statuses.
- `NullFamilySpec`, `AlarmEventSpec` and `EProcessSpec` are present.
- The exact-JSON codec covers signed bytes, duplicate keys, surrogates, negative zero and timestamps, with 14/14
  decoder negatives (counted).
- `StorageDurabilityProfile` names all seven failure classes; `ReplayBudget` and pure upcasts are present.
- The optional parallel kernel profile proves range against the serial reference.
- `ReadCutEvidence` appears on every read.
- No extension is presented as demonstrated: E1 content is labelled DESIGN/TARGET, and synthetic FACT blocks
  predate E1 and cite scripts.

**Applied seams (SEAMS_OPEN "E1 seams", P2 and P5 rows).** All landed as described:

- `DatedLegTraversal`/`DatedHandoffWitness`/`DatedTraversalWitness` in §8.4.
- Opaque scoped heads and `ReadCutEvidence` in §§12–13.
- Integer `CustodyMass` quanta with the signed `NumericalConservationAccount` in §9.4.
- `PublicHidingCommitment` wrapped by `WorldCommitment`, except the context field and the type layering
  (R5-cc_3-01).
- `LocalModelWorkerSpec` and FQUARRY-REF-535 (exit 7).
- KA-AGG-28 marks; the citation is fixed in -07.
- Shared `EvaluationEvidence` on `Receipt`.
- GATE-GYM-07 consuming P3A's witnesses.
- The rejected `loss_budget_status` row correctly stays in P4.

**Stage register (§45.3 / §46.2 / §47) against home text.**

- Milestone, treatment and fallback match for GATE-SEAL-01/02, GYM-01…09, FCST-01…04, AUTH-01…04, ROBOT-01,
  AGENT-01, SURF-01/02/03, CLAIM-01, CORE-01, GEO-04 (split M0 artifact / M1 readback) and LEDGER-01/02/03.
- The exceptions are AUTH-05/06 (-02), the missing M4 inference stage (-03) and the bead edges (-03, -05).

**Arithmetic recomputed with `python3 -I`, all reproduced.**

P5:
- $0.0667/$0.0954/$0.1600 per st.
- EVSI $65, the 85.7 % break-even and the exact-Bayes P(+) = .38 → $4.63M / $1.76M.
- Null cutoffs 80/76 with pass probabilities .9950/.9820, .8974/.7876 and .0201/.0063.
- Rare mixture .0278 → .999309; 1 − .97¹⁰⁰ = .952447.
- PX-AGG-22: .920483 vs .049505.
- Power .807/.312; 433 blocks; 238/197 loads; 12.80/48.36 days.
- Dispersion .9975/.5831/.9988.
- ROBOT .405/.677/.925/.993, .066/.310/.790/.979 and .025/.139/.474/.776.
- AGENT .9728/.1357/.0155, .9174, .9288/.9876/.5670/.1289 and .3792.
- 0/1,000 → 0.299125 %.
- DOT 11.36 effective/month → 204.5/272.7 and 260.9/347.8, needing 47 items/month.
- Fisher-z cutoff .4992.
- Factorial: −$30 interaction.
- Reviewer shortfall 32/day, 2.52 min, 3 + 1.75i.
- Ledger balances 80/40/40, 40/0/40 and 45/5/40.
- Cash $5 vs $20, $70 and the $150 cap.
- Storm 4,000 m³.
- Cockpit min(80,70) = 70, +$20; nearest-rank p95 = 8 s.
- Research $12/$8 vs $11/$11.

P2:
- 24 + 1 = 25 st and 21.77243376 t.
- ASP $17/$22, −$1, −$280,000.
- Brier −.56/+.24, 1 − .95¹⁴ = 51.23 %, −.12/+.33 and −.10.
- .07-boundary cutoffs 117/112 with .9611/.8986/.0221/.0066.
- (19/20)¹⁰⁰ = .0059205, union .95, (1999/2000)¹⁰⁰ = .951218; 28 ordered intervals.
- KA-AGG-36: +$40 / −$20 / +$20. The minimum is attained along the whole segment x + y = 80, so an argmin
  assertion should accept any point on it.
- 2^53 + 1, i128::MIN and u128::MAX decimal strings.
- USGS 6.76 equivalents/yr; DOT 47.

**Anchors spot-checked against MOR_CASE.**

- E679 (ATRI $71.57 / $90.89, VERIFIED).
- E018/E1018 (MLM $22.41 reported / $23.48 organic).
- E718/E721 (4,334 Stone, 162 Facility, 108 Underground, 1,059 portable).
- E190/E735/E740 (USGS nonresponse from MSHA hours; voluntary panel).

REVIEW R5 DONE planning/review/R5_cc_3_on_P5-P2.md changes=7 structural=0 major=2
