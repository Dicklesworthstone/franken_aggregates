# Round 3 integration log · agy_1 · P3A and P6B

Integrated `planning/review/R3_cod_3_on_P3A-P6B.md` (5 changes), all open `P3A` and `P6B` rows in
`planning/review/SEAMS_OPEN.md` (4 rows), and `P8_lead.md` §§45.1/45.3 exit-fallback tagging (`date moves` vs
`narrow:`) into `planning/plan_parts/P3A.md` and `planning/plan_parts/P6B.md`. All arithmetic was independently
recomputed with `python3 -I`, cross-part types (`ExactRatio`, `EffectTransitionKey`, `CustodyProjectionId`,
`FMT-GEO-1`) and `MOR_CASE.md` rows (`E791`, `E836`, `E839–E842`) were verified directly, and `gen_registers.py`,
`assemble_plan.py --draft --check`, `assemble_plan.py --check`, `audit_surface.py` (0 findings caused by P3A/P6B),
and line-width checks passed cleanly.

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R3-cod_3-01 | agree | Added `ExactCampaignLpWitness` (`lp_input_digest`, `objective_usd: ExactRatio`, `primal: Vec<ExactRatio>`, projecting `ExactRatio` through the §§9.4/12.4 decimal-string codec) and `exact_witness: Option<ExactCampaignLpWitness>` to `CampaignLpSolution` (§16.4), and updated `GATE-PLANT-01` (§16.8) to certify RHS finite-difference sensitivities (`δ = 1` native unit in Cases A–E, `δ = 0.001` in FA-3, both directions incl. Case E, error ≤ `$0.01`/native unit) from exact unrounded objectives before `Money` quantization. |
| R3-cod_3-02 | agree | Rewrote `ADR-TALLY-03` (§17.3) to hold raw readings fixed as observations `y`, fit latent dry mass `d`, water mass `u` and densities under `(y − h(z))ᵀΣ⁻¹(y − h(z))` with exact separate latent dry/water node balances and supported-subspace inversion for singular covariance; updated `GATE-TALLY-01` (§17.8) to assert the constrained empty-pile optimum `(P, S, I₁) = (49798.00499, 50798.00499, 0)` within `0.01 dry st`, exact latent conservation, WLS objective `0.65618177` within `1e-6`, and calibrated constrained null. |
| R3-cod_3-03 | agree | Added `transition_key: EffectTransitionKey` alongside `effect_key: DomainEffectKey` in `CustodyTransferEvent` (§17.4), updated `ADR-TALLY-01` (§17.3), `INV-TALLY-2` (§17.5 & `PART-REGISTERS`), and `GATE-TALLY-01` (§17.8) to key durable custody events on authorized §33 transitions and add the `35 + 25 dry st` split partial-fulfillment control (residuals `25` and `0`, two durable custody events after retry, `40 dry st` remaining after settlement, zero extra debits). |
| R3-cod_3-04 | agree | Split `doj_ftc.cis` tier in §38.8 to `T1 / T3` resolved per document via §E.2, added the federal-vs-state NJ AG (`E791` → `T3`) note in §E.2, replaced the `§F.2` `T2OpenAttribution` row with explicit per-source prose distinguishing `Canada NPRI` (`OGL-Canada`, `E836`) from `StatCan/NRCan` (§E.4, `E839–E842`) and holding `[U]` `Sentinel-2` at `T3IsolatedOrFactsOnly` under §E.1 (also updated the §38.4 `T2OpenAttribution` doc comment from `Copernicus` to `StatCan Open`), and added the `E791` raw-export `FQUARRY-REF-264` control to `§F.4`. |
| R3-cod_3-05 | agree | Added the four concise `*Why:*` rationales to `ADR-DEP-01` (§14.3), `ADR-WASH-01` (§16.3), `ADR-TALLY-02` (§17.3) and `ADR-QUAL-01` (§18.3); verified the other 15 P3A ADRs and all 8 P6B ADRs already state explicit rationales. |

## Assessment

