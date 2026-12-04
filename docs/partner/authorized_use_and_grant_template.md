# Authorized-Use and Read-Only Grant Template (`§6.5`, `WP-31`)

> **IMPORTANT — TEMPLATE ONLY, NOT AN EXECUTED GRANT.**
> This document is a draft framework prepared for the project owner's legal and partner discussions under `OPEN-DATA-6` and `OPEN-PROG-2`. It grants **zero** rights on its own. No tenant or operator data may enter any store, mirror, or repository until an authorized signatory executes a binding written grant (`ADR-AUTH-05`, `FQUARRY-REF-307`). **Only the project owner conducts outward partner contact — never an AI agent.**

**Label:** DESIGN (`OPEN-DATA-6`, `OPEN-PROG-2`, `OPEN-PROG-1`, `NONGOAL-1..3`, `INV-P3`, `INV-P8`).

---

## 1. Parties and Scope (To Be Completed by Owner & Partner Counsel)

- **Data Provider ("Operator"):** `[TO BE COMPLETED OUTSIDE REPOSITORY — NEVER COMMITTED TO GIT]`
- **Authorized Recipient:** Project owner / designated isolated tenant environment (`Shadow` world only)
- **Covered Facilities:** `[LIST OF SITE IDS]`
- **Covered Export Families:** `[SELECT: Tier-A MVE (tickets, scale, lab, ar) / Optional Tier-B (plant_historian, maintenance, quotes — subject to OPEN-PROG-1 counsel clearance)]`
- **Effective Period:** `[START DATE]` through `[END DATE]` (revocable at will by Operator upon written notice)

## 2. Strictly Read-Only Permitted Use

1. **Read-only observational analysis (`Shadow` world):** Operator grants a non-exclusive, revocable, read-only license to ingest specified historical and periodic exports solely to evaluate FrankenAggregates' reconciliation, moisture/yield analytics, and offline `DecisionCard` generation for Operator's own benefit.
2. **Zero actuation (`NONGOAL-1`, `INV-P3`):** FrankenAggregates contains no actuator to any plant PLC, scale house, truck dispatch, quoting, ERP, banking, or filing system. Human Operator personnel review and implement every operational decision.
3. **No advisory warranties (`NONGOAL-2`, `NONGOAL-6`):** Outputs are analytical decision support only and do not constitute legal, tax, engineering, appraisal, geotechnical, reserve/resource disclosure (S-K 1300), or investment advice.

## 3. Strict Isolation, Confidentiality, and Competition-Wall Covenants

1. **Tenant isolation (`ANTI-7`, `FQUARRY-REF-460`):** Operator data, derived aggregates, and fitted `TwinCalibration` parameters remain strictly isolated in Operator's private tenant boundary. They are **never** merged into the public twin, shared with any other tenant, used in public benchmarks, or committed to source control.
2. **Competition wall (`INV-P8`, `FQUARRY-REF-701..704`):**
   - Operator will not provide, and Recipient will refuse to ingest, non-public competitor data (`FQUARRY-REF-701`).
   - FrankenAggregates will never be used for joint pricing, rival tracking, market allocation, signalling, or bid rotation (`FQUARRY-REF-702`).
   - Commercial pricing/quoting analytics remain disabled outside `Sim` until `OPEN-PROG-1` counsel clearance is signed.
3. **Personal data exclusion (`FQUARRY-REF-265`):** Exports omit personal contact fields; any incidental personal fields are stripped in `ImportQuarantineRegion` prior to storage and verified via residual token scanning.
4. **Listed-issuer MNPI discipline (`ADR-AUTH-05`):** If Operator is a publicly traded issuer or subsidiary thereof, all non-public operational exports are classified as `Restricted` and potential MNPI under Recipient's compliance controls until formally cleared by human counsel.
5. **External model / suite licence boundary (`OPEN-LIC-1`, `FQUARRY-REF-269`):** Operator data are never transmitted to any third-party hosted LLM or Restricted-Party API; processing runs strictly on approved local/dedicated infrastructure obeying `ADR-LIC-01`.

## 4. Auditability, Revocation, and Destruction

- Every ingest produces a deterministic `QuarantineReport` (`rows_dropped == 0`) and cryptographic manifest digest.
- Upon termination or written revocation by Operator, Recipient deletes all raw exports, derived caches, and tenant `TwinCalibration` artifacts within `[N]` business days and delivers a written deletion attestation to Operator.
- **Fail-closed default (`OPEN-PROG-2`):** If this grant is not executed or is revoked, FrankenAggregates operates exclusively on `Synthetic` and licensed `Public` lanes (`KILL-PROG-SHADOW`).
