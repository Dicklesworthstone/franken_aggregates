# GATE-ACCT-01 M0 Known-Answer Fixtures (`KAT-AGG-01..15`, `KAT-AGG-18`)

FACT (ADR-VERIFY-04, BD-021.01 / `fq-0c6`): Every expected value in the 16 fixture files
`kat-agg-01.toml` through `kat-agg-15.toml` and `kat-agg-18.toml` is derived directly from
`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §25.8, §25.4, §17.4, R4 §3.10
(`planning/research/R4_franken_accounting_and_aggregates_pack.md:824-931`), B8 §3.4, X7 §2,
and the lead's ADJ rulings (`ADJ-X7-3/4/7/9`, `ADJ-E1-29`). Expected values are NEVER
regenerated from candidate implementations.

## Roster (16/16 Required, Exact Order)

1. `kat-agg-01.toml` — Gross/net freight, CA floored excess, Reg. 1628 (c)(5)/(c)(7), TX authority rounding
2. `kat-agg-02.toml` — Joint relative sales value, physical units, screenings NRV write-down, by-product NRV
3. `kat-agg-03.toml` — Normal absorption, abnormal idle cost, in-band full absorption, no-overallocation cap
4. `kat-agg-04.toml` — Survey dual arithmetic (exact `22000/1653` vs literal `$13.309`) and no-plug `SurveyPostingGate`
5. `kat-agg-05.toml` — Production vs development stripping and phase identity
6. `kat-agg-06.toml` — Prospective depletion across July 1 QP reserve revision and units-produced inventory schedule
7. `kat-agg-07.toml` — IRC §613 percentage depletion (5%, 14% non-aggregate predicate, 50% cap, cost floor, CFR worked example)
8. `kat-agg-08.toml` — Exact ARO layers, year-5 upward revision, cumulative-difference posting, posted-drift & flat-charge controls
9. `kat-agg-09.toml` — Minimum royalty, advance 1710, eligible recoupment within 3-year window
10. `kat-agg-10.toml` — Volume rebate threshold provision and Q3 cumulative catch-up reversal
11. `kat-agg-11.toml` — Lot-following intercompany transfer elimination invariant across `$10`/`$20`/`$30` transfer prices
12. `kat-agg-12.toml` — Outlet-constrained excess stockpile with declared policy reserve parameter
13. `kat-agg-13.toml` — PPA gross DTL, conditional ARO DTA, net DTL, goodwill, parity control
14. `kat-agg-14.toml` — Vulcan FY2025 joint issuer rounding consistency interval `[997070/4397, 102734/453)` and fixed-numerator diagnostic
15. `kat-agg-15.toml` — MN/OH severance rate arithmetic and distinct statutory triggers (`FirstOfTransportOrSale`, `FirstOfStockpileSaleRemovalOrUse`, contiguous footprint, reversal/replay, hold on unknown imposition)
16. `kat-agg-18.toml` — Survey Gaussian estimate revision (`9,900 st`, SD `353.55 st`, `z = -0.283`) vs residual attribution (`AnomalyUnattributed`, `UnresolvedMonitor`) and `alpha`-invariance

## Independent Oracle Reproduction (`oracle_outputs.json`)

```bash
TMPD="$(mktemp -d /tmp/fquarry_oracle_XXXXXX)"
cp planning/brenner/deliverables/scripts/b8_money_checks.py \
   planning/brenner/deliverables/scripts/x7_agy2_b8_audit.py "$TMPD/"
python3 -I "$TMPD/b8_money_checks.py" | b3sum --no-names
# -> 94170edeb351befbc9ca1cae550b5506e324c6e2f2e249f2d433c7cd621231f3
python3 -I -c "import importlib.util, sys; s=importlib.util.spec_from_file_location('x7', sys.argv[1]); m=importlib.util.module_from_spec(s); s.loader.exec_module(m); m.arithmetic_and_model_audits()" "$TMPD/x7_agy2_b8_audit.py" | b3sum --no-names
# -> 2ec7bb6ba16352dc0de3469b03ffafea6835b00c76dadf9a484b657c3c5ea55e
```

Superseded lines in `b8_money_checks.py` (CA unfloored `gross - carrier`, KAT-AGG-04 literal-only,
KAT-AGG-14 fixed-numerator-only, MN extraction trigger in B8 §6.4) are recorded as superseded
diagnostics in `oracle_outputs.json`; fixtures follow the plan and ADJ rulings.
