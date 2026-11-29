# I5 — lead integration of R5_cod_4 (P01, P7, P8, PD)

| Change | Decision | What was done or why not |
|---|---|---|
| R5-cod_4-01 | agree | §41.2 GATE-VERIFY-01 freezes the stage-key roster; a collector's own outputs are excluded from its inputs and checked by the bundle; optional producers outstanding at the cut are recorded as not yet evaluated, granting nothing. P8 rows, §46.3 and BD-065 follow. Premise checked: BD-050/053/055/063 are capability producers with no edge to BD-065. |
| R5-cod_4-02 | agree | BD-041 now waits for BD-061 (driver-legal tour); GATE-ACCT-03 moved to WP-17 with BD-062 depending on BD-041's signed roster (WP-18 supplies FA parity); BD-035 consumes the driver-aware `TourCertificate`; BD-038 cites PX-AGG-01..24. |
| R5-cod_4-03 | agree | INT-SLICE-005 runs at M0 as a sealed fixture (ADJ-E1-47 says five slices from M0; checked); BD-054 adds BD-023 and WP-30 adds WP-11. BD-056 closes on the M0 package; BD-045 records the partner review or its absence. Generator fix: BD-056 is owned by WP-31 (`WP_FALLBACK`). |
| R5-cod_4-04 | agree | `PlanEvidenceBundle` struct in §40.5 (inserted by hand; the diff anchor had moved). GATE-VERIFY-03 qualifies the harness; BD-016 owns the KAT-AGG-16 disposition and its workpaper fallback; GATE-VERIFY-04 reproduces that disposition; the third negative is an altered untracked generated compile input. KAT-AGG-16 sizing row marks pinned behaviour [U] (the live probe ran on the working tree, ADJ-X7-1). |
| R5-cod_4-05 | agree | J8 reports adoption effects only when identified; ANTI-3 scoped to real rivals and the operator benchmark (GATE-GYM-09's fictional lane is allowed); FP-1 cites OPEN-DATA-6; GATE-SURF-03 M1 row and BD-063 carry the §34.8 workloads, 2/2 completions and the 60 → 70 dry st, +$20 fixture (checked in P5); GATE-GYM-07 rows carry the §32.9 pass rule (checked); the M3 FIELD-01 row fires KILL-PROG-FIELD-CAL only on a leak; GATE-GYM-08 M4 names its GYM-03/04/05 and SEAL-02 receipts; WP-34 and WP-38 dependencies narrowed. The P6A §35.7 WP-01 → WP-04/BD-066 correction is forwarded to SEAMS_OPEN. |
| R5-cod_4-06 | agree | D.4 bounds the sum over all uses of a lot by the reclaimable stock on one calendar; KA-AGG-18's 1 h / 3 h branches match P3A §17.8; mutation rejects two 60 dry st uses of 100 reclaimable. |
| R5-cod_4-07 | agree | The .92048 counterexample now states independent exact-size tests; the family bound needs no independence; D.8 uses the five `BoundStatuses` fields and raw `WithinMargin` (checked against P2 §8.4). |

Checks: registers problems=0; `assemble_plan.py --check` exit 0, 15,750 lines; audit_surface 0; audit_fallbacks 0 (93
exit stages); beads=81 stage_rows=162 edges=289, no cycles. Plan file rewritten.

INTEGRATE R5 DONE P01-P7-P8-PD applied=7 partial=0 rejected=0

## E1 seam pass (lead, while the Gemini panes were rate-limited)

No pane had these parts open, so the lead applied every open E1 row in `SEAMS_OPEN.md` (32 rows, all now marked
`done (I5_lead)`). Where a row was already met by the part text it was checked and closed without an edit.

| Part | What changed |
|---|---|
| Spine | INV-P8 scopes the multi-firm ban to the operator benchmark (GATE-GYM-09 lane has no tenant, commercial or training route); INV-P9 names integer `CustodyMass` quanta and the signed `NumericalConservationAccount`. |
| P2 | §8.4 places the dated traversal types in `fquarry-core::contract`; §9.4 exact custody quanta paragraph with *Why:*; §13.4 `PublicHidingCommitment` struct, wrapped by §32.4's `WorldCommitment`. |
| P3A | §18 `ConditionalPromise` ownership (P3B §20.4) and `FutureSupplyBasis::Manufactured`; GATE-PLANT-03 cites §11 selection support and §8.4 joint coverage; TxDOT join frame (concrete CRSQC to BRSQC Tables 1–9); GATE-QUAL-03 exculpatory wording. §14 already exposed the schedule through `JointReserveProjection`. |
| P3B | `RoadRouteAssessment.itinerary` names its contract module; remittance matching and joint `DebtorRiskGroupId` limits; INV-WALL-1 names the counsel-gated `DealCleanRoom` and FQUARRY-REF-462; INV-WALL-2 sink denial for research receipts. Replay, reclaim view, incident and installed-obligation rows were already met. |
| P3C | Shared `EvaluationEvidence` with INV-STUDY-2 variant match (FQUARRY-REF-461; P3B §20 and the P5 `Receipt` adopt it, replacing P3B's private `EvaluationBasis`); treasury three-value recovery and deposits; conjunctive clean-room admission; GATE-CAP-03 consumes `PlantTopologyWitness`; dated withdrawal/discharge meter binding; $124.6M stripping and E/O allowance kept out of calibration; `ReadCutEvidence` on every query; BL-A4 under the same `AmbiguitySemantics`; one `RegimePathSpec` across closes. Names aligned to P3A (`ResidualAttributionGateRef`, `PlantTopologyWitnessRef`). |
| P4 | `LaneAssessment.firm_tour` and an INV-TWIN-6 sentence requiring P3B's `TourCertificate`; `RegimePathSpecRef` in `TwinManifest`; holdout commitments published only as `PublicHidingCommitment`. The `BoundReceipt` row was already met (§31.4 `TwinBoundProjection`, L > m). |
| P5 | `InferencePolicyArtifact.local_worker` and FQUARRY-REF-535 on FP-6; KA-AGG-28 continuation marks; GATE-GYM-07 names P3A's witnesses. The §32.4 commitment row was already met by PX-AGG-24. |
| P6A | §35.7 rows and prose put live admission on WP-04/BD-066; §37.4 contract-layer material-state, capability and lot-release references; decreasing-order note is an ordering check; §39.4 decimal strings, signed bytes and P2 §13 durability and bounded readers. |
| P4, P6B | KA-AGG-33 cites §38.9; P6B's yard break-even cites KA-AGG-38. |

Checks after the seam pass: registers problems=0; assemble exit 0 (15,818 lines); audit_surface 0 (447 commands);
audit_fallbacks 0; beads=81 stage_rows=162 edges=289, no cycles. Plan file rewritten.

SEAMS E1 DONE lead applied=32
