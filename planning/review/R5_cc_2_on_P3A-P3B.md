# R5 cc_2 on P3A and P3B

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R5-cc_2-01 | P8:§45.3, §47 (BD-035, BD-061); P3B:§20.8 | seam | major | BD-035 must consume the tour certificate that BD-061 produces, yet BD-061 depends on BD-035 |
| R5-cc_2-02 | P3A:§§16.8, 18.8; P3B:§§19.8, 21.8 | seam | minor | Six E1 gate headings omit the WP and bead that §45.3 assigns; GATE-PLANT-04 also omits its fallback |
| R5-cc_2-03 | P3A:§18.8 (GATE-MATDB-01) | seam | minor | P3A narrows on any M0 failure; §37.7 and §45.3 narrow only after pack-parity failure |
| R5-cc_2-04 | P3A:§18.5 (INV-QUAL-5) | seam | minor | INV-QUAL-5 still assigns the conditional promise to §22; §20.4 owns it |
| R5-cc_2-05 | P3B:§20.5 (INV-DISP-5) | seam | minor | INV-DISP-5 cites INV-STUDY-1 and G-STUDY-1, which no part defines |

## Changes

### R5-cc_2-01 — Build the tour certificate before the reservation that requires it

**Analysis.** P3B §20.4 makes the tour certificate a field of every reservation, and the field is not optional:
`DispatchReservation { …, route: RouteAssessmentId, tour: TourCertificateRef, … }` (P3B.md:509–524). INV-HAUL-2 and
G-HAUL-2 add that a firm tour binds driver, duty, load, equipment and dated applicability. The data flow therefore runs
from the certificate (`TourCertificate`: assignment, opening duty, qualification, applicability, load, route,
schedule) to the reservation. `TourCertificate` holds no reservation reference.

The P8 beads run the other way:

- BD-035's Done-when says "Consume the §20.4 driver-aware `TourCertificate` on the deployed path", but its
  dependencies (BD-027, BD-028, BD-034, BD-049, BD-021) do not include BD-061.
- BD-061, which produces the certificate, depends on BD-034 **and BD-035**.

R5-cod_4-02, applied in I5_lead, added the BD-035 clause and the BD-041 → BD-061 edge. It kept BD-061 → BD-035,
which turns the order upside down.

A graph check in scratch, parsing the §47 table, confirms that BD-061 reaches BD-035 and BD-035 does not reach BD-061.
`br ready` will therefore offer BD-035 first. That bead can close only by reserving against a stub certificate. A stub
is exactly the false progress GATE-DISP-01 and GATE-LEDGER-01 exist to catch on the deployed path. Under the current
order, BD-061 would also certify a dispatch path that was built without it.

The fix:

- BD-061 issues certificates on the runtime route path. It needs only BD-034 for `RouteAssessmentId`; it reaches
  BD-004's `MassBasisPair` through BD-021.
- BD-035 waits for BD-061 and carries the deployed stage.

Because the deployed stage moves to BD-035, the §45.3 row must name both beads. INT-AS-001 sets the precedent with
"BD-010, BD-011". The P3B home sentence should say the same. BD-041 → BD-061 stays as it is; it is now redundant but
harmless. The scratch check finds no new cycle: the only cycle it reports, BD-044 ↔ BD-064, is a parse artifact of
"except BD-044".

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -163,3 +163,3 @@
 | M1 | GATE-SEAL-02 | domain-separated randomized commitments for hidden truth, assignments and sensitive transcripts; PX-AGG-24 dictionary attack; protected CAS projections consumed by §13.4; authorized openings on Linux and macOS | exit | WP-16 | BD-060 | date moves (KILL-GYM-SEAL) |
-| M1 | GATE-HAUL-02 | deployed wedge tour certificate binding vehicle, route, return, driver duty state, qualification and dated applicability (KA-AGG-22) | exit | WP-15 | BD-061 | date moves (KILL-HAUL-LEGAL) |
+| M1 | GATE-HAUL-02 | deployed wedge tour certificate binding vehicle, route, return, driver duty state, qualification and dated applicability (KA-AGG-22); BD-061 issues it, BD-035 consumes it on the deployed path | exit | WP-15 | BD-061, BD-035 | date moves (KILL-HAUL-LEGAL) |
 | M1 | GATE-ACCT-03 | independent `AccountingPolicyOracle` on BD-041's frozen wedge event roster, including KAT-AGG-17 | exit | WP-17 | BD-062 | date moves |
@@ -391,3 +391,3 @@
 | BD-034 | Reach and legal-payload routing | BD-021 | GATE-HAUL-01 on the runtime path: FHWA table parity in both rounding directions and the consecutive-tandem predicates |
-| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049, BD-021 | Consume the §20.4 driver-aware `TourCertificate` on the deployed path. GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
+| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049, BD-061, BD-021 | Consume the §20.4 driver-aware `TourCertificate` on the deployed path (GATE-HAUL-02 deployed stage). GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
 | BD-036 | `fquarry-gym` Analog-Limestone-01 world in the sealer | BD-012, BD-030 | world generated inside the sealer; seeds never exposed |
@@ -417,3 +417,3 @@
 | BD-060 | Hiding commitments and authorized openings | BD-012, BD-023, BD-036 | GATE-SEAL-02: domain-separated randomized commitments, the PX-AGG-24 dictionary attack refused, protected CAS projections and authorized openings on Linux and macOS |
-| BD-061 | Driver-legal tour certificates | BD-034, BD-035 | GATE-HAUL-02: KA-AGG-22 tour certificate with vehicle, route, return, driver duty state, qualification and dated applicability on the wedge tour path, with its negatives |
+| BD-061 | Driver-legal tour certificates | BD-034 | GATE-HAUL-02: issue the KA-AGG-22 tour certificate with vehicle, route, return, driver duty state, qualification and dated applicability on the runtime route path, with its negatives; BD-035 carries the deployed stage |
 | BD-062 | Independent accounting classification oracle | BD-041, BD-042, BD-021 | GATE-ACCT-03: the independent oracle classifies the signed event roster from original evidence. Run the entity/period, unresolved-policy and wrong-but-balanced KAT-AGG-17 controls against the §25.8 oracle and scoped FA parity witness. |
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -819,5 +819,6 @@
 B4 §6.8, X4 §2.4.
 
-**TARGET · GATE-HAUL-02 (M1 exit).** Require independent `GateVerdict::Pass` on the wedge's deployed tour path
-and the KA-AGG-22 duty and return trace. On failure, `date moves (KILL-HAUL-LEGAL)`.
+**TARGET · GATE-HAUL-02 (M1 exit, WP-15: certificate BD-061, deployed path BD-035).** Require independent
+`GateVerdict::Pass` on the KA-AGG-22 duty and return trace, then on the wedge's deployed tour path, where each firm
+`DispatchReservation` carries the `TourCertificateRef` it was admitted on. On failure, `date moves (KILL-HAUL-LEGAL)`.
 
