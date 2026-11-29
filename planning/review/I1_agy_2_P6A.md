# Round 1 integration — agy_2 — P6A

Integrated review `planning/review/R1_cod_2_on_P4-P6A.md` (P6A changes `R1-cod_2-07`–`R1-cod_2-12` only; P4 changes `R1-cod_2-01`–`R1-cod_2-06` are out of scope for this pane) into `planning/plan_parts/P6A.md`, bound by `PLAN_SPINE.md` and `ADJ_lead_X1-X8.md` (including §12 `ADJ-R1-1`–`ADJ-R1-3`).

| Change | Decision | What was done or why not |
|---|---|---|
| R1-cod_2-07 | agree | Verified `asupersync@v0.7.0:src/lab/oracle/determinism.rs:769–799` uses `LabConfig::new(seed)` and runs each seed twice. Separated `GATE-SUB-STABLE-01` stable `Pass` from the `ADJ-P-2` nightly fallback receipt (consistent with `ADJ-R1-2`), required explicit adverse-schedule configs/assertions in `INT-AS-001`, split M0 `WP-04` intake from M1 `WP-17` wedge verification, and updated `PART-REGISTERS`. (Dropped the review's duplicate "Record coverage by scheduled case" sentence.) |
| R1-cod_2-08 | partial | Verified `PLAN_SPINE.md` v0.3 §S1/§S9/§S12 resolved the sealer package conflict, so removed the stale `SPINE-CONFLICT` preamble; adopted `VerifyBundle` binding, `ScopeCheckEvidence`, and the strengthened `G-SCOPE-1` / 7-negative `GATE-SCOPE-01` parser/dispatch/alias/remedy checks. Adapted `ADR-SCOPE-03` and `§36.4` to bind `ADJ-R1-3` and match `P7 §40.5`'s canonical five-state `enum GateVerdict` (`Pass`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`) rather than deleting `GateVerdict` or dropping `PassSelfVerified`. |
| R1-cod_2-09 | agree | Verified `frankensim@1db0c11699:xtask/src/matdb_pack.rs:17–34,2183–2205` restricts v3 validity axes to numerical endpoints (`require_number_token`). Bound a canonical `CatalogClaimIdentity` selector index into `FMT-AGGDB-1` (`AggdbBundleManifest`) with exact-key lookup, duplicate/dangling rejection, CI native readback check, and a two-program swap test in `GATE-MATDB-01`. |
| R1-cod_2-10 | agree | Verified `franken_accounting@455fd0fd:crates/fa-cli/src/intake.rs:18–19,70–103` uses `BUFFER_BYTES = 8192` as a stack read chunk looping up to `MAX_INTAKE_BATCH_BYTES = 64 MiB` / store limit, while `crates/fa-journal/src/external_subledger.rs:38–40,132–163` enforces the 8,192-byte cap on canonical encoded detail (`65 + 73×111 = 8,168`, `112 → 8,241`, `128 → 9,409` verified). Corrected §39.7 `FACT (source pin)` and added the bounded padded JSON case to `KAT-AGG-16`. |
| R1-cod_2-11 | agree | Confirmed `PostSlotKey` includes mutable batch coordinates (`family`, `generation`, `part`), enabling cross-slot or cross-mode double posting of one `DomainEffectKey`. Added `effect_reservation: BookEffectReservationRef` to `PostSlot`, atomic `(BookId, BranchId, DomainEffectKey)` roster reservation at `Prepare` in `INV-ACCT-3`, and the native-invoice-vs-reviewed-summary + unknown-generation race fixtures to `GATE-FA-01`. |
| R1-cod_2-12 | agree | Verified `franken_accounting@455fd0fd:crates/fa-journal/src/plan.rs:584–624` checks capability currency/commitment before `recorded_plan`, so `FA-REF-034` after grant rotation can coexist with a committed effect. Tightened definitive non-effect criteria in §39.4, updated `INV-ACCT-4` to report a verified booked subtotal plus typed unresolved amounts for `Sent`/`Unknown` slots (resolved zero only on verified non-effect), and tightened the rotated-capability row in `KAT-AGG-16`. |

## Wholeheartedly agree

- **R1-cod_2-09 (categorical selector index for `FMT-AGGDB-1`):** Verified directly in `frankensim@1db0c11699` that v3 validity axes accept only numeric bounds; binding a canonical `CatalogClaimIdentity` selector index by digest closes a silent cross-program RSLA lookup bug.
- **R1-cod_2-10 (canonical detail cap vs intake read chunk):** Verified in `franken_accounting@455fd0fd` that `BUFFER_BYTES = 8192` is a streaming chunk, not an 8 KiB raw-JSON limit; separating raw input budget from canonical `MAX_EXTERNAL_DETAIL_BYTES` fixes a factual error and sharpens `KAT-AGG-16`.
- **R1-cod_2-11 (cross-slot / cross-mode book-effect fencing):** Indexing `(BookId, BranchId, DomainEffectKey)` atomically at `Prepare` closes a real double-posting hole across native vs summary modes, partitions, and generations.
- **R1-cod_2-12 (typed unresolved book status and conclusive non-effect proof):** Verified capability-before-lookup ordering in `plan.rs:584–624`; replacing numeric zero with typed unresolved amounts for `Sent`/`Unknown` slots eliminates silent understatement before close.
- **R1-cod_2-07 (separate stable vs nightly fallback dispositions and adverse `LabRuntime` schedules):** Verified `assert_deterministic_for_seeds` uses default `LabConfig::new(seed)` and aligned `GATE-SUB-STABLE-01` and `INT-AS-001` cleanly with `ADJ-P-2`, `ADJ-R1-2`, `WP-04`, and `WP-17`.

## Somewhat agree

- **R1-cod_2-08 (common gate schema and executed route/remedy audit):** Strongly agreed with removing the stale `SPINE-CONFLICT` header, adding `ScopeCheckEvidence` inside `VerifyBundle`, and testing actual parser/dispatch/alias/remedy inventories (`GATE-SCOPE-01` 7 negatives). Adapted the `GateVerdict` change to bind `ADJ-R1-3` and mirror `P7 §40.5`'s five-state enum (`Pass`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`) rather than removing `PassSelfVerified` or leaving `GateVerdict` mismatched.

## Disagree

- None (all six P6A changes had verified premises; only `R1-cod_2-08`'s `GateVerdict` shape required partial adaptation to `ADJ-R1-3`).
