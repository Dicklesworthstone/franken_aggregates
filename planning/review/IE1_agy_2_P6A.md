# IE1 — agy_2 integration into P6A (§§35–37, 39)

Inputs: `planning/review/EXT1_deep_review.md` (bound by `planning/brenner/analyses/ADJ_lead_X1-X8.md` §13 rulings
`ADJ-E1-01`, `ADJ-E1-35`, `ADJ-E1-36`, `ADJ-E1-38`, `ADJ-E1-41`, `ADJ-E1-42`, `ADJ-E1-44`, `ADJ-E1-48` and
`planning/review/EXT1_ASSIGN.md`), plus the P6A changes of `planning/review/R3_cod_4_on_P4-P6A.md`. All sibling
repository premises were verified read-only (`git -C ~/projects/franken_accounting show 455fd0fd:...`, `f32c64a6:...`;
`git -C ~/projects/frankensim show 1db0c11699:...`, `9864034548:...`; `git -C ~/projects/franken_mining archive
f3134cb2 crates`) and exact `KA-AGG-14` arithmetic was recomputed with `python3 -I`.

## Item dispositions

| Item | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| A03 (ADJ-E1-38) | agree | Recorded full 40-hex local unpushed SHAs (`FrankenSim 1db0c116997d5a8fcbd06483c1ecb48b9de44578`, `FA 455fd0fd5f3a4b512f54685e96249924362e4385`), `OPEN-PROG-3` and `GATE-VERIFY-04`; added `SourcePin`, `PlanEvidenceBundle` digest and §40.5 `EvidenceStatus` tags (`CheckedAtPinnedSource`, `ObservedWorkingTree`, `ReportedInCompanion`, `NotReproducedHere`) across §§35, 37, 39; registered `INV-SUB-4`; documented FrankenSim's `MINERAL_PROCESSING.md`/`MINING_NONIDEAL_RESIDENCE.md` (`ResidenceFlows`) transient-material reuse candidate while preserving settling/fill-level/chemistry exclusions (`line 98`). |
| A07 (ADJ-E1-41) | agree | Added `ADR-SCOPE-04` and `CleanBuildManifest` in §36.3–36.4 requiring clean immutable build inputs from M0, bound §40.5 `IndependenceClaim` (four separate properties; UID change supplies `Custody` only) into `ScopeCheckEvidence` and `INV-SCOPE-2`/`G-SCOPE-1/2`, clarified `fquarry-verify`'s small audited-TCB Rust primitives, and added clean-build and UID-only independence negatives to `GATE-SCOPE-01`. |
| A08 (ADJ-E1-42) | agree | Preserved serial `max_threads = 1` reference and cross-world concurrency; added `ParallelKernelAdmission` in §35.4 and extended `INT-NUM-001` in §35.7 with 1/4/16-thread parity on both targets, proven accumulator range, adversarial ordering/cancellation and measured speedup requirement (retaining serial path without architecture failure if speedup is absent). |
| A14 (ADJ-E1-48) | agree | Replaced all 8 generic `CI` occurrences in P6A with the verification runner (`rch` workers; `dsr` for releases; no GitHub Actions workflows, `ADR-VERIFY-08`); added `RunnerReceipt` to `RuntimeWitness`/`CleanBuildManifest` and `.github/workflows` rejection to `INV-SCOPE-1`, `G-SCOPE-1` and `GATE-SCOPE-01`. |
| B13 (ADJ-E1-35) | agree | Updated `ADR-ACCT-21`, `G-ACCT-4` and §39.7 to keep FA bridge/fold parity (`bridge_identity`) strictly distinct from §25's independent `AccountingPolicyOracle` (`GATE-ACCT-03`, `KAT-AGG-17`, six `AccountingQualificationResult` fields); noted policy uncertainty stays a domain blocker preserving the raw financial event. |
| B14 (ADJ-E1-36) | agree | Verified read-only that `455fd0fd` lacks `external_subledger/manifest.rs` while diverged reachable commit `f32c64a610fc1a3ab19f950d4f98057927ee29f9` provides `ExternalFeedManifest` (4,096 children/totals, 1 MiB manifest); added `ADR-ACCT-25`, `FaCapabilityEvidence`, `FaPopulationManifestEval`, pre-allocated `KAT-AGG-19` (missing/unexpected child batch, empty roster zero-population declaration, changed child bytes, source-truth split), and an explicit `Evidence state` column (`SourceObserved`/`ApiReachable`/`RuntimeWitnessed`/`Missing`) to §39.8 `UA-FA-1..8`. |
| P01 (ADJ-E1-01) | agree | Reconciled §37.1, §37.3 (`ADR-PLANT-03`) and §37.7 (`GATE-PLANT-01/03`) with ascending `SizeGridSpec` (upper-triangular `B`), upward back-substitution or recorded decreasing-diameter permutation (verified in FrankenSim `circuit.rs:6,231–268` at both `1db0c11699…` and `9864034548…`), explicit `(I − C)f` bypass, and §16 `KA-AGG-14` (`p = (200/3, 100/3)` vs reversed `250/3`). |
| A10 (ADJ-E1-44) | agree | Added bounded `LocalModelWorkerSpec` in §35.4 under §32's `InferencePolicyArtifact` broker protocol (no remote endpoint, observation-only `FMT-ENV-1` projection, no network/host-FS/sealer access, recorded trace replay vs statistical fresh qualification, `GATE-LIC-01`/`KILL-PROG-LIC`, same `ClaimFamilyId` across version changes), updated `G-RT-1`, registered `FQUARRY-REF-535` (exit 7), and linked §35.7 to §32 `GATE-GYM-08` (FP-6). |
| R3-cod_4-01 (P6A) | agree | Added explicit one-sentence `*Why:*` clauses to `ADR-SUB-01` (§35.3), `ADR-SCOPE-03` (§36.3), and the §37.3 restatements of `ADR-QUAL-03`, `ADR-QUAL-04` and `ADR-PLANT-03`. |
| R3-cod_4-05 (P6A) | partial | Adopted the `BD-001` candidate-publication vs post-`BD-010/011` live-admission split and `KILL-SUB-RUNTIME` M0 `narrow:` / M1 `date moves` alignment with §45.3. Did not assign final `GATE-SUB-STABLE-01`/`GATE-STACK-USE-01` admission receipts to `BD-025` because binding ruling `ADJ-E1-37` forbids milestone bundles from producing receipts; requested a dedicated post-`BD-010/011` `WP-01` admission producer bead under `P8 rows requested` so `BD-025` aggregates only already-issued receipts. |
| R3-cod_4-06 (P6A) | agree | Replaced `required_gates: Vec<GateId>` with `required_exit_stages: Vec<Digest>` (`§40.5 registered_stage`), deduplicated `GateVerdict` in favor of §40.5, updated `INV-SCOPE-2` stage-digest reconciliation, added the duplicate-`INT-NUM-001` negative in `GATE-SCOPE-01`, and aligned `GATE-SCOPE-01` producer beads with `ADJ-E1-37`. |
| R3-cod_4-07 (P6A) | agree | Verified via `git show 455fd0fd:README.md` (`Verified at 46e48c36102d: RED`) and `plan.rs:584–624` (`Id128::TRUNK` checked before `recorded_plan`); updated §39.1, `ADR-ACCT-24`, §39.4 TRUNK-only writes and `FA-REF-034` diagnostic lead, §39.6 post-send exit-9 precedence, and §39.7 M0/M1 `narrow:` scope and wrong-branch control. |
| R3-cod_4-08 (P6A) | agree | Added M2 `fastmcp-rust` and M3 `ftui` `GATE-VERIFY-03` capability paragraphs in §35.7 and sharpened §37.7 `GATE-MATDB-01` to independently build both component packs twice, run swapped claim mapping as a separate integrity control, and align `narrow:` fallbacks with §45.3. |
| R3-cod_4-09 (P6A) | agree | Verified via `git archive f3134cb2 crates` (`44` crate dirs, `1,011` `.rs` files, `583,867` nonblank Rust lines) and updated §36.1. |
| R3-cod_4-10 (P6A) | agree | Verified against `X1_cod1_on_B1.md:52` and updated §37.4 to join the full June 30, 2026 concrete CRSQC to BRSQC Tables 1–9 (`65` matched keys; `57` RSLA, `50` RSMD, `54` RSAI, `64` on at least one). |