```

### R5-cc_2-02 — Put the §45.3 WP and bead on the E1 gate headings

**Analysis.** Older gates in these parts name their producer in the heading, for example:

- `GATE-PLANT-03 (M2 FA-1 capability WP-23/BD-045; …)`;
- `GATE-MAINT-02 … WP-21/BD-045`;
- `GATE-MKT-01 (… WP-15/BD-035 … WP-21/BD-045)`.

Six of the gates added for E1 name only the milestone and treatment. P8 §45.3 assigns them as follows:

| Gate | Stage | WP / bead |
|---|---|---|
| GATE-WASH-02 | M2 | WP-21/BD-045 |
| GATE-WASH-02 | M3 | WP-25/BD-046 |
| GATE-QUAL-02 | M3 | WP-36/BD-046 |
| GATE-QUAL-02 | M4 | WP-36/BD-047 |
| GATE-QUAL-03 | M2 | WP-33/BD-045 |
| GATE-PLANT-04 | M4 | WP-38/BD-047 |
| GATE-PROC-01 | M2 | WP-33/BD-045 |
| GATE-MKT-03 | M2 | WP-33/BD-045 |

GATE-HAUL-02 is handled in -01.

Milestones and treatments match on both sides. One fallback differs in scope:

- P8's GATE-PLANT-04 M4 row adds "recycled feed stays a substitution parameter".
- The P3A home says only "Withhold FP-7 …".

Agents read the home section first, and `plan_to_beads.py` joins on it, so the producer and the full fallback belong
there too. The P01 §6.4 case counts were also checked. GATE-QUAL-02 carries the three FP-3 cases ($52 vs $56;
fines-rich $50; 70 mm slump failure at $48). GATE-PLANT-04 carries the three FP-7 cases (−$90; +$210; mixed-lot trace).
Both therefore match P8's "three §6.4 cases".

Run `tools/reflow.py` after applying; the diff keeps the wording change minimal.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -1033,2 +1033,3 @@
      Require refusal of both open balances.
-- **TARGET · GATE-WASH-02 (M2 FA-1 site-water capability; M3 FA-3 capability).** Require independent
+- **TARGET · GATE-WASH-02 (M2 FA-1 site-water capability `WP-21/BD-045`; M3 FA-3 capability `WP-25/BD-046`).**
+  Require independent
@@ -1064,7 +1065,9 @@
   between a marginal interval and joint coverage of jointly uncertain state (ADJ-E1-14, ADJ-E1-20).
-- **TARGET · GATE-PLANT-04 (M4 circular-materials capability, FP-7).** Require independent passing receipts.
+- **TARGET · GATE-PLANT-04 (M4 circular-materials capability `WP-38/BD-047`, FP-7).** Require independent passing
+  receipts.
   Synthetic 100 dry st intake: 70 product + 5 recovered metal + 25 rejects. Cash at $200 gate receipts,
   $210 product receipts, $50 metal receipts, $250 processing and $300 disposal is −$90. The cleaner
   90 product + 5 metal + 5 rejects earns $200 + $270 + $50 − $250 − $60 = $210. Report water, energy, recovered
   output and disposal separately. Trace a mixed recovered lot in §18.8 and retain its original release.
-  Withhold FP-7 on a missing source, capacity, treatment, custody, qualification or remedy receipt.
+  Withhold FP-7 on a missing source, capacity, treatment, custody, qualification or remedy receipt; recycled feed
+  then stays a substitution parameter (§45.3).
@@ -1841,2 +1844,3 @@
      Verify one physical reservation on retry and immediate reservation of eligible on-hand stock.
-- **TARGET · GATE-QUAL-02 (M3 synthetic-panel capability; M4 authorized-local-data capability, FP-3).**
+- **TARGET · GATE-QUAL-02 (M3 synthetic-panel capability `WP-36/BD-046`; M4 authorized-local-data capability
+  `WP-36/BD-047`, FP-3).**
@@ -1850,2 +1854,3 @@
   absent supported acceptance or a qualified economic comparison. Ordinary lot qualification continues.
-- **TARGET · GATE-QUAL-03 (M2 quality-incident capability).** Independently replay **KA-AGG-28** on a synthetic
+- **TARGET · GATE-QUAL-03 (M2 quality-incident capability `WP-33/BD-045`).** Independently replay **KA-AGG-28**
+  on a synthetic
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -347,2 +347,3 @@
 
-**TARGET · GATE-PROC-01 (M2 capability).** Require independent `GateVerdict::Pass` on KA-AGG-25 across procurement,
+**TARGET · GATE-PROC-01 (M2 capability, WP-33 / BD-045).** Require independent `GateVerdict::Pass` on KA-AGG-25
+across procurement,
@@ -1466,2 +1467,3 @@
 
-**TARGET · GATE-MKT-03 (M2 capability).** Require independent `GateVerdict::Pass` on KA-AGG-23 through commercial,
+**TARGET · GATE-MKT-03 (M2 capability, WP-33 / BD-045).** Require independent `GateVerdict::Pass` on KA-AGG-23
+through commercial,
```

### R5-cc_2-03 — GATE-MATDB-01 in P3A: narrow only after pack-parity failure

**Analysis.** The P3A restatement of GATE-MATDB-01 differs from both authoritative sources on what an M0 failure
does:

- **P3A (P3A.md:1860, :1866)** gives `narrow: KILL-PROG-MATDB` as the only fallback, and says "On M0 failure, `narrow:
  KILL-PROG-MATDB` admits eligible typed local cards".
- **Home, P6A §37.7 (P6A.md:694–696)** narrows "after pack parity failure". It adds: "A licence, custody or integrity
  breach keeps the applicable exit open."
- **P8 §45.3 M0 row** is mixed: "date moves on licence or confidentiality failure; narrow: independently proved eligible
  local cards after pack parity failure".

Read literally, P3A would let a licence failure release local cards at M0. R5-cc_1-08 is reconciling the list of
date-moving failure classes between §37.7 and §45.3. P3A should point at that list rather than copy it.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -1860,7 +1860,9 @@
-- **TARGET · GATE-MATDB-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-12/BD-026`; `narrow: KILL-PROG-MATDB`, §37.7).**
+- **TARGET · GATE-MATDB-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-12/BD-026`; `date moves` on the §37.7 date-moving
+  classes, `narrow: KILL-PROG-MATDB` after pack-parity or loader failure, §37.7).**
   At M0, before bulk authoring, build 2/2 independent packs (lawful v3 `material-tsv-v1` + v1 `constitutive-v1`
   under pinned `xtask matdb-pack` semantics v13), bind `selector_index_digest` across two programs on identical
   producer/material/property (refusing a swapped claim mapping), read back byte-identical IDs, values, units and
   32-byte BLAKE3 usage receipts. Require 5/5 negative classes: mixed profile (`873`), wrong program including
   swapped claim mapping (`872`), missing selector (`872`), numeric CoTE (`204`) and `Validated` promotion (`210`).
-  On M0 failure, `narrow: KILL-PROG-MATDB` admits eligible typed local cards only via its own independent receipt;
+  On M0 pack-parity failure, `narrow: KILL-PROG-MATDB` admits eligible typed local cards only via its own
+  independent receipt; a failure in a §37.7 date-moving class keeps the M0 exit open (§45.3);
```

