# Proposed Read-Only User Workflow (`§6.5`, `WP-31`)

**Label:** DESIGN (`ADR-AUTH-01`, `ADR-STUDY-01`, `INV-P3`, `§24.8`, `§33.11`).
This workflow assumes an executed read-only grant (`OPEN-DATA-6`) in `Shadow` mode. Until then, the exact same commands run exclusively over synthetic fixtures (`synthetic: true`).

## Weekly Read-Only Shadow Loop

1. **Operator Export Drop (Operator-Initiated):**
   - Once per week (after shift close and AR batch post), the operator exports the Tier-A CSV tables (`tickets`, `scale`, `lab`, `ar`, plus optional Tier-B `plant_historian`, `maintenance`) with anonymized `CUSTOMER_ACCOUNT_ID` and no personal contact fields into the tenant's private drop directory.
2. **Automated Quarantine & Conservation Verification:**
   - The local tenant pipeline runs for each export family:
     ```bash
     fquarry data dialect list --source <source_id> --json
     fquarry data quarantine --file <export.csv> --dialect <dialect_id> --source <source_id> --emit-report --check-pii --json
     ```
   - Any unregistered dialect (`FQUARRY-REF-260`), dropped row (`FQUARRY-REF-261`), zero-coerced suppression (`FQUARRY-REF-254`), or leaked PII token (`FQUARRY-REF-265`) halts ingest immediately before persistence.
3. **Cross-Table Join & Basis Reconciliation:**
   - Join `scale -> tickets -> ar` on `SCALE_EVENT_ID` and `TICKET_ID`, and bind `tickets -> lab` on `(SITE_ID, LOT_ID, PRODUCT_CODE)` with explicit `ConversionCard` moisture intervals (`G-BASIS-1`).
   - Surface three typed exception lists: (a) wet-vs-dry basis drift or unbridged shipments lacking valid lab moisture coverage, (b) gross-minus-tare vs ticket net-weight discrepancies or uncalibrated scale windows, and (c) void/rebill/credit-memo leakage where original and adjusted weights diverge.
4. **Human Decision Review (`DecisionCard` — No Actuation):**
   - The site manager / quality lead reviews a structured `DecisionCard` showing exact reconciled short tons, typed absences, held assumptions, and what evidence would flip the recommendation (`claim explain --show-flip`).
   - **Humans decide and act:** Plant personnel independently execute any scale recalibration, stockpile moisture retest, screen adjustment, or billing review. FrankenAggregates never sends commands to plant or ERP systems (`INV-P3`).
5. **Honest Evaluation & Claim Ceiling (`ADR-STUDY-01`, `§24.8`):**
   - Comparing past shadow flags against observed operator outcomes yields **Observational Concordance** only (not causal operating skill).
   - Claiming a causal improvement requires a pre-registered **Operator-Run Study** with explicit baseline period, pre-committed measurand, and independent `fquarry-verify` audit (`FP-2`).