## P8 rows requested

| milestone | gate | stage and scope | exit/capability/monitor | fallback |
|---|---|---|---|---|
| M0 | GATE-SUB-STABLE-01 | slim+process stable on both native targets or recorded nightly fallback; `BD-001` publishes candidate graph/build, dedicated post-`BD-010/011` `WP-01` admission producer bead (distinct from `BD-025`, `ADJ-E1-37`) checks matching `INT-AS-001` witness | exit | narrow: recorded nightly fallback (ADJ-P-2) |
| M0 | GATE-STACK-USE-01 | Consume rows admitted at M0; `BD-001` publishes candidate graph, dedicated post-`BD-010/011` `WP-01` admission producer bead (distinct from `BD-025`, `ADJ-E1-37`) checks live behavior witness | exit | date moves on required rows; narrow: optional row not admitted |
| M0–M4 | GATE-SCOPE-01 | exact milestone membership, clean immutable `CleanBuildManifest` from M0 (`ADJ-E1-41`), zero `.github/workflows` (`ADJ-E1-48`), typed independence checks and duplicate-stage-ID bundle control; produced by dedicated `WP-01` producer beads distinct from milestone bundles (`ADJ-E1-37`) | exit | date moves (KILL-SCOPE-1) |
| M0, M1 | INT-NUM-001 | existing M0 (`BD-021`) and M1 (`BD-031`, `BD-029`) oracle parity rows plus optional `ParallelKernelAdmission` 1/4/16-thread witness on both target ISAs (`ADJ-E1-42`) | exit | date moves on oracle mismatch; narrow: fixed witnessed thread configuration (no thread-parity claim) |
| M0, M1 | GATE-FA-01 | existing M0 (`BD-016`) and M1 (`BD-042`) stages adding wrong-branch `TRUNK` negative (`R3-cod_4-07`) and `KAT-AGG-19` manifest controls when evaluated on a manifest-capable FA pin (`ADJ-E1-36`) | exit | narrow: KILL-FA-BRIDGE (M0 workpapers; M1 independently proved `NotBookedInFA` scope, hold fold promotion without exact-cent parity) |