- **Wholeheartedly agree with (`R3-cod_3-01` through `R3-cod_3-05`):**
  - `R3-cod_3-01`: Recomputed in `python3 -I` against `x5_b2_audit.py` §§1–2 (`δ = 0.001`): on the `$4,704` FA-3
    normal-day optimum, `+0.001 h` gives `$4,704.428` (rounded `$4,704.43` → `$430/h` vs exact `$428/h`) and
    `+0.001 m³` gives `$4,704.0032` (rounded `$4,704.00` → `$0/m³` vs exact `$3.20/m³`). Persisting
    `ExactCampaignLpWitness` on the exact LP path prevents valid solvers from failing verification due to cent
    quantization while keeping `Money`/`UnitRate` unchanged downstream.
  - `R3-cod_3-02`: Exact rational recomputation confirms unconstrained `I₁ = −491.77556 dry st` (leaving
    `−491.77556` imbalance if clipped naively), whereas solving constrained `I₁ = 0` (`S = P + 1000`) gives
    `P = 19,969,000/401 = 49,798.00498753`, `S = 20,370,000/401 = 50,798.00498753`, and WLS objective
    `59,204/90,225 = 0.6561817678` with zero conservation residual. Separating fixed raw observations `y` from
    conserved latent masses `(d, u)` fixes a real mathematical error in `ADR-TALLY-03`.
  - `R3-cod_3-03`: Verified directly against `P2.md` §13.4 (`JournalFrame::transition: Option<EffectTransitionKey>`)
    and `P5.md` §33.5 (`PreparedEffect::transition_key: EffectTransitionKey`). Without `EffectTransitionKey` on
    `CustodyTransferEvent`, a second authorized partial (`35 + 25 dry st`) against one `60-st` reservation either
    collides on `DomainEffectKey` or weakens retry deduplication. Merged cleanly with `R3-cod_3-02` in §17.8.
  - `R3-cod_3-04`: Verified against `MOR_CASE.md` (`E791` is NJ AG v. CRH & Arcosa served via NAAG, not a federal
    `17 U.S.C. §105` work; `E836` is NPRI `OGL-Canada`; `E839–E842` combine StatCan Open and NRCan OGL-Canada;
    `Sentinel-2` is `[U]` and defaults to `T3` under §E.1). Closes a concrete `T3` export bypass.
  - `R3-cod_3-05`: All four `*Why:*` sentences are sharp, accurate, and stay within 118 columns.
- **Somewhat agree with:** None.
- **Disagree with:** None.

## Open seams applied (`SEAMS_OPEN.md`) and P8 §45.3 alignment

- **P3A `SEAMS_OPEN.md` row marked `done (I3_agy_1)`:** Added `OrderedCustodyDelta` and `CustodyBinProjection`
  (keyed by `CustodyProjectionId`, consumed by `P3B` §22.4 `TerminalCell::on_hand`) in §17.4 and updated
  `INV-TALLY-1` (§17.5) so custody projections expose ordered intra-window unload/reclaim events, peak occupancy
  including held lots (`CustodyReleaseState`), and compatible `bulk_density_claim` evidence for §22.4 bin caps.
- **P6B `SEAMS_OPEN.md` rows (3) marked `done (I3_agy_1)`:**
  1. *Exact envelope codec (§38.7):* Specified that exact integer quantity, money and rational-ratio components in
     data-lane `FMT-ENV-1` replies use the §§9.4 and 12.4 decimal-string codec.
  2. *Scoped geography (§38.1, §38.4, §38.9):* Added scoped `FMT-GEO-1` producer manifest, lane-certificate
     witness, exact-operand and independent readback checks (`FQUARRY-REF-207` / `206`), and aligned `GATE-GEO-04`
     with `P2` §10.7 and `P8` §45.3 (`1/1` positive, `4/4` artifact negatives, `UnknownUnchecked` blocking firm
     supply, `2/2` scoped-certificate operand mismatches with matching control, and independent M1 readback).
  3. *Forecast intake (§38.9):* Aligned `GATE-FCST-01` table row and controls with `P2` §11.7 and `P8` §45.3
     (independently witnessed original Day-1 capture, commitment-bound exact-byte import, `1/1` positive and `7/7`
     chronology/commitment negatives; missing original capture keeps M0 exit open, evidenced missed-opportunity
     disposition narrows under §11).
- **P8 §§45.1/45.3 exit-fallback consistency:** Tagged all P3A exit gates (`GATE-DEP-01` `none: date moves`;
  `GATE-BLAST-01` M0 `none: date moves`, M1 mixed `date moves` on permit/closure breach / `narrow: KILL-BLAST-FRAG`;
  `GATE-PLANT-01` `none: date moves`; `GATE-PLANT-02` `narrow: KILL-PLANT-PROMOTE`; `GATE-TALLY-01` M0
  `none: date moves`, M1 `date moves (KILL-TALLY-COV)`; `GATE-QUAL-01` `none: date moves`; `GATE-MATDB-01`
  `narrow: KILL-PROG-MATDB`) and all P6B exit gates in §38.9 (`GATE-DATA-01` `date moves (KILL-DATA-LIC)`,
  `GATE-DATA-02` `narrow: hold affected lanes with per-endpoint receipts`, `GATE-DATA-03` `date moves
  (KILL-DATA-EROSION)`, `GATE-LIC-01` mixed `date moves` on LICENSE mismatch / `narrow: KILL-PROG-LIC`, and
  `GATE-FCST-01` mixed `date moves` / `narrow:` §11 disposition) to match `P8_lead.md` §45.3 verbatim.

