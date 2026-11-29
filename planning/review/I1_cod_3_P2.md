# Round 1 integration — cod_3, P2

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R1-agy_2-01 | agree | §§8–9, 12–13 now define the typed claim projection, cut, quantity and money bases, kernel controls and leaf wire DTOs. A claim can carry typed absence without a dummy value. The exact KAT-04 chain and literal input reproduced −$12,510.59 and −$12,510.46. |
| R1-agy_2-02 | partial | Kept §34's published `claim explain --ref` as canonical, with `why`, `--id` and §23's single positional reference accepted by the same route. Added lane-specific `forecast due --lane L` while retaining §33's `forecast lanes` discovery for an unavailable lane reference. Distinguished claim conflict (203), structural ledger conflict (231) and stale Sim basis (302), with 306 retained for conflicting identity reuse. |
| R1-agy_2-03 | agree | Added CRS, datum, grid, transform, validity, error and certificate fields to FMT-GEO-1. Specified WP-08's M0 oracle and WP-15's M1 consumption when admitted. The existing §45.3 Geo capability row governs without creating a milestone exit. |
| R1-agy_2-04 | partial | Completed forecast registration and reproduced the exact 2,000-trial cutoffs (80/76) and pass rates. Kept .05 as this stage's ceiling. The verified .07 calculation is a separate sizing sensitivity, with no credit toward the .05 claim. Failure leaves GATE-FCST-02 descriptive under its capability row. |
| R1-agy_2-05 | partial | Added frame version, length, checksum, disposition and phase, with the existing §33 transition identity supporting partial effects and corrections. Separated M0 standalone claim/ledger fixtures from M1 signed/deployed checks. M0 witness preparation stays under GATE-AUTH-04, named-target GATE-LEDGER-02 stays at M1, and INT-AS-001 retains its own stage rows. |
| R1-agy_2-06 | agree | Replaced unaudited and process-history references with checked canonical MOR IDs. C086 supports the datum-aligned method and independent site-method qualification still governs its application. |

- **Wholeheartedly agree** — R1-agy_2-01, R1-agy_2-03 and R1-agy_2-06.
- **Somewhat agree** — R1-agy_2-02, R1-agy_2-04 and R1-agy_2-05.
- **Disagree** — None of the assigned changes in full.

ADJ-R1-1 governs the routing seam. Recomputed both the 42,750-to-42,500 lb tie and the 55,333⅓-to-55,500 lb
round-up. ADJ-R1-2 governs stage treatment and separate fallback receipts. ADJ-R1-3 preserves all five
verdicts and requires an independent verifier's passing rerun for stage credit.

The register generator reported zero problems. Draft assembly found all 48 sections and 10 appendices with
no diagnostics. P2 has 41 subsections and a maximum line width of 118 columns. The review dispositions cover
only the six P2 changes.
