# GATE-CAP-01 M0 Known-Answer Fixtures (E020 Finite-Life DCF & Day-Zero Mutation)

FACT (ADR-VERIFY-04, BD-021.02 / `fq-7el`): Every expected value in the four fixture files under
`crates/fquarry-verify/fixtures/known_answers/gate-cap-01/` is derived independently from
`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §26.8, §26.4–§26.6, `MOR_CASE.md:1365` (E020),
`planning/brenner/analyses/B8_money_capital_reserves.md:159-164` (B8 §3.4),
`planning/brenner/analyses/X7_agy2_on_B8.md` (§2.4 item 11), and lead rulings `ADJ-X2-3` and
`ADJ-X7-6`. Expected values are NEVER regenerated from candidate implementations.

## Fixture Inventory & Stage Roster

Registered stage expected roster (`OperatingCharacteristic::Deterministic`, ADR-VERIFY-02):
1. `e020-dcf.toml` — E020 finite-life quarry DCF: `17275431370605957218677/165999517446400000000` `$M` (`$104.07M`, `$104,069,166.20`).
2. `e020-land.toml` — Compatible year-10 `$15M` land disposition: land PV `150000000000/25937424601` (`+$5.78M`), total `18235431370605957218677/165999517446400000000` (`$109.85M`, `$109,852,315.54`).
3. `e020-day-zero-mutation.toml` — Labelled day-zero capex omission diagnostic (`ADJ-X2-3`; NEVER the unmutated answer): `18935426545069957218677/165999517446400000000` (`$114.07M`, `$114,069,166.20`), plus recorded land-plus-mutation diagnostic `19895426545069957218677/165999517446400000000` (`$119.85M`, `$119,852,315.54`).

Mutated and diagnostic controls (`OperatingCharacteristic::Deterministic.mutated_controls`):
- `mutation-drop-closure` (from `e020-dcf.toml`): dropping year-10 `-$8M` closure yields `17787431370605957218677/165999517446400000000` (`$107.15M`, `$107,153,512.52`), refusing `FQUARRY-REF-439` (exit `8`) against the unmutated E020 answer (`INV-CAP-1`).
- `mutation-move-day-zero` (from `e020-dcf.toml`): moving `-$10M` from year 0 to year 1 yields `17426340022829957218677/165999517446400000000` (`$104.98M`, `$104,978,257.11`), refusing `FQUARRY-REF-439` (exit `8`) against the unmutated E020 answer (`INV-CAP-1`).
- `ranking-diagnostic` (`b8-terminal-vs-rail-diagnostic.toml`): Terminal `[-8, 3, 3, 3, 3, 2]` (`$2.75M` raw NPV, `$0.7258M/yr` EAA, `0.3439` NPV/capex) vs Rail yard `[-15, 0, 0, 6, 6, 6, 6, 4]` (`$2.77M` raw NPV, `$0.5692M/yr` EAA, `0.1847` NPV/capex; Expand `[-12, 0, 5, 5, 5, 5, 2]` `$3.54M` comparison only). Terminal leads Rail yard by `27.5%` exact (`907315732677/3296658455185`) under EAA; project ranking refuses **`FQUARRY-REF-440` (exit `4`)** until common service, closure, and repeatability basis is supplied (`X7 §2.4`, `ADJ-X7-6`, `§26.6`).

## M0-to-M4 `CapitalCandidate` Dated-Flow Mapping Note (DESIGN, §26.4 / BD-047)

At M0, persisted `CapitalCandidate` and `fquarry-capital` do not exist yet (M4, `GATE-CAP-02`, `BD-047`).
To ensure M0 fixtures map mechanically onto M4's `CapitalCandidate` without changing any valuation semantics (`INV-CAP-1`):

| M0 Fixture Field (`fquarry.gate_cap_01.fixture.v1`) | M4 `CapitalCandidate` Field (§26.4, `fquarry-capital`) | Notes |
|---|---|---|
| `[[dated_cash_flows]]` (`scope = "DayZeroDevelopment"`, `"OperatingAndSustaining"`) | `external_cash: DatedCashFlowRef` | Each dated cash flow retains its explicit `year` (`0..=10`), sign, scope tag, and canonical `ExactRatio` amount in `$M` (no implicit date shifting or netting across years). |
| `[[dated_cash_flows]]` (`scope = "OperatingSustainingAndClosure"` closure leg `-$8M` at year 10; `scope = "TerminalLandDisposition"` `+$15M` at year 10) | `terminal: ClosureAndLandDispositionRef` | Closure (`year_10_closure_m`) and compatible land disposition (`year_10_land_cash_m`) are carried separately from recurring operating flows so omitting closure or substituting incompatible land triggers `INV-CAP-1` controls. |
| `discount_convention` (`EndYear`), `discount_rate` (`1/10`), `growth_basis` | Valuation basis header bound by `G-CAP-1` | Missing or mismatched convention/basis refuses `FQUARRY-REF-440` (exit `4`) prior to arithmetic. |
| `common_service_basis_supplied`, `closure_basis_supplied`, `repeatability_basis_supplied` (`b8-terminal-vs-rail-diagnostic.toml`) | Portfolio / option-ranking common-basis predicate (`G-CAP-1`, `INV-CAP-1`) | Ranking unequal-life alternatives (`Terminal` 5 yr vs `Rail yard` 7 yr) remains refused with `FQUARRY-REF-440` (exit `4`) until all three predicates hold. |

## Independent Oracle Reproduction (`oracle_outputs.json`)

```bash
TMPD="$(mktemp -d /tmp/fquarry_cap_oracle_XXXXXX)"
cp planning/brenner/deliverables/scripts/b8_money_checks.py \
   planning/brenner/deliverables/scripts/x7_agy2_b8_audit.py "$TMPD/"
python3 -I "$TMPD/b8_money_checks.py" | grep '^DCF (USD M)' | b3sum --no-names
# -> 4129b6d3a233e7c84e3c70331c2b029032e4eca87ccf84524dc9f427f93511cf
```
