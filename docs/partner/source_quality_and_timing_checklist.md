# Source-Quality and Timing Checklist (`§6.5`, `WP-31`)

**Label:** DESIGN (`ADR-TIME-01`, `ADR-DATA-05`, `INV-P2`, `INV-P4`, `INV-DATA-4..6`).
Before admitting any read-only partner cut into `Shadow` (after an executed grant under `OPEN-DATA-6` / `OPEN-PROG-2`), every source export must be checked against the following controls.

## 1. Temporal & Clock Integrity (`§11`, `BD-004`)

- [ ] **Three distinct timestamps captured:** `valid` (when physical activity occurred), `observed_at` (when scale/sensor/lab measured it), and `first_available` (when the export became available to FrankenAggregates), plus `recorded_at` (ledger journal position).
- [ ] **No look-ahead (`first_available >= observed_at`):** Any row claiming availability before observation is refused (`FQUARRY-REF-205`, exit 3).
- [ ] **Site calendar pinned (`SiteCalendar`):** Local shift timestamps (`SHIFT_ID`) map to UTC through an explicit IANA timezone + `tz_revision` + explicit DST `DstFold` (`First`/`Second`) for fall-back hours; unpinned local timestamps are refused.
- [ ] **Export cutoff & completeness attested:** Each drop states its exact extraction watermark (`known_at`) and whether late lab tests, unposted tickets, or open credit memos create `Partial` vs `Verified` cut completeness (`FQUARRY-REF-309` when incomplete).

## 2. Conservation & Schema Integrity (`ADR-DATA-05`, `BD-019.03`)

- [ ] **Registered dialect only:** Every file enters under one `FMT-DIALECT-1` row in `registries/dialects.toml`; unknown dialects refuse `FQUARRY-REF-260` (exit 3).
- [ ] **Zero silent row drops (`FQUARRY-REF-261`, exit 8):** `QuarantineReport` must verify `rows_in == rows_accepted + rows_quarantined + rows_excluded` and `rows_dropped == 0`.
- [ ] **Structural subtotals only:** Batch summary rows are identified structurally (`ROW_KIND = SUMMARY`), never by matching `"total"` in text strings.
- [ ] **Unadjudicated duplicates preserved:** Identical tonnage/time pairs are flagged as duplicate candidates, never silently deduplicated.

## 3. Units, Basis & Absence Honesty (`ADR-CORE-01`, `INV-DATA-6`)

- [ ] **Explicit mass state:** Every tonnage column declares whether it is `AsWeighedWet`, `OvenDry`, or `Ssd` and short ton (`st`) vs metric tonne (`mt`).
- [ ] **Scale tare & calibration checks:** `scale.csv` records `GROSS_WET_ST`, `TARE_ST`, and `NET_WET_ST`, linked to `maintenance.csv` calibration work orders (`CALIBRATION_VERIFY`).
- [ ] **Original tickets & invoices preserved:** Voids, weight corrections, and rebills append linked adjustment rows (`CORRECTED_REBILL`, `CREDIT_ADJUSTMENT`) without mutating original records (`INT-SLICE-003`).
- [ ] **Typed absences never coerced to zero (`FQUARRY-REF-254`, exit 3):** Offline belt sensors (`plant_historian.csv`), pending lab results (`lab.csv`), and withheld commercial cells (`quotes.csv`) use `NA`/`W` tokens, never `0`.

## 4. Confidentiality, PII & Competition Wall (`§21`, `ADR-DATA-03`)

- [ ] **Personal contact stripping & residual scan (`FQUARRY-REF-265`, exit 7):** All driver, dispatcher, and buyer contact columns are dropped on ingest, and a residual `>=3`-char token scan verifies zero leakage into free-text notes (`DISPATCH_NOTE`, `SCALE_NOTE`, `QUOTE_NOTE`, `AR_NOTE`).
- [ ] **Free-text isolation:** All operator notes remain wrapped in `Untrusted<Text>` and are never parsed into commands, SQL, or numbers.
- [ ] **Zero non-public competitor data (`FQUARRY-REF-701`, exit 7):** Any export containing non-public rival prices, rival volumes, or third-party confidential bids is refused at the intake boundary before persistence.
