# `GATE-DISP-01` M0 Known-Answer Fixtures (`BD-021.10` / `fq-9sq`)

All eight fixtures in this directory are **synthetic** decision fixtures (`synthetic = true`,
`world = "Sim"`) re-derived independently from their DR1/DR2 source lines (`ADJ-X2-3`,
`ADR-VERIFY-04`) with exact rational arithmetic and single-boundary `HalfEven` cent rounding
(`ADR-CORE-02`).

## Pinned Source Cuts (Read as Fixture Inputs Only)

| Label | Tracked File | BLAKE3-256 Digest | Lines |
|---|---|---|---|
| DR1 | `deep-research-results-chatgpt.md` | `e771645fec89df81ccd8910fa5393069fb5dc75bf6119545d4b0d31f7d41f3e8` | `138–141` (`KA-AGG-13`), `342` (`KA-AGG-10`) |
| DR2 | `deep-research-results-chatgpt-jeprompt.md` | `d7d4f5997746201d6263933e245eade03a1564f1ea736d60aa23c0fc9bb12bd5` | `142` (`KA-AGG-12`) |

## Fixture Roster

| File | Case ID | Coverage |
|---|---|---|
| `ka-agg-12.toml` | `KA-AGG-12` | True-cycle haul cost on DR2:142 24 st basis (`275/56 = $4.91`, `1265/168 = $7.53`, `715/56 = $12.77`, cycles `15/14, 23/14, 39/14` h, slope `11/42` $/st/mi) |
| `ka-agg-12-mut-25st.toml` | `KA-AGG-12-MUT-25ST` | Mutated 25 st payload basis (`33/7 = $4.71`, `253/35 = $7.23`, `429/35 = $12.26`), rejected as a different fixture vs KA-AGG-12 (`FQUARRY-REF-439`, exit `8`) |
| `ka-agg-13.toml` | `KA-AGG-13` | Gross wait cost on DR1:138–141 (`$20.00/load`, `$0.80/st`), fixed-rate `$0` producer savings (`G-DISP-1`, `ADR-HAUL-02`), evidenced paid-hour cap (`<= $0.80/st` on dated paid event) |
| `ka-agg-13-mut-missing-payer.toml` | `KA-AGG-13-MUT-MISSING-PAYER` | Missing haul term/payer refuses cash analysis (`FQUARRY-REF-433`, exit `4`) while physical `$0.80/st` gross wait cost still reports |
| `ka-agg-13-mut-input-swap.toml` | `KA-AGG-13-MUT-INPUT-SWAP` | X2 row 20 input-digest swap (`12 min @ $100/h, 25 st` -> identical `$20.00/load` & `$0.80/st`), rejected via bound `inputs_digest` (`FQUARRY-REF-439`, exit `8`) |
| `ka-agg-10.toml` | `KA-AGG-10` | Dispatch pilot DR1:342 (`80,000` loads/yr, `2,000,000` st conserved, `$880k` time + `$200k` leakage − `$600k` opex = `$480k/yr` net, payback `5/2 = 2.5 yr`, breakeven `c > 5/11`) |
| `ka-agg-10-mut-zero-capture.toml` | `KA-AGG-10-MUT-ZERO-CAPTURE` | Zero carrier capture (`c = 0`): recurring net `-$400,000/yr`, payback fails |
| `ka-agg-10-mut-offsite-staging.toml` | `KA-AGG-10-MUT-OFFSITE-STAGING` | `PX-AGG-08` / `ADR-DISP-01` off-site staging shift: zero capture (`-$400,000/yr`), cohort retained from first required staging (`INV-DISP-3`) |

## M0 vs M1 Scope Boundary

Covers **M0 exit** (`WP-10 / BD-021.10`) only. Deployed M1 dispatch (`fquarry-market::dispatch`,
split `35 + 25` dry st reservation/fulfilment, cube-out/trim-back/reweigh, `KA-AGG-18/19` ATP)
belongs to `BD-035`, and the signed M1 trace belongs to `BD-041`.
