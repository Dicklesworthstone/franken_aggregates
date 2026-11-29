# IE1 — agy_2 integration into P6B (§38, Appendices E–F)

Inputs: `planning/review/EXT1_deep_review.md` (bound by `planning/brenner/analyses/ADJ_lead_X1-X8.md` §13 rulings
`ADJ-E1-17`, `ADJ-E1-21`, `ADJ-E1-22`, `ADJ-E1-23`, `ADJ-E1-24`, `ADJ-E1-31`, `ADJ-E1-37`, `ADJ-E1-48` and
`planning/review/EXT1_ASSIGN.md`), plus the four open P6B rows of `planning/review/SEAMS_OPEN.md`. Verified all
peer type names in `P2.md`, `P3C.md`, `P4.md`, `P8_lead.md` and `PH_lead.md` before editing.

## Item dispositions

| Item | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| I06 (ADJ-E1-17) | agree | Replaced scalar `ConfidentialityRule` on `DataSourceRecord` with canonical conjunction `ConfidentialityPredicateSet` (`ConfidentialityPredicateKind`, `ConfidentialityPredicate`, per-column/record + conservative artifact summary, commutative set-union join, explicit versioned revision witness for narrowing) across §38.3 (`ADR-DATA-03`), §38.4, §38.5 (`INV-DATA-1/2`), §38.9 (`GATE-DATA-01`), §38.11 and Appendices F.2–F.4; added post-PII-strip `TenantOperatorOnly`, `AgencySuppression` + `CaPrc2207g`, join-order invariance and unrevised-narrowing refusal controls. |
| I11 (ADJ-E1-21) | agree | Replaced untyped `shares_input_with` on `MeasurementLineage` with typed `LineageEdge` (`LineageRole::{ExactArithmeticDependency, EstimatorInput, SharedMeasurementError, SharedSamplingUnit, CommonPhysicalDriver, MetadataOnly}`) and optional `residual_witness` across §38.3 (`ADR-DATA-04`), §38.4, §38.5 (`INV-DATA-5`), §38.8–38.9 and App. F.2/F.4; defined and registered pre-allocated `KA-AGG-33` (USGS↔MSHA negative, same-site belt vs truck scales, copied agency reports, metadata-only join, and `Y = X + Z` witnessed residual scored on `Y − X = Z`). |
| B01 (ADJ-E1-23) | agree | Replaced §38.1's universal unobserved-site claim with `ADJ-E1-23`'s coverage statement; added `SourceObservationClass` citing §28.4 `IssuerPropertyDisclosure` (SEC Item 1304, `17 CFR §229.1304`, property tables and Exhibit 96 technical reports) in §38.1, §38.4, §38.8 (`sec.edgar_agg`), App. E.2 (`sec.edgar`, `T3` filer copyright) and App. F.2. |
| B02 (ADJ-E1-24) | agree | Updated §38.3 (`ADR-DATA-03`), §38.4 (`ConfidentialityPredicateKind::DealCleanRoom` referencing §26.4 `DealCleanRoom`), §38.5 (`INV-DATA-2`), §38.7, §38.9 (`GATE-DATA-01`/`KILL-DATA-LIC`), §38.10–38.11 (`OPEN-CAP-4` cross-ref), App. E.5, F.2, F.3 item 5 and F.4 to align with amended `NONGOAL-3`, isolate clean-room diligence until M4 counsel disposition `OPEN-CAP-4` (default disabled), and classify own invoices/contracts with competing counterparties by object and purpose as own-authorized transaction facts. |
| I14 (ADJ-E1-22) | agree | Rewrote §38.7 world boundaries, §38.8 `MVC-2`, §38.9 (`GATE-DATA-01`), §38.10 (`OPEN-DATA-6`) and App. F.3 item 6 / F.4 so world kind (`Sim`/`Replay`/`Shadow`/`Reality`) and confidentiality compartment (`TenantOperatorOnly`/`TwinCalibration`/`DealCleanRoom`) are separate axes; admitted tenant-local `TwinCalibration` (§24.5, `FP-1`, `GATE-FIELD-01`) keeps data, parameters, embeddings, seeds and results restricted with zero public-generator or cross-tenant reuse. |
| B09/B15 (ADJ-E1-31) | agree | Updated §38.8 `MVC-2` and §38.11 to bind every evaluation to §24.8 `EvaluationDesign` (`SimulatorPairedContrast`, `ObservationalConcordance`, `OperatorRandomizedTrial`, `QualifiedQuasiExperiment`), require `EstimandAdmission` + `CausalStudySpec` (`FP-2`, `GATE-STUDY-01`, `CausalEvidenceCard`, `NONGOAL-1` intact) for narrow real-world causal claims, preserve observational concordance limits, and label the 13/49-shipping-day dispatch pilot numbers explicitly as planning sensitivities until a study design is qualified. |
| A02 (ADJ-E1-37) + A14 (ADJ-E1-48) | agree | Qualified all operative bare `.toml` references in §38.10 (`OPEN-DATA-5`), App. E.1 (`registries/m0_week1_mirror.toml`) and App. E.2 (`registries/sources.toml`), stated the H.1 completeness rule in §38.4, kept `distribution_targets.toml` explicitly marked as a non-registry rejected workaround matching `PH_lead.md`'s `Not registries:` exemption (so `assemble_plan.py --draft --check` passes with rc=0), and replaced the two generic `CI` mentions in App. F.1 (`L861`, `L864`) plus `Every PR` cadence labels in §38.9/F.4 with the verification runner (`rch`/`dsr`; no GitHub Actions, `ADJ-E1-48`). |
| SEAM P6B GATE-DATA-02 M0 | agree | Replaced `narrow: hold affected lanes with per-endpoint receipts` in §38.9 with §45.3's `date moves on failed audit; hold unavailable lanes whose attempts were verified`, eliminating the `audit_fallbacks.py` `NARROWS` finding. |
| SEAM P6B GATE-LIC-01 M0 | agree | Replaced `date moves on LICENSE mismatch; narrow: KILL-PROG-LIC (permitted agents)` in §38.9 with §45.3's `date moves (require a valid disposition and all mutations for permitted workflows; refuse unresolved hosting)`, eliminating the `audit_fallbacks.py` `NARROWS` finding. |
| SEAM P6B GATE-FCST-01 M0 | agree | Replaced `date moves on missing tape or import/chronology fail; narrow: §11 disposition` and matching prose in §38.9 with §45.3's `date moves (require the original tape, passing controls and a verified disposition per due row)` (pass rule per §11.7), eliminating the `audit_fallbacks.py` `NARROWS` finding. |
| SEAM P6B GATE-GEO-04 split | agree | Updated §38.9 table and prose from single `M0–M1 capability, WP-08 / BD-052` to the two §45.3 capability stages: M0 artifact capability (`WP-08/BD-052`) and M1 routing-consumer readback capability (`WP-15/BD-053`), matching `P2.md` §10.7 and `P8_lead.md` §45.3. |