## Seams forwarded

- **P3A (§18.8):** Mirror `R3-cod_4-10`'s exact TxDOT comparison frame wording without changing the 57/50/54-of-65 P8 stage: `"Join the full June 30, 2026 concrete CRSQC to BRSQC Tables 1–9 (hot-mix and surface treatment) on producer/material. The 65 matched keys differ on 57 RSLA, 50 RSMD and 54 RSAI values, with 64 keys differing on at least one of those three comparable numeric fields."`
- **P5 (§32, §34.4):** Register new refusal `FQUARRY-REF-535` (`Local model worker broker, endpoint, canary or licence breach, exit 7`, next action `fquarry doctor --json`) in `registries/refusals.toml`, and bind local-worker `GATE-GYM-08` dispatch to §35.4 `LocalModelWorkerSpec`.
- **P7 (§40, §44):** P6A consumes §40.5 `PlanEvidenceBundle`, `EvidenceStatus`, `IndependenceClaim`, `RunnerReceipt`, `GATE-VERIFY-04` and `OPEN-PROG-3`, recording full unpushed local pins (`FrankenSim 1db0c116997d5a8fcbd06483c1ecb48b9de44578`, `FA 455fd0fd5f3a4b512f54685e96249924362e4385`) and the diverged manifest-capable FA commit `f32c64a610fc1a3ab19f950d4f98057927ee29f9` (`CheckedAtPinnedSource`).
- **P8 (§45.3, §47):** Create the dedicated post-`BD-010/011` `WP-01` admission producer bead for `GATE-SUB-STABLE-01`/`GATE-STACK-USE-01` and move `GATE-SCOPE-01` M1 (and M2–M4 splits) off milestone aggregators `BD-025`/`BD-044`–`BD-047` per `ADJ-E1-37` + `R3-cod_4-05`/`06`.

## Verification

Ran from repo root after editing `P6A.md` (and `P6B.md`): `gen_registers.py` (`rc=0`, `parts=19 ids=962 problems=0`), `assemble_plan.py --draft --check` (`rc=0`, `sections=48 appendices=10 missing=[] missing_app=[]`), `audit_surface.py` (`rc=0`, `findings=0`), `audit_fallbacks.py` (`rc=0`, `exit_stages=93 findings=0`), `0` non-URL prose lines `> 118` cols, and `0` leftover `\bCI\b` references in `P6A.md`.

INTEGRATE E1 DONE P6A applied=14 partial=1 rejected=0
