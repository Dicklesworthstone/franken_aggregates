# First Measurable Decision (`§6.5`, `§47`, `WP-31`)

**Label:** HYPOTHESIS (testable only after an executed read-only grant under `OPEN-DATA-6` / `OPEN-PROG-2`; pre-grant validation runs on synthetic fixtures only).

## Candidate Decision: High-Volume Crushed Stone Moisture-Basis, Scale-Variance, and Rebill Reconciliation

**Why this decision first (and NOT commercial pricing):**
- Requires only physical + billing Tier-A tables (`tickets`, `scale`, `lab`, `ar`), avoiding `OPEN-PROG-1` pricing-counsel dependencies.
- Directly exercises FrankenAggregates' strongest M0 invariants: exact rational wet/dry mass conservation (`G-BASIS-1`), immutable original-vs-rebill custody history (`INT-SLICE-003`), typed absences for missing lab coverage (`INV-DATA-6`), and `World` vs `Contract` measurand separation (`§8.4`).
- Concrete, auditable, fast feedback loop (observable weekly at a single quarry without touching customer prices or plant PLCs).

## Decision Specification (`ADR-STUDY-01`)

| Field | Specification |
|---|---|
| **Unit of decision** | One `(SITE_ID, LOT_ID, PRODUCT_CODE)` weekly shipment cohort at a single partner quarry |
| **Actionable human choices** | (1) Trigger targeted ASTM C566 moisture retest when lab coverage expires or diverges from wet-basis assumption; (2) Trigger scale tare/calibration check when `scale` vs `tickets` or `plant_historian` drift exceeds tolerance; (3) Review unclosed `CORRECTED_REBILL` / `CREDIT_ADJUSTMENT` ticket deltas before monthly AR close |
| **Measurand families (`§8.4`)** | `World`: reconciled dry short tons + water mass (`MassBasisPair` at scale house); `Contract`: net billed pay short tons and credit-memo dollar adjustments in `ar` |
| **Baseline / Null hypothesis** | Existing site weekly reconciliation catches the same moisture-coverage gaps, tare drifts, and unclosed ticket-to-AR discrepancies with no reduction in unexplained ton variance or post-close credit adjustments |
| **Pre-committed metrics** | (a) Share of shipped tonnage covered by an in-window qualified moisture `ConversionCard`; (b) count and short-ton magnitude of unresolved `tickets <-> scale <-> ar` discrepancies identified prior to month-end close; (c) time-to-detection (days) from scale/lab anomaly to human sign-off |
| **Evaluation design & ceiling** | Phase 1 (first 90-day retrospective + 4 weekly Shadow drops): **Observational Concordance** only (cannot claim causal value). Phase 2 (if operator opts in): pre-registered **Operator-Run Study** comparing flagged vs unflagged weeks/lots; ceiling limited strictly to that narrow operational effect (`§24.8`) |
| **What would kill this decision** | (1) Export latency exceeds weekly close window (`first_available` too stale to act); (2) Lab moisture samples cannot be joined reliably to shipped `LOT_ID` (join-key coverage < 70%); (3) Observed ticket/scale/AR variance is already near zero (< 0.1% of shipped tonnage), leaving insufficient economic signal to justify operational effort |