## P8 rows requested

| milestone | gate | stage and scope | exit/capability/monitor | fallback |
|---|---|---|---|---|
| M0 | GATE-DATA-01 | existing F.4 licence, confidentiality, quarantine and mixed-display-group T3 controls plus `ConfidentialityPredicateSet` conjunction controls (`ADJ-E1-17`), `DealCleanRoom` / own-transaction controls (`ADJ-E1-24`), and `TwinCalibration` compartment controls (`ADJ-E1-22`) | exit | date moves (KILL-DATA-LIC) |
| M0 | GATE-DATA-03 | MVC-0 compile in `≤ 2` ingest crates, zero drop, `FMT-NOTICE-1` and `LineageRole`-typed validation lineage including `KA-AGG-33` (`Y = X + Z` witnessed residual, `ADJ-E1-21`) | exit | date moves (KILL-DATA-EROSION) |

## Seams forwarded

- **SEAMS_OPEN.md (lead status update):** Because this assignment edited only `P6A.md` and `P6B.md`, please mark the four open `P6B` rows in `planning/review/SEAMS_OPEN.md` (`GATE-DATA-02 M0`, `GATE-LIC-01 M0`, `GATE-FCST-01 M0`, `GATE-GEO-04 split`) as `done (IE1_agy_2)`. `audit_fallbacks.py` now reports `0` findings across all 93 exit stages.
- **P4 (§29.5, §29.8):** `P4.md:414` and `:490` currently cite `(\`KA-AGG-33\`, §38.8)`. Update the section reference to `§38.9`, where `KA-AGG-33` is defined and registered in `P6B.md` `PART-REGISTERS`: `"KA-AGG-33 | Typed measurement lineage dispositions and witnessed residual Y = X + Z validation contract | §38.9"`.
- **PG_lead.md (Appendix G glossary):** Add/update glossary terms for `ConfidentialityPredicateSet` (`§38.4`, `ADJ-E1-17`), `LineageRole` (`§38.4`, `ADJ-E1-21`), `DealCleanRoom` (`§26.4`, `§38.4`, `ADJ-E1-24`), and `TwinCalibration` (`§24.5`, `§38.7`, `ADJ-E1-22`).

## Verification

Ran from repo root after editing `P6A.md` and `P6B.md`: `gen_registers.py` (`rc=0`, `parts=19 ids=962 problems=0`), `assemble_plan.py --draft --check` (`rc=0`, `sections=48 appendices=10 missing=[] missing_app=[]`), `audit_surface.py` (`rc=0`, `findings=0`), `audit_fallbacks.py` (`rc=0`, `exit_stages=93 findings=0`), `0` non-URL prose lines `> 118` cols, and `0` generic `\bCI\b` references in `P6B.md`.

INTEGRATE E1 DONE P6B applied=11 partial=0 rejected=0
