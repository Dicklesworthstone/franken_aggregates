# Join-Key Map Across the Seven Operator Export Families (`§6.5`, `WP-31`)

**Label:** DESIGN (`ADR-DATA-05`, `INV-P2`, `INV-P8`).
Every join key below is mechanically verified against `docs/partner/examples/*.csv`: every key listed for an export family MUST exist as a column in that file, and every non-summary foreign-key value MUST resolve in its parent export table.

## Join-Key Resolution Matrix

| Join Key | Canonical Owner Family | Resolved Across Export Families | Cardinality / Semantics | Synthetic Example Values |
|---|---|---|---|---|
| `SITE_ID` | Site registry (all 7 families) | `tickets`, `scale`, `plant_historian`, `lab`, `maintenance`, `quotes`, `ar` | 1:N quarry/plant facility identifier; never merged across sites without explicit support roll-up | `SYN-SITE-01` |
| `SHIFT_ID` | Operations calendar | `tickets`, `scale`, `plant_historian`, `lab`, `maintenance` | Site-calendar shift window (explicit timezone + DST fold bound to `SiteCalendar`) | `SYN-SHIFT-20260115-D1`, `SYN-SHIFT-20260115-D2` |
| `TICKET_ID` | `tickets` | `tickets`, `scale`, `ar` | 1:1 to `scale` weighment event; 1:N to `ar` (original charge + credit/rebill adjustments) | `SYN-TKT-0001`, `SYN-TKT-0002`, `SYN-TKT-0003` |
| `SCALE_EVENT_ID` | `scale` | `scale`, `tickets` | 1:1 custody weighment event linking physical scale mass to dispatch ticket | `SYN-SCL-0001`, `SYN-SCL-0002`, `SYN-SCL-0003` |
| `LOT_ID` | `plant_historian` | `plant_historian`, `lab`, `tickets` | Production lot / stockpile batch linking belt throughput, lab moisture/gradation, and outbound shipments | `SYN-LOT-101`, `SYN-LOT-102` |
| `PRODUCT_CODE` | Product catalog | `tickets`, `plant_historian`, `lab`, `quotes` | Standardized gradation / product code (e.g., synthetic #57 stone, synthetic base course) | `SYN-PROD-57`, `SYN-PROD-BASE` |
| `EQUIPMENT_ID` | `maintenance` | `maintenance`, `scale`, `plant_historian` | Fixed plant / scale asset ID linking downtime & calibration logs to belt output and weighments | `SYN-EQ-SCALE-1`, `SYN-EQ-CRUSH-1`, `SYN-EQ-CONV-1` |
| `QUOTE_ID` | `quotes` | `quotes`, `tickets`, `ar` | Contract/quote identifier binding explicit price basis (`FOB_PLANT` vs delivered) and validity window | `SYN-QTE-01`, `SYN-QTE-02` |
| `INVOICE_ID` | `ar` | `ar`, `tickets` | Billing document linking shipped custody tickets to billed revenue and credit memos | `SYN-INV-0001`, `SYN-INV-0002` |
| `CUSTOMER_ACCOUNT_ID` | Tenant anonymized account map | `quotes`, `tickets`, `ar` | Opaque tenant-scoped pseudonymous account ID (no personal names, addresses, or contacts) | `SYN-ACCT-A`, `SYN-ACCT-B` |

## Required Cross-Family Join Paths

1. **Custody-to-Cash Path (`INT-SLICE-002` / `INT-SLICE-003`):** `scale.SCALE_EVENT_ID -> tickets.SCALE_EVENT_ID`, `tickets.TICKET_ID -> ar.TICKET_ID`, `tickets.QUOTE_ID -> quotes.QUOTE_ID`.
2. **Wet-to-Dry Moisture Qualification Path (`G-BASIS-1`):** `tickets.(SITE_ID, LOT_ID, PRODUCT_CODE) -> lab.(SITE_ID, LOT_ID, PRODUCT_CODE)` bound by an explicit half-open `ConversionCard` validity interval and method edition.
3. **Throughput & Calibration Path:** `plant_historian.(SITE_ID, SHIFT_ID, EQUIPMENT_ID) -> maintenance.(SITE_ID, SHIFT_ID, EQUIPMENT_ID)` and `scale.(SITE_ID, SHIFT_ID, EQUIPMENT_ID) -> maintenance.(SITE_ID, SHIFT_ID, EQUIPMENT_ID)`.

## Forbidden Joins

- **No PII joins (`FQUARRY-REF-265`):** Columns in `pii_drop_columns` (`CONTACT_REF_DROP`, driver phone/name, customer contact email) are stripped inside `ImportQuarantineRegion` and never enter any join key.
- **No competitor or cross-tenant joins (`INV-P8`, `ANTI-7`, `FQUARRY-REF-460`, `FQUARRY-REF-701`):** A tenant's `CUSTOMER_ACCOUNT_ID`, `QUOTE_ID`, or `TwinCalibration` never joins against another tenant, public twin tables, or non-public rival pricing.
- **No unbridged basis joins (`ADR-CORE-01`):** `tickets.NET_WET_ST` (`World` custody mass) and `ar.BILLED_ST` (`Contract` pay quantity) must never be conflated as the same measurand family without explicit reconciliation.
