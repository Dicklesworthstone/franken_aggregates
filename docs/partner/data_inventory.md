# Data Inventory — Seven Operator Export Families (`§6.5`, `WP-31`)

**Label:** DESIGN (`ADR-DATA-05`, `ADR-CORE-01`, `INV-P2`, `INV-DATA-4`).
All example files live under `docs/partner/examples/` and are **100% synthetic** (`synthetic: true`). Every inbound export file parses strictly through `ImportQuarantineRegion` under its registered `FMT-DIALECT-1` row in `registries/dialects.toml` (`fquarry data quarantine --file <p> --dialect <id> --source <id> --emit-report --check-pii`).

## Family Inventory

| # | Family | Synthetic Source ID | Dialect ID (`FMT-DIALECT-1`) | Native Unit | Mass / Price / Metric Basis | CRS | Structural Subtotal Rule | Dropped Contact Columns (`pii_drop_columns`) | Suppression Tokens | Free-Text `Untrusted<Text>` Columns |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Scale / Custody Tickets | `synthetic.partner.tickets` | `synthetic_partner_tickets_v1` | `st` | `as_weighed_wet_short_tons_synthetic` | `none` | `structural_summary_section` | `CONTACT_REF_DROP` | `NA`, `W`, `SUPPRESSED` | `DISPATCH_NOTE` |
| 2 | Scale House Weighments | `synthetic.partner.scale` | `synthetic_partner_scale_v1` | `st` | `as_weighed_wet_short_tons_synthetic` | `EPSG:4326` | `none` | `CONTACT_REF_DROP` | `NA`, `W` | `SCALE_NOTE` |
| 3 | Plant Historian / Belt Scales | `synthetic.partner.plant_historian` | `synthetic_partner_plant_historian_v1` | `st` | `belt_scale_wet_short_tons_synthetic` | `none` | `structural_summary_section` | `[]` | `NA`, `W` | `HISTORIAN_NOTE` |
| 4 | Quality / Lab Tests | `synthetic.partner.lab` | `synthetic_partner_lab_v1` | `pct_bp` | `oven_dry_moisture_and_gradation_synthetic` | `none` | `none` | `[]` | `NA`, `W` | `LAB_NOTE` |
| 5 | Maintenance & Downtime | `synthetic.partner.maintenance` | `synthetic_partner_maintenance_v1` | `minutes` | `equipment_downtime_minutes_synthetic` | `none` | `none` | `[]` | `NA`, `W` | `MAINT_NOTE` |
| 6 | Commercial Quotes (Placeholder Only) | `synthetic.partner.quotes` | `synthetic_partner_quotes_v1` | `synthetic_cents_per_st` | `fob_plant_synthetic_placeholder` | `none` | `none` | `CONTACT_REF_DROP` | `NA`, `W`, `SUPPRESSED` | `QUOTE_NOTE` |
| 7 | Accounts Receivable / Invoices | `synthetic.partner.ar` | `synthetic_partner_ar_v1` | `synthetic_cents` | `invoice_extended_synthetic_placeholder` | `none` | `structural_summary_section` | `CONTACT_REF_DROP` | `NA`, `W`, `SUPPRESSED` | `AR_NOTE` |

## Basis & Separation Rules

1. **No implicit basis conversions (`ADR-CORE-01`, `G-BASIS-1`):** `tickets.csv` and `scale.csv` carry as-weighed wet short tons (`as_weighed_wet`). Converting wet tons to oven-dry tons requires an explicit qualified `ConversionCard` derived from `lab.csv` (`ASTM-C566` / basis-tagged water-per-wet-mass or water-per-dry-mass fraction).
2. **No silent zero-coercion (`INV-DATA-6`, `FQUARRY-REF-254`):** Missing belt-scale readings (`plant_historian.csv`), pending lab tests (`lab.csv`), and withheld quote cells (`quotes.csv`) carry explicit suppression markers (`NA`, `W`) and MUST stay typed `Absence`, never coerced to `0`.
3. **Original records immutable (`INT-SLICE-003`):** Corrected weighments and rebills (`SYN-TKT-0002`, `SYN-INV-0001` credit line) append explicit adjustment records while keeping the original custody ticket and invoice charge intact.
4. **Structural subtotals only (`ADR-DATA-05`):** Batch summary rows are excluded strictly via `ROW_KIND = SUMMARY` (`structural_summary_section`), never by substring matching `"total"` against text fields (notice `SYN-TKT-0003` contains `"total-yield"` in `DISPATCH_NOTE` and remains `Accepted`).
5. **No real personal data or real prices:** `CONTACT_REF_DROP` carries purely synthetic non-personal sentinel tokens (`XQK9*`) to exercise column stripping and residual scanning (`FQUARRY-REF-265`). `SYNTHETIC_CENTS_PER_ST` and `SYNTHETIC_EXTENDED_CENTS` are round synthetic placeholders (`1000` cents = `$10.00/st`), not real market quotes or invoices.