## P8 rows requested

Keep every existing milestone, treatment, WP, bead and exit-fallback tag unchanged. Add these scope details in
`P8_lead.md` §45.3 and §47:

| Row in `P8_lead.md` | Requested scope refinement |
|---|---|
| §45.3 M0/M1 `GATE-PLANT-01` & §47 `BD-031` | Note exact unrounded LP witness (`ExactCampaignLpWitness`) sensitivity certification (`δ = 1` native unit in Cases A–E, `δ = 0.001` in FA-3, both directions incl. Case E) before `Money` quantization (`R3-cod_3-01`). |
| §45.3 M0 `GATE-TALLY-01` (`BD-021`) & §47 `BD-028` | Add the constrained empty-pile optimum `(49798.00499, 50798.00499, 0)` with WLS objective `0.65618177` (`R3-cod_3-02`), the `35 + 25 dry st` split partial-fulfillment `EffectTransitionKey` control (`R3-cod_3-03`), and `CustodyTransferEvent::transition_key` + `CustodyBinProjection` ordered intra-window unload/reclaim exposure on `BD-028`. |
| §45.3 M0 `GATE-DATA-01` (`BD-019`) | Note the §F.4 mixed display-group `T3` raw-export refusal (`FQUARRY-REF-264`) on the NJ AG complaint (`E791`, `R3-cod_3-04`). |

## Seams forwarded

- **To `P4` (`P4.md:398`, `audit_surface.py` finding):** `P4.md:398` (`### 29.7 Verbs`) writes
  ``- `fquarry corpus audit --manifest <path> --require-noncircular` retains its §38.7 owner.``, which
  `planning/tools/audit_surface.py` classifies as a second `home` for `corpus audit` (`divergent homes: corpus audit
  (flags) | use P6B.md:461 | contract P4.md:398`), because `P6B.md:461` is the canonical owner and declares both
  `[--require-noncircular]` and `[--check-absences]` (`FQUARRY-REF-254`). Prefix `P4.md:398` with `Reuse ` (or
  restore `retain their existing owners`) so `audit_surface.py` treats it as a mention/call rather than a second home.
- **To `P3B` (§20.4 `DispatchReservation` / `TripTrace`, lines 391–425):** `CustodyTransferEvent` (§17.4,
  `R3-cod_3-03`) now carries `transition_key: EffectTransitionKey` alongside `effect_key: DomainEffectKey` to
  support distinct authorized partial fulfillments under one reservation. Ensure §20.4 fulfillment/ticket handoff
  propagates the §33 `EffectTransitionKey` (derived from effect, custody phase, and authoritative ticket
  event/revision) on emitted custody movements.
- **To `P3C` (§25.4 `EconomicEvent` / `PostSlot`, lines 504–514 and 610–615):** When one release splits into
  multiple authorized partial `CustodyTransferEvent`s under a single `DomainEffectKey` (`R3-cod_3-03`), carry or
  compose `EffectTransitionKey` in `EconomicEvent` and `PostSlot` key derivation so distinct authorized partial
  deliveries under the same release do not collide in the book-writer fence.

## Verification

- `python3 -I planning/tools/gen_registers.py planning/plan_parts` → `parts=19 ids=740 problems=0`.
- `python3 -I planning/tools/assemble_plan.py --draft --check` → `sections=48 appendices=10 missing=[] missing_app=[]`.
- `python3 -I planning/tools/assemble_plan.py --check` → `sections=48 appendices=10 missing=[] missing_app=[]`.
- `python3 -I planning/tools/audit_surface.py` → 0 findings caused by `P3A.md` or `P6B.md` (the sole finding
  referencing `P6B.md:461` is the `P4.md:398` divergent-home phrasing forwarded to `P4` above).
- Line-width check: `P3A.md` `1,447` lines (`0` lines `> 118` cols); `P6B.md` `1,024` lines (`0` non-URL prose lines
  `> 118` cols, `0` newly added/edited lines `> 118` cols).
