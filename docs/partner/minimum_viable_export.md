# Minimum Viable Export (`MVE`) Specification (`WP-31`, `§6.5`)

**Label:** DESIGN (`OPEN-PROG-2`, `OPEN-DATA-6`).
An operator does **not** need to export its entire ERP or SCADA archive to evaluate FrankenAggregates in read-only `Shadow` mode. The Minimum Viable Export (`MVE`) defines the smallest self-consistent weekly export slice that supports end-to-end custody reconciliation and the first measurable decision.

## Tier-A Mandatory Tables (Minimum Viable Pilot Cut)

| Family | Required Columns | Minimum History & Cadence | Why Required |
|---|---|---|---|
| `tickets` | `ROW_KIND`, `SITE_ID`, `SHIFT_ID`, `TICKET_ID`, `SCALE_EVENT_ID`, `LOT_ID`, `PRODUCT_CODE`, `CUSTOMER_ACCOUNT_ID`, `QUOTE_ID`, `INVOICE_ID`, `NET_WET_ST`, `MOISTURE_BASIS_TAG`, `STATUS_FLAG` | 90 calendar days historical + weekly append-only delta | Primary outbound custody ledger and rebill audit trail |
| `scale` | `ROW_KIND`, `SITE_ID`, `SHIFT_ID`, `SCALE_EVENT_ID`, `TICKET_ID`, `EQUIPMENT_ID`, `GROSS_WET_ST`, `TARE_ST`, `NET_WET_ST`, `EVENT_EPOCH_UTC_NS` | Matching 90-day window + weekly delta | Verifies physical weighment conservation (`gross - tare = net`) and scale-house timing |
| `lab` | `ROW_KIND`, `SITE_ID`, `SHIFT_ID`, `LOT_ID`, `PRODUCT_CODE`, `SAMPLE_ID`, `TEST_METHOD_ID`, `MOISTURE_WET_BP`, `PASSING_NO200_BP`, `STATUS_FLAG` | Matching 90-day window + weekly delta | Supplies qualified moisture basis (`G-BASIS-1`) and gradation spec eligibility |
| `ar` | `ROW_KIND`, `SITE_ID`, `INVOICE_ID`, `TICKET_ID`, `QUOTE_ID`, `CUSTOMER_ACCOUNT_ID`, `BILLED_ST`, `SYNTHETIC_EXTENDED_CENTS` (or tenant-granted `EXTENDED_CENTS`), `ADJUSTMENT_KIND`, `STATUS_FLAG` | Matching 90-day window + weekly delta | Connects custody mass (`World`) to contract pay quantity (`Contract`) and credit adjustments |

## Tier-B Optional Value-Add Tables (Recommended, Non-Blocking)

- **`plant_historian`** — Belt-scale tonnage, run minutes, and kWh per `EQUIPMENT_ID` and `LOT_ID` for stockpile yield variance and energy intensity reconciliation.
- **`maintenance`** — Downtime minutes, scale calibration checks, and safety holds (`FQUARRY-REF-305`) per `EQUIPMENT_ID`.
- **`quotes`** — Strictly FOB/delivered basis-tagged contract terms (`OPEN-PROG-1` pricing counsel gate applies; omitted completely if pilot is physical-yield-only!).

## Explicit Non-Requirements & Fail-Closed Default

- **No live DB connection, API token, or write access required.** Flat UTF-8 CSV drops over an owner-approved encrypted transfer channel suffice.
- **No personal identifiers required.** Customer accounts are anonymized (`CUSTOMER_ACCOUNT_ID`) before export; any incidental contact columns are stripped by `ImportQuarantineRegion`.
- **Fail-closed default (`KILL-PROG-SHADOW`):** Without an executed written grant (`OPEN-DATA-6`), zero operator data are imported; FrankenAggregates continues on `Synthetic` gym and `Replay` physical lanes without degradation.