### R5-cc_2-04 — INV-QUAL-5: the conditional promise is §20.4's

**Analysis.** The applied Clause 6 seam made §20.4 the owner. P3A.md:1571 says "§20.4 owns the `ConditionalPromise`
that §22 consumes", and P3B.md:534 defines `struct ConditionalPromise` in §20.4. INV-QUAL-5 (P3A.md:1725) was not
updated and still says "Bind §22's conditional promise". An implementer who follows the invariant would look for the
type, or build it, in `fquarry-logistics`.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -1725,3 +1725,3 @@
-- **INV-QUAL-5 (Single capacity-to-custody conversion).** Bind §22's conditional promise to a unique capacity
+- **INV-QUAL-5 (Single capacity-to-custody conversion).** Bind §20.4's `ConditionalPromise` to a unique capacity
   debit and §33 effect through release/retry. Late or failed assays trigger the fallback. Present stock,
   approval and hold checks apply to conversion and fulfillment.
```

### R5-cc_2-05 — INV-DISP-5: cite the study invariant and guard that exist

**Analysis.** INV-DISP-5 (P3B.md:748) says "Apply INV-STUDY-1 and G-STUDY-1". I extracted every ID cited in P3A and
P3B and compared the list with every register line in the parts. These two are the only unresolved IDs, apart from
the spine's INV-P2/P6/P8/P9. P3C §24.5 defines INV-STUDY-2, which covers design, estimand and evidence-variant match
(`FQUARRY-REF-461`), and G-STUDY-2, which covers causal receipts. Line 596 of the same part already cites INV-STUDY-2.

R5-cc_4-05 reports the same defect from the P3C side, still in progress there. Either diff closes it.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -747,2 +747,2 @@
 - **INV-DISP-5** Bind each dispatch evaluation to the actual design basis, offered roster and achieved
-  information for its scoped §24.4 estimand. Apply INV-STUDY-1 and G-STUDY-1.
+  information for its scoped §24.4 estimand. Apply §24.5 INV-STUDY-2 and G-STUDY-2.
```

## Rulings challenged

None.

## Checked and fine

Every EXT1_ASSIGN ruling for these parts (P3A: E1-01…12, -28, -29, -33, FP-3/FP-5 plant side/FP-7, Clauses 1, 2, 6, 8; P3B: E1-06, -07, -08, -24 wall side, -25, -27, -30, -31, -32, B06 credits, Clause 7) is concrete in the part text, with contract, invariant or guard, refusal and exit, gate with milestone and §45.3 row, known answer and *Why:* line; nothing is presented as already demonstrated and every new ID has a register row. Recomputed with `python3 -I -c`, all matching: KA-AGG-14 (x = (200/9, 400/3), p = (200/3, 100/3), bypass (0, 20), 1400/9, 14/9; wrong recurrence 250/3), bridge 178.50 / 186.7828896 (73.25%), empty pile −491.78 at χ² = 0.3075 and constrained (49798.00499, 50798.00499, 0) with objective 0.65618177, dry-mass SD 5.2202% / 5.2207%, GATE-PLANT-02 0.986963 / 0.043022, GATE-PLANT-03 0.9102 / 0.8284 / 0.0371 / 0.0014, 0.00997, .3154, every dispatch day count for n_eff 238/197/126/32, the corridor (30.3191, 28.9894, 4.3860%, $152,632, 8.5796%, −$275,115) and KA-AGG-23 ($10 vs $30); KA-AGG-15…22, -24, -25, -28, GATE-PLANT-04 (−$90, $210) and GATE-QUAL-02 ($52, $56, $50, $48) check by hand. The applied E1 seams landed (itinerary witness, receivable/procurement refs read by P3C and P5, `DealCleanRoom` with REF-462, §24.4 `EvaluationEvidence`, GATE-PLANT-03 §11/§8.4 citation, `JointReserveProjection`, KA-AGG-28 exculpatory resolution) except INV-QUAL-5 (-04). Apart from -01 to -03, every §45.3 row and §47 bead matches its home on milestone, treatment, fallback, WP and bead, and the 430–446 codes sit in the Part III/IV block. Both parts are at steady state on substance; what remains is seam bookkeeping plus one bead-order inversion from the R5 integration.

REVIEW R5 DONE planning/review/R5_cc_2_on_P3A-P3B.md changes=5 structural=0 major=1
