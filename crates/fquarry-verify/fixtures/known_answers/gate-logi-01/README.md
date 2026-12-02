# GATE-LOGI-01 M0 Known-Answer Fixtures (`KA-AGG-06`, `KA-AGG-08`, `KA-AGG-38`)

FACT (ADR-VERIFY-04, BD-021.12 / `fq-87d`): Every expected value in the seven fixture files under
`crates/fquarry-verify/fixtures/known_answers/gate-logi-01/` is derived independently from
`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §22.8 (lines 6274–6290), §22.5 (`INV-LOGI-3`),
§32.9 (`PX-AGG-18`), and the pinned DR1 source cut (`deep-research-results-chatgpt.md`, lines 156,
337, and 340; BLAKE3-256 `e771645fec89df81ccd8910fa5393069fb5dc75bf6119545d4b0d31f7d41f3e8`).
DR1 is unverified secondary material; these are synthetic decision fixtures re-derived on an
explicit payable short-ton (`st`) basis (`ADJ-X2-3`), never facts about any quarry.

## Stage Roster (7 Positive/Mutation Fixtures)

1. `ka-agg-06.toml` — Rail-yard landed cost (`12 + 1.20 + 8 + 3.20 + 6 = 152/5 = $30.40/st`) vs remote direct truck (`12 + 23 = $35.00/st`) vs local quarry (`$28.00/st`); rail beats remote truck by `$4.60/st` (`23/5`), local beats rail by `$2.40/st` (`12/5`).
2. `ka-agg-06-tie.toml` — Local at `$30.40/st` ties rail exactly (`PreferSourceOrder` -> local `$30,400.00`); at `$30.41/st` rail is strictly cheaper by `$0.01/st`.
3. `ka-agg-06-caps.toml` — Plan §22.8 DESIGN cap quantities on `1,000` payable st demand: uncapped (`$28,000.00`), local cap `600` (`600 local + 400 rail = $28,960.00`), local cap `600` + rail cap `300` (`600 local + 300 rail + 100 remote truck = $29,420.00`).
4. `ka-agg-08.toml` — Affiliate sourcing gain: `(26 - 12) - (23 - 12) = 14 - 11 = +$3.00/st` (`3/1`), zero external cash from intercompany transfer (`INV-LOGI-3`).
5. `ka-agg-08-transfer-mutation.toml` — Transfer-price invariance across `$12`, `$15` (`$3/$11`), `$23`, `$25` (`$13/$1`), and `$26/st` (`sum = $14/st`, consolidated gain `+$3.00/st`), plus gross/net presentation invariance (`PX-AGG-18`).
6. `ka-agg-38.toml` — Annual yard break-even: `$3,000,000/yr / $4.00/st = 750,000 st/yr`.
7. `ka-agg-38-throughput-period.toml` — Plan §22.8 DESIGN throughput & period mutations: `4Q - 3,000,000 $/yr` -> `-$600,000.00/yr` at `600,000 st/yr`, `$0.00/yr` at `750,000 st/yr`, `+$600,000.00/yr` at `900,000 st/yr`; monthly basis `$250,000/month` and `62,500 st/month`.

## Registered Controls (`OperatingCharacteristic::Deterministic.mutated_controls`)

- Basis negatives (`FQUARRY-REF-102`, exit `3`):
  - `basis-metric-tonne-unconverted`: metric-tonne component without registered `0.90718474` (`45359237/50000000`) conversion.
  - `basis-wet-unconverted`: as-weighed wet component without registered moisture conversion.
  - `basis-fob-vs-delivered`: comparing a delivered price against an FOB price without the freight leg.
  - `basis-annual-vs-monthly`: mixing an annual fixed cost with a monthly throughput without period conversion.
- Ratio negative (`FQUARRY-REF-104`, exit `3`):
  - `ratio-invalid-or-overflow`: zero denominator, non-positive margin, or `i128` ratio overflow.
- Input-identity negative (`FQUARRY-REF-439`, exit `8`):
  - `mutation-b5-input-swap`: B5:134 decomposition (`$14.50 + $10.50 + $3.00 + $2.40 = $30.40/st`) matches printed total but differs from DR1:337 inputs and fails the inputs-digest check.

## Scope Boundary (M0 vs M2)

This M0 stage freezes only the DR1/plan §22.8 arithmetic and controls in `fquarry-verify::known_answers::logi`.
`fquarry-market::logistics` (M1) and `fquarry-logistics` / `FA-2` rail-yard replay (M2, `BD-045.02`, `KILL-LOGI-FIRM`) are NOT created here.
