# Round 3 integration · agy_1 · P3C

Source review: `planning/review/R3_cod_1_on_P3C.md` (8 changes).
Open seams applied: `planning/review/SEAMS_OPEN.md` (`## P3C`, 4 open rows).
Part edited: `planning/plan_parts/P3C.md` only.

## Decisions

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R3-cod_1-01 | agree | Added explicit one-sentence `**Why.**` paragraphs to all 15 ADRs (`ADR-OBL-01..02`, `ADR-FIELD-01..03`, `ADR-ACCT-01..03`, `ADR-TAX-01`, `ADR-CAP-01..03`, `ADR-DEC-01..03`) in §§23.3–27.3 while preserving all R2 decisions, anchors and branch boundaries. |
| R3-cod_1-02 | agree | Separated definite pre-send staleness (`FQUARRY-REF-302`) from possibly-sent FA intents in §25.6 (same-slot recovery) and possibly-committed Sim actions in §27.6 (`fquarry action status --occurrence <id>`, preserving exit 9 while unknown). Replaced the repeating `FQUARRY-REF-440` next command in §26.6 with `fquarry capital explain --case <ref>` when visible (fallback `fquarry robot-docs verb capital compare` when withheld). Verified all referenced argv templates pass `audit_surface.py`. |
| R3-cod_1-03 | agree | Aligned all P3C-owned and paired gates in §§23.8–27.8 with `P8_lead.md` §45.3 fallback rules and downstream narrowing discipline: explicit `date moves` on `GATE-AUTH-03`, `GATE-ACCT-01`, `GATE-CAP-01`, `GATE-CAP-02`; verbatim quoted P8 §45.3 mixed fallback rules on M2 `GATE-AUTH-05`, M2 `GATE-SURF-02` DecisionCard (including M1 narrowed receipt propagating only descriptive scope to M2), and M4 `GATE-AUTH-06`; M0/M1/M4 `GATE-FA-01` fallback and fold-promotion exact-cent guard; `KILL-LOGI-FIRM` on M2 FA-2 `GATE-LOGI-01` capability; and separate verdict preservation for M4 `GATE-GYM-03`. Merged cleanly with the three `R3_cod_4-03` rows from `SEAMS_OPEN.md`. |
| R3-cod_1-04 | agree | Re-verified ARO cent arithmetic via `python3 -I` (`$5M` at `6%` over `20 yr` opens at `$1,559,023.63`; annual cent-rounded accretion on prior balance lands at `$5,000,000.01`; repeating `$77,951.18` asset charge leaves `$0.03`; successive rounded cumulative schedule differences settle both to exact `$0.00`). Updated §25.4 Closure and §25.8 `KAT-AGG-08` table + controls accordingly. |
| R3-cod_1-05 | agree | Re-verified Vulcan FY2025 joint rounding bands (`226.763703–226.781457 Mt` fixed numerators; `226.761428–226.785872 Mt` at `±$0.05M` and `±$0.005/t`; `226.784 Mt` with `$2,568.34M` cash gross profit + printed other numerators rounds to all printed values; `226.800 Mt` fails even with numerator rounding). Updated §25.8 `KAT-AGG-14` table + joint-witness acceptance criteria. |
| R3-cod_1-06 | agree | Verified `Minn. Stat. §298.75 subd. 1(d)` statutory definition of `"Extraction site"` (includes contiguous property used by the operator for stockpiling) and `subd. 2(a)` actual county imposition / low-volume determination. Updated §25.4 MN tax text and §25.8 `KAT-AGG-15` controls to test pit-to-contiguous-stockpile zero tax, post-exit/sale `$15` once, replay idempotence, and documented lack of imposition yielding zero. |
| R3-cod_1-07 | agree | Verified `17 CFR §229.1303(b)(3)(ii)–(iii)` verbatim (mineral resources exclusive of reserves; both resources and reserves computed on the portion attributable to the registrant's interest) and arithmetic (`5/95 = 5.263%` excluded on resources vs `9/90 = 10%` included on reserves). Updated §26.4 reporting guard and §26.8 `GATE-CAP-02` reserve-exclusion mutation control, and forwarded the matching seam to `P3A` §14.5 (`G-HALL-4-AGG`). |
| R3-cod_1-08 | agree | Added `transition_key: EffectTransitionKey` to `EconomicEvent` (§25.4), derived canonical book `DomainEffectKey` from the authoritative §33/§17 transition, legal entity and recognition purpose, froze the transition-derived effect roster in `PostSlot`, aligned §25.4 correction/non-effect wording with §39.4/§39.5, updated `INV-ACCT-1` (§25.5), and added the `35 + 25 dry st` split-transition AR recognition control to M1 `GATE-FA-01` (§25.8). Satisfies the `I3_agy_1_P3A-P6B` seam row in `SEAMS_OPEN.md`. |

### Wholeheartedly agree
- **R3-cod_1-01**: Uniform, concise one-sentence `**Why.**` lines across all 15 ADRs make every decision self-justifying without losing R2 substance or anchors.
- **R3-cod_1-03**: Exact mixed-fallback boundary alignment with `P8_lead.md` §45.3 closes every gap where home prose previously sounded looser than the register, and enforces downstream narrowing propagation cleanly (M1 `GATE-DEC-01` → M2 `GATE-SURF-02`, M0/M1 `GATE-FA-01` → M4 book admission).
- **R3-cod_1-04**: Separating exact ARO layer schedules from cent-quantized posted roll-forwards with concrete negative controls (`$5,000,000.01`, `$0.03`) prevents silent cent drift or plug creation.
- **R3-cod_1-05**: Joint numerator+ratio rounding in `KAT-AGG-14` (`226.761428–226.785872 Mt`, accept `226.784`, reject `226.800`) directly honors §25.1/§25.4 interval reconciliation instead of falsely rejecting valid jointly rounded filings.
- **R3-cod_1-06**: Grounding `KAT-AGG-15` in the exact statutory extraction-site boundary (`Minn. Stat. §298.75 subd. 1(d)`) and actual county imposition (`subd. 2(a)`) eliminates false ordinary-removal triggers on contiguous operator stockpiling.
- **R3-cod_1-07**: Enforcing registrant-attributable interest and resources-exclusive-of-reserves (`17 CFR §229.1303(b)(3)(ii)–(iii)`) catches gross-vs-attributable materiality inversions at the 10% boundary.
- **R3-cod_1-08**: Threading `EffectTransitionKey` into `EconomicEvent`, `PostSlot`, `INV-ACCT-1`, and M1 `GATE-FA-01` closes the partial-delivery collision gap between §17 custody and §39 FA posting.

### Somewhat agree
- **R3-cod_1-02**: Clean and correct; minor in scope compared to the structural/correctness fixes, though important for preventing unsafe retry advice on possibly-committed effects and avoiding self-looping `FQUARRY-REF-440` hints.

### Disagree
- None. All 8 changes passed independent arithmetic, statutory, and cross-part verification.

## Open seams applied (`SEAMS_OPEN.md`)

All 4 open rows under `## P3C` in `planning/review/SEAMS_OPEN.md` were applied in `planning/plan_parts/P3C.md` and marked `done (I3_agy_1)`:

1. **`R3_cod_4-03` (§24.8 `GATE-AUTH-05` M2):** Quoted the `P8_lead.md` §45.3 fallback verbatim (`"date moves on isolation or mandatory fixture failure; narrow: independently proved fixtures/Replay after a connector-only shortfall"`) and explicitly named mandatory fixture controls (`coverage, correction or isolation controls`).
2. **`R3_cod_4-03` (§27.8 `GATE-SURF-02` DecisionCard):** Quoted the `P8_lead.md` §45.3 fallback verbatim (`"date moves on envelope, effect or scope failure; narrow: independently verified descriptive views on decision-evidence shortfall"`) and stated that a narrowed M1 `GATE-DEC-01` receipt supports only descriptive scope at M2.
3. **`R3_cod_4-03` (§27.8 `GATE-AUTH-06` M4):** Quoted the `P8_lead.md` §45.3 fallback verbatim (`"date moves on authority, integrity or reconciliation breach; narrow: independently verified desk tier on a company-only coverage shortfall"`), named the date-moving breach classes (`non-unique effects, open dispositions or unexplained USD`), confined `narrow:` desk tier to a company-only coverage shortfall with its own exact-scope receipt, and kept the FA book path on its separate receipts.
4. **`I3_agy_1_P3A-P6B` (§25.4 `EconomicEvent` / `PostSlot` `EffectTransitionKey`):** Applied via `R3-cod_1-08` (added `transition_key: EffectTransitionKey`, derived book `DomainEffectKey` from authoritative transition + legal entity + recognition purpose, froze the transition-derived effect roster on `PostSlot`, and added the `35 + 25 dry st` split-transition AR control to `GATE-FA-01`).

## P8 rows requested

- No changes to `P8_lead.md` §45.3 are requested: all 19 P3C-owned or explicitly paired stage rows already match `P3C.md` verbatim in milestone, treatment, WP/bead, and exit fallback syntax.
- Optional §47 bead-table tightening for `BD-042` (`GATE-FA-01` M1): note the added split-transition AR recognition control (`35 + 25 dry st` against one `60-st` release → 2 AR recognition effects, 0 extra on summary-slot re-presentation) alongside existing restart/recovery and held-fold exact-cent parity checks (keeps existing milestone, dependencies, and fallback unchanged; `BD-021` and `BD-047` already inherit their expanded home controls from §25.8 and §26.8 via `plan_to_beads.py`).

## Seams forwarded

- **To `P3A` (§14.5 `G-HALL-4-AGG`):** Mirror the `17 CFR §229.1303(b)(3)(ii)–(iii)` predicates added to `P3C` §26.4 (`R3-cod_1-07`) — mineral resources must be exclusive of mineral reserves, and both 10% summary-materiality tests (numerator and registrant-level denominator) must be computed on the portion attributable to the registrant's interest (`5/95` excluded on resources vs `9/90` included on reserves).

## Verification

- `python3 -I planning/tools/gen_registers.py planning/plan_parts`: `parts=19 ids=740`, `problems=0`.
- `python3 -I planning/tools/assemble_plan.py --draft --check`: exit 0 (`sections=48 appendices=10 missing=[] missing_app=[] lines=11997 bytes=982463`).
- `python3 -I planning/tools/assemble_plan.py --check`: exit 0 (`sections=48 appendices=10 missing=[] missing_app=[] lines=11997 bytes=982463`).
- `python3 -I planning/tools/audit_surface.py`: exit 0 (`parts=19 commands=380 refusal_entries=572 exit_mentions=515 findings=0 structural=0 major=0`).
- `python3 -I planning/tools/audit_fallbacks.py planning/plan_parts`: 0 findings in `P3C.md` (5 remaining findings belong to `P3A.md`, `P5.md`, `P6B.md`).
- Width & ADR check on `planning/plan_parts/P3C.md`: 0 lines `> 118` columns; 15/15 ADRs have `**Why.**` paragraphs; all 4 quoted `P8_lead.md` §45.3 fallback strings verified verbatim against `P8_lead.md`.
