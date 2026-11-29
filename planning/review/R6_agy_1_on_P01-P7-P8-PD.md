# R6 agy_1 on P01, P7, P8 and PD

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R6-agy_1-01 | P7 §41.2, P8 §§45–47 | implementability | structural | Add M0 scope and receipt collectors (`BD-067`, `BD-068`) and move finished-tree `GATE-SCOPE-01` M0 off root bead `BD-001`. |
| R6-agy_1-02 | P8 §47 | seam | major | Add `BD-015` to `BD-026` dependencies so M1 FrankenSim `GATE-VERIFY-03` waits for the pin-build conformance harness. |
| R6-agy_1-03 | P7 §41.2, P8 §§45.3, 47 | correctness | major | Replace non-existent `KA-AGG-09`/`11` in `GATE-VERIFY-04`/`BD-057` with `BD-021`'s registered M0 roster and `BD-016`'s full `GATE-FA-01` disposition. |
| R6-agy_1-04 | P8 §§45.3, 47 | seam | minor | Finish two R5 handoffs in P8: `GATE-CAP-02` `OPEN-CAP-4` default-disabled/own-transaction scope (`R5-cc_4-04`) and `BD-045` partner-review tracking (`R5-cod_4-03`). |

## Changes

### R6-agy_1-01 — Add M0 scope and receipt collectors (`BD-067`, `BD-068`) and move finished-tree `GATE-SCOPE-01` M0 off root bead `BD-001`

`P8 §45.1` requires every milestone receipt (including M0) to bind whole-milestone `GATE-VERIFY-01` and allowlist `GATE-SCOPE-01`, and `§46.3` (`ADJ-E1-37`) forbids milestone bundle `BD-025` from issuing any stage receipt of its own. M1 (`BD-064`, `BD-065`, `BD-044`) and the M2–M4 splits (§47) enforce this with dedicated scope and verification collectors, but M0 does not. As written, executing M0 from the generated bead graph fails in three concrete ways:

1. **Root-bead impossibility on `BD-001`.** `BD-001` (`Depends on: —`) is the root of the entire bead DAG: every crate bead (`BD-003..BD-024`), `registries/verbs.toml` (`BD-002`), the ingest crates (`BD-018`, `BD-019`) and `fquarry-verify` (`BD-013`) all depend on `BD-001`. Assigning finished-tree `GATE-SCOPE-01` M0 (`exact M0 membership: 7 main plus xtask, ≤ 2 ingest, verb scope; clean immutable CleanBuildManifest; ...; the duplicate-stage-id bundle control`, closing on an independent `fquarry-verify` `Pass` receipt) to `BD-001` cannot be satisfied when `BD-001` runs. The generated `BD-001.md` explicitly contradicts itself on adjacent bullets: it says `BD-001` precedes `BD-013` and earns no early gate credit, and on the very next line tells the agent to cite an independent verifier `Pass` receipt for `GATE-SCOPE-01`.
2. **No finished-tree scope measurement at M0.** Once `BD-002..BD-024`, `BD-057`, `BD-058` and `BD-066` have landed, no M0 bead re-runs `GATE-SCOPE-01` against the finished M0 crate/verb tree and `CleanBuildManifest`.
3. **No whole-milestone `GATE-VERIFY-01` collection or bootstrap-log audit at M0.** `BD-013` (`Depends on: BD-008`) only qualifies `fquarry-verify` on a toy gate before 20 of the 23 M0 exit producers exist. Consequently, nothing at M0 performs `§41.2`'s whole-milestone stage-key collection, records cut-time dispositions for optional M0 stages (`BD-020` `GATE-FCST-03`, `BD-052` `GATE-GEO-04`, `BD-054` `INT-SLICE-001..005`), or fulfills `§47`'s requirement that `fquarry-verify` inspect the six bootstrap beads' standalone smoke logs (`BD-001`, `BD-003`, `BD-004`, `BD-006`, `BD-008`, `BD-017`) and independently verify the three bootstrap exit stages (`BD-004`, `BD-006`, `BD-008`) before `BD-025` closes M0.

**Fix:** Keep `BD-001` (`WP-01`, root) for building the `xtask` allowlist/`CleanBuildManifest`/`.github/workflows` tooling with standalone §36.7 `GATE-SCOPE-01` fixtures and publishing the candidate graph/build for `BD-066` (matching `P6A §35.7` untouched; no other part binds `GATE-SCOPE-01` to `BD-001`). Add two M0 collector beads matching M1's `BD-064`/`BD-065` pattern: `BD-067` (`WP-01`, `GATE-SCOPE-01` M0 on the finished M0 tree) and `BD-068` (`WP-06`, whole-milestone `GATE-VERIFY-01` M0 collection checking `BD-067`, all non-collector M0 exit receipts, the six bootstrap logs/stages, and cut-time optional dispositions without waiting for optional qualification). Have `BD-025` assemble those receipts without issuing any stage verdict itself.

**Generator follow-through (`planning/tools/plan_to_beads.py`):** add `"BD-001": ["WP-01"]` to `WP_FALLBACK` (since `BD-001` no longer owns a §45.3 row directly; `EXTRA_SECTIONS["BD-001"] = ["36"]` is already present, and citing `GATE-SCOPE-01` in `BD-001`'s `Done when` keeps §36.7's full gate definition in `BD-001.md`) and `"M0": ["BD-067", "BD-068"]` to `COLLECTORS`. Verified on a scratch copy: `beads=83 stage_rows=165 wps=38 edges=340 sinks_besides_BD-047=[]`, zero cycles, zero undeclared WP edges, and all six plan tools exit 0.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -287,8 +287,9 @@
 ### 41.2 Cross-cutting gates
 
-- **GATE-VERIFY-01 (M0, every milestone).** M0 exercises a toy gate. For a whole-milestone collection, the verifier
-  freezes the stage-key roster (§45.3), including qualification windows ending there. It checks the applicable
-  exit receipts, including narrowed proofs, against their registered scope and build cut. The collector's own
+- **GATE-VERIFY-01 (M0, every milestone).** At M0, BD-013 qualifies the harness on a toy gate; every milestone (M0
+  via BD-068, M1 via BD-065, M2–M4 splits) then runs whole-milestone collection. The verifier freezes the stage-key
+  roster (§45.3), including qualification windows ending there, and checks the applicable exit receipts, including
+  narrowed proofs and M0 bootstrap logs/stages, against their registered scope and build cut. The collector's own
   output stages are excluded from its input roster and checked by the final bundle assembler. It compares
   portable-exact outputs by canonical digest, tolerance and native comparisons by their registered rule (§13), and
   sealed results by authorized attestation. It rejects omitted, reordered, duplicate and wrong-cut steps, an
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -72,5 +72,5 @@
 | Milestone | Gate | Stage and scope | Treatment | WP | Bead | Fallback on failure |
 |---|---|---|---|---|---|---|
-| M0 | GATE-SCOPE-01 | exact M0 membership: 7 main plus `xtask`, ≤ 2 ingest, verb scope; clean immutable `CleanBuildManifest` (ADJ-E1-41); no `.github/workflows` path (ADR-VERIFY-08); typed independence checks; 1/1 positive and 12/12 §36.7 negatives; the duplicate-stage-id bundle control | exit | WP-01 | BD-001 | date moves (KILL-SCOPE-1) |
+| M0 | GATE-SCOPE-01 | exact M0 membership: 7 main plus `xtask`, ≤ 2 ingest, verb scope; clean immutable `CleanBuildManifest` (ADJ-E1-41); no `.github/workflows` path (ADR-VERIFY-08); typed independence checks; 1/1 positive and 12/12 §36.7 negatives; the duplicate-stage-id bundle control | exit | WP-01 | BD-067 | date moves (KILL-SCOPE-1) |
 | M0 | GATE-SUB-STABLE-01 | slim+process stable on both native targets, or recorded nightly fallback (ADJ-P-2): BD-001 publishes the candidate graph and build; BD-066 admits it against the matching INT-AS-001 witness | exit | WP-04 | BD-066 | narrow: recorded nightly fallback (ADJ-P-2) |
 | M0 | GATE-STACK-USE-01 | every Consume row admitted at M0, then on each row and target change: BD-001 publishes the candidate graph; BD-066 checks the live behaviour witness | exit | WP-04 | BD-066 | date moves on required rows; narrow: optional row not admitted |
@@ -81,5 +81,6 @@
 | M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | narrow: independently witnessed local std supervision after the §35.7 fix cycle |
 | M0 | GATE-SEAL-01 | positive sealed replay and denied-read under each OS principal layout | exit | WP-05 | BD-012 | date moves (KILL-GYM-SEAL) |
 | M0 | GATE-VERIFY-01 | registered-roster verification as a different OS user, first on a toy gate | exit | WP-06 | BD-013 | date moves |
+| M0 | GATE-VERIFY-01 | §41.2 whole-milestone M0 collection by stage key, including BD-067, bootstrap logs and exit stages (BD-001/003/004/006/008/017), and optional dispositions at the cut | exit | WP-06 | BD-068 | date moves |
 | M0 | GATE-VERIFY-02 | lint: every stage has a roster or design; every FACT has an anchor | exit | WP-06 | BD-014 | date moves |
 | M0 | GATE-VERIFY-03 | pin-build conformance harness; `UNPINNED` builds ineligible | exit | WP-06 | BD-015 | date moves |
@@ -261,10 +262,10 @@
 | WP | Scope | Crate / module | Depends on | Stages (§45.3) | Milestone |
 |---|---|---|---|---|---|
-| WP-01 | toolchain pin, target graph, crate and verb allowlists, registry generation | `xtask` | — | GATE-SCOPE-01 (each milestone; M1 in BD-064), candidate graph and build for GATE-SUB-STABLE-01 and GATE-STACK-USE-01 | M0 |
+| WP-01 | toolchain pin, target graph, crate and verb allowlists, registry generation | `xtask` | — | GATE-SCOPE-01 (each milestone; M0 in BD-067, M1 in BD-064), candidate graph and build for GATE-SUB-STABLE-01 and GATE-STACK-USE-01 | M0 |
 | WP-02 | ids, units, time, exact money, refusal, contract types, `NoClaimFlags`, e2e step-log helper (BD-017) | `fquarry-wire`, `fquarry-core` | WP-01 | GATE-CORE-01, GATE-CLAIM-01 (fixtures) | M0 |
 | WP-03 | CAS, root-last append-only journal, witnesses, replay and independent witness controls | `fquarry-ledger` | WP-02 | GATE-LEDGER-01 (fixture), GATE-AUTH-04, GATE-LEDGER-03 (M0 fault matrix; M1 profiles) | M0; M1 |
 | WP-04 | slim+process native intake: an ordinary verb through `Cx`, LabRuntime, timeout and reap, exact retry; subprocess supervision | `fquarry-runtime` | WP-02, WP-03 | INT-AS-001 (native intake, §35); GATE-SUB-STABLE-01 and GATE-STACK-USE-01 live admission (BD-066; WP-01 publishes the candidates) | M0 |
 | WP-05 | sealer under its own OS principal; sealed seeds, truth, custody | `fquarry-sealer` | WP-03, WP-04 | GATE-SEAL-01 | M0 |
-| WP-06 | bundles, registered stage rosters and designs, `GateVerdict`, independent verifier | `fquarry-verify` | WP-02, WP-03, WP-04 | GATE-VERIFY-01, -02, -03 (each milestone) | M0 |
+| WP-06 | bundles, registered stage rosters and designs, `GateVerdict`, independent verifier | `fquarry-verify` | WP-02, WP-03, WP-04 | GATE-VERIFY-01, -02, -03 (each milestone; M0 collection in BD-068, M1 in BD-065) | M0 |
 | WP-07 | generated verbs, envelope, robot-docs, exit codes 0/2–9, CLI parity | `fquarry-cli` | WP-02 | GATE-SURF-01 (CLI), GATE-SURF-02 (fixture) | M0 |
 | WP-08 | authorized Week-1 capture; ingest licence disposition, quarantine, MVC-0 corpus; bounded geo oracle case | `fquarry-ingest`, `fquarry-mirror`; `fquarry-oracles` produces the geo case | WP-01; WP-03 for adoption of captured bytes | GATE-LIC-01, GATE-DATA-01/02/03, GATE-GEO-04 (M0 oracle artifact) | M0 (capture in week 1, audit in week 2) |
@@ -313,7 +314,12 @@
 ### 46.3 Exit dependencies
 
-The M0 exit bead (BD-025) depends on the other producers of M0 exit evidence. Day-1 forecast registration (BD-048) and
-Week-1 public capture (BD-018) start outside the build chain, on Day 1 and in week 1, because their clocks cannot be
-bought back later (§6.2). Their bytes are imported into the ledger once WP-03 exists.
+Day-1 forecast registration (BD-048) and Week-1 public capture (BD-018) start outside the build chain, on Day 1 and
+in week 1, because their clocks cannot be bought back later (§6.2). Their bytes are imported into the ledger once
+WP-03 exists. At M0, BD-001 scaffolds `xtask`, allowlist checks and the candidate graph/build for BD-066; BD-067
+measures GATE-SCOPE-01 on the finished M0 tree after all non-collector M0 exit producers finish; BD-068 then runs M0
+whole-milestone GATE-VERIFY-01 collection under §41.2, independently verifying BD-067, every non-collector M0 exit
+stage and the bootstrap logs/stages that preceded BD-013 (BD-001/003/004/006/008/017), and recording cut-time
+optional dispositions without waiting for optional qualification. The M0 bundle (BD-025) assembles those receipts
+without issuing a stage verdict itself.
 
 Within M1, WP-05 and WP-11 feed WP-16, together with materials (WP-12), Tally (WP-13), the T0 plant (WP-14), dispatch
@@ -357,5 +363,5 @@
 | Bead | Title | Depends on | Done when |
 |---|---|---|---|
-| BD-001 | Toolchain, target graph, crate and verb allowlists | — | GATE-SCOPE-01 M0 (§36 exact membership, `CleanBuildManifest`, no `.github/workflows` path, 13th-main-crate negative at the M1 ceiling); the candidate graph and build that BD-066 admits for GATE-SUB-STABLE-01 and GATE-STACK-USE-01 |
+| BD-001 | Toolchain, target graph, crate and verb allowlists | — | `xtask` allowlist, `CleanBuildManifest` and `.github/workflows` tooling with standalone §36.7 GATE-SCOPE-01 control fixtures (1/1 positive, 12/12 negatives, incl. the 13th-main-crate negative at the M1 ceiling; checked by `fquarry-verify` in BD-067/BD-068); the candidate graph and build that BD-066 admits for GATE-SUB-STABLE-01 and GATE-STACK-USE-01 |
 | BD-002 | `registries/verbs.toml` and generated CLI verb table | BD-001 | regeneration is byte-stable; an unknown verb exits 2 |
 | BD-003 | `fquarry-wire` envelope, `NoClaimFlags` (five permanent + one provisional, all false-only) | BD-001 | the flags are zero-sized and cannot be set true; envelope fixture 9/9 exit classes |
@@ -381,5 +387,5 @@
 | BD-023 | PX harness and the first 20 planted exploits with positive controls | BD-012, BD-013 | GATE-GYM-03 M0: 0/20 with every positive control firing |
 | BD-024 | CLI forms and remedy validation | BD-002, BD-007 | GATE-SURF-01 (CLI); GATE-SURF-02 (9/9 exits, false-only flags, 3/3 malformed envelopes, exact decimal-string round trips, negative decoder controls) |
-| BD-025 | M0 milestone bundle | other producers on M0 `exit` rows of §45.3 | signed exit-stage receipts, the allowlist verdict and the delivered-capability report (§45.1, §6.6) |
+| BD-025 | M0 milestone bundle | BD-067, BD-068 and other producers on M0 `exit` rows of §45.3 | assembles the signed exit-stage receipts already issued, incl. BD-067's GATE-SCOPE-01 and BD-068's GATE-VERIFY-01 receipts, and the delivered-capability report (§45.1, §6.6); produces no stage receipt itself |
 | BD-026 | M1 loader on the two-pack aggdb bundle | BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; GATE-VERIFY-03 FrankenSim pin; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
 | BD-027 | Material methods, specs, qualification and approvals | BD-026, BD-021 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54 of 65 and the required negative controls |
@@ -422,5 +428,7 @@
 | BD-064 | M1 scope measurement | BD-025 and other producers on `exit` rows claimed at M1, except BD-044 and BD-065 | GATE-SCOPE-01 M1 on the finished tree: 12 main plus `xtask`, ≤ 2 ingest, the 13th-main-crate negative and no `.github/workflows` path |
 | BD-066 | Live stack admission | BD-001, BD-010, BD-011 | GATE-SUB-STABLE-01 (thin slim+process stable on both targets, or the recorded ADJ-P-2 fallback) and GATE-STACK-USE-01 (Consume rows admitted) checked against the matching INT-AS-001 native witness, not against the candidate build alone |
 | BD-065 | M1 receipt collection and design lint | BD-064 and non-collector producers on `exit` rows claimed at M1 | GATE-VERIFY-01 input roster reconciled under §41.2 (duplicate LP receipt cannot fill the WLS slot). GATE-VERIFY-02 checks M1 and registered M2 designs, including anchors. Both outputs go to BD-044. |
+| BD-067 | M0 scope measurement | non-collector producers on M0 `exit` rows of §45.3 | GATE-SCOPE-01 M0 on the finished tree: 7 main plus `xtask`, ≤ 2 ingest, verb scope, `CleanBuildManifest`, no `.github/workflows` path, 1/1 positive, 12/12 §36.7 negatives and the duplicate-stage-id bundle control |
+| BD-068 | M0 receipt collection | BD-067 and non-collector producers on M0 `exit` rows of §45.3 | GATE-VERIFY-01 M0 whole-milestone collection under §41.2: verify BD-067, all non-collector M0 exit receipts and the bootstrap logs/exit stages (BD-001/003/004/006/008/017), and record cut-time optional dispositions for BD-020/052/054 without waiting for optional qualification. Output goes to BD-025. |
 
 Each M2–M4 epic is split at the end of the previous milestone, using its §45.3 stage rows, the capability dispositions
```

### R6-agy_1-02 — Add `BD-015` to `BD-026` dependencies for M1 FrankenSim `GATE-VERIFY-03`

`BD-026` (`WP-12`, M1 loader on the two-pack aggdb bundle) produces the M1 exit row `GATE-VERIFY-03` (`the M1 FrankenSim matdb-pack stage on the pinned build`). Its current dependencies are `BD-019, BD-021`, which `plan_to_beads.py` expands to `BD-019, BD-021.08` (matching `GATE-MATDB-01`). Computing the transitive dependency closure of `BD-026` shows zero path to `BD-015` (`Pin-build conformance harness for FA, FrankenSim and suite`, M0 `GATE-VERIFY-03`, depending on `BD-013, BD-011`).

Because M1 worker beads do not depend on `BD-025`, `br ready` can dispatch `BD-026` as soon as `BD-019` and `BD-021.08` close — before `BD-015` (or subprocess supervision `BD-011`) has been built. By contrast, the other M1 `GATE-VERIFY-03` producer (`BD-042`, FA spike) reaches `BD-015` through `BD-016` and reaches `BD-011` directly. Adding `BD-015` to `BD-026` closes the dependency gap without adding any cycle or undeclared work-package edge (`WP-12` already declares `WP-10 -> WP-06` transitively in `§46.2`).

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -382,5 +382,5 @@
 | BD-024 | CLI forms and remedy validation | BD-002, BD-007 | GATE-SURF-01 (CLI); GATE-SURF-02 (9/9 exits, false-only flags, 3/3 malformed envelopes, exact decimal-string round trips, negative decoder controls) |
 | BD-025 | M0 milestone bundle | other producers on M0 `exit` rows of §45.3 | signed exit-stage receipts, the allowlist verdict and the delivered-capability report (§45.1, §6.6) |
-| BD-026 | M1 loader on the two-pack aggdb bundle | BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; GATE-VERIFY-03 FrankenSim pin; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
+| BD-026 | M1 loader on the two-pack aggdb bundle | BD-015, BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; GATE-VERIFY-03 FrankenSim pin; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
 | BD-027 | Material methods, specs, qualification and approvals | BD-026, BD-021 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54 of 65 and the required negative controls |
 | BD-028 | `fquarry-tally` custody and `CustodyTransferEvent` | BD-008, BD-004 | paired (wet_st, dry_st) on every transfer; each event carries its §33 `EffectTransitionKey`, so one reservation accepts distinct partials (35 + 25 dry st) and rejects a replayed one; `CustodyBinProjection` exposes ordered intra-window unload and reclaim |
```

### R6-agy_1-03 — Fix phantom `KA-AGG-09`/`11` in `GATE-VERIFY-04` and finish `R5-cod_4-04` / `R5-cc_1-01` alignment on `BD-057`

`P7 §41.2` (`GATE-VERIFY-04`), `P8 §45.3` (line 113) and `P8 §47` (`BD-057`, line 415) all instruct the clean-host `PlanEvidenceBundle` reproducer to rerun `KA-AGG-01…14`. Across `GEN_registers.md` and all 19 plan parts, **`KA-AGG-09` and `KA-AGG-11` do not exist** (the registered `KA-AGG` numbering skips 9, 11 and 35). An agent implementing `BD-057` from that range will either invent missing fixtures or fail trying to locate them, while omitting registered M0 known answers already owned by its direct dependency `BD-021`: `KA-AGG-15` (`GATE-QUAL-01`), `KA-AGG-16` (`GATE-BLAST-01`), `KA-AGG-18` (`GATE-TALLY-01`), `KA-AGG-21` (`GATE-DEP-01`), `KA-AGG-38` (`GATE-LOGI-01`), and `KAT-AGG-01..15, 18` (`GATE-ACCT-01`).

In addition, two R5 changes were only partially propagated into `BD-057`:

- `R5-cod_4-04` updated `P7 §41.2` and `P8 §45.3` so `GATE-VERIFY-04` reproduces `the KAT-AGG-16 run and disposition` (preventing a clean-host pass/fail conflict when `GATE-FA-01` uses its workpaper fallback), but `BD-057`'s `Done when` in `§47` still says `KAT-AGG-16 rerun` without `and disposition`.
- `R5-cc_1-01` expanded `BD-016` (`GATE-FA-01` M0) to include `KAT-AGG-19`'s local roster half at `455fd0fd` and record its native half as `Ineligible`, but `GATE-VERIFY-04` (`P7 §41.2`, `P8 §45.3`, `BD-057`) still names only `KAT-AGG-16`.

Because `BD-057` already depends on both `BD-021` (parent of all 15 M0 batteries) and `BD-016`, aligning all three locations to rerun `BD-021`'s exact registered M0 roster (`KA-AGG-01..08, 10, 12..16, 18, 21, 38` and `KAT-AGG-01..15, 18`) and reproduce `BD-016`'s `GATE-FA-01` run and disposition (`KAT-AGG-16`, `KAT-AGG-19` local roster half and native `Ineligible` status) eliminates the phantom IDs and closes both R5 seams with zero new dependencies.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -305,8 +305,9 @@
 - **GATE-VERIFY-04 (M0 exit; each milestone report).** On a clean host with no access to the working repositories,
   an automated read-only reproduction from the `PlanEvidenceBundle` does three things. It resolves every pin and
-  source locator, from a remote or from the bundled archive. It reruns the named known answers (KA-AGG-01…14 and
-  KAT-AGG-16 at M0). Reproduce the KAT-AGG-16 run and disposition. FA route admission follows GATE-FA-01.
-  Tag every load-bearing premise with its `EvidenceStatus`. Any unresolved pin or untagged
+  source locator, from a remote or from the bundled archive. It reruns BD-021's M0 known answers (KA-AGG-01..08,
+  10, 12..16, 18, 21, 38 and KAT-AGG-01..15, 18) and reproduces BD-016's GATE-FA-01 run and disposition
+  (KAT-AGG-16, KAT-AGG-19 local roster half and native `Ineligible` status); FA route admission follows
+  GATE-FA-01. Tag every load-bearing premise with its `EvidenceStatus`. Any unresolved pin or untagged
   premise fails. Mutated controls must fail: a removed archive, a HEAD substituted for a pin, and an altered
   untracked generated source. *Fallback:* date moves. *Why:* reproducibility from shipped evidence is the
   precondition for every later independent rerun (ADJ-E1-38).
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -111,5 +111,5 @@
 | M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | date moves (block claim) |
 | M0 | GATE-LEDGER-03 | barrier fault matrix, failed flush and ENOSPC, witnessed clean-host restore and exact retry; original and revised replay; bounded-decoding and event-progress controls | exit | WP-03 | BD-058 | date moves (KILL-LEDGER-1 containment at independently verified scope) |
-| M0 | GATE-VERIFY-04 | clean-host reproduction from the `PlanEvidenceBundle`: every pin resolved, KA-AGG-01…14 and the KAT-AGG-16 disposition reproduced, every premise tagged, 3/3 §41.2 negatives | exit | WP-32 | BD-057 | date moves |
+| M0 | GATE-VERIFY-04 | clean-host reproduction from the `PlanEvidenceBundle`: every pin resolved, BD-021 M0 known answers (KA-AGG-01..08, 10, 12..16, 18, 21, 38; KAT-AGG-01..15, 18) rerun, BD-016 GATE-FA-01 (KAT-AGG-16 and KAT-AGG-19 local half / native `Ineligible`) disposition reproduced, every premise tagged, 3/3 §41.2 negatives | exit | WP-32 | BD-057 | date moves |
 | M0 | INT-SLICE-001 | one mirrored source record → dialect → typed claim with evidence class and receipt, on every verification-runner build | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
 | M0 | INT-SLICE-002 | one fixture parcel → slate → custody lot → reservation → ticket → invoice event → cash on the FA outbox | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
@@ -413,5 +413,5 @@
 | BD-055 | M1 vertical slices on the wedge | BD-054, BD-033, BD-040, BD-041 | INT-SLICE-002 with the wedge plant, INT-SLICE-004 live and INT-SLICE-005 (sealed paired trial → confirmation receipt → independent verification), each with its recorded disposition |
 | BD-056 | Operator data-access package (WP-31) | BD-019 | M0 package reviewed by the evidence lead: data inventory, dialect/join-key map, minimum viable export, grant template, governance and first decision. BD-045 records the partner review or its absence by M2. The owner makes every contact. |
-| BD-057 | `PlanEvidenceBundle` and clean-host reproduction | BD-001, BD-013, BD-016, BD-021 | GATE-VERIFY-04: every pin resolved, KA-AGG-01…14 and KAT-AGG-16 rerun, every premise tagged with its `EvidenceStatus`; 3/3 mutated controls (substituted HEAD, missing archive, altered untracked generated compile input) fail |
+| BD-057 | `PlanEvidenceBundle` and clean-host reproduction | BD-001, BD-013, BD-016, BD-021 | GATE-VERIFY-04: every pin resolved, BD-021 M0 known answers (KA-AGG-01..08, 10, 12..16, 18, 21, 38; KAT-AGG-01..15, 18) rerun, BD-016 GATE-FA-01 (KAT-AGG-16 and KAT-AGG-19 local half / native `Ineligible`) run and disposition reproduced, every premise tagged with its `EvidenceStatus`; 3/3 mutated controls (substituted HEAD, missing archive, altered untracked generated compile input) fail |
 | BD-058 | Storage durability fault matrix | BD-008 | GATE-LEDGER-03 M0: barrier faults, failed flush and ENOSPC, witnessed clean-host restore and exact retry, original and revised replay, bounded-decoding and event-progress controls |
 | BD-059 | Durability profiles, checkpoint and retirement | BD-058 | GATE-LEDGER-03 M1: macOS and Linux `StorageDurabilityProfile`s, checkpoint and pinned-root GC with active old cuts, authorized payload retirement, read freshness, burst and interrupted-import controls on a ledger-level fixture import |
```

### R6-agy_1-04 — Finish two R5 handoffs in `P8`: `GATE-CAP-02` `OPEN-CAP-4` scope (`R5-cc_4-04`) and `BD-045` partner-review tracking (`R5-cod_4-03`)

Two R5 edits landed in their home prose or neighbouring rows without updating the corresponding `P8` handoff text that generated bead bodies read:

1. **`GATE-CAP-02` (`P3C §26.8` vs `P8 §45.3` line 223, `R5-cc_4-04`).** `P3C §26.8` now states that `GATE-CAP-02` runs the `DealCleanRoom` controls in whatever state `OPEN-CAP-4` leaves at the M4 cut: by default (`Disabled`), clean-room reads/exports/admissions must refuse `FQUARRY-REF-462`, `DealCase.clean_room` stays `None`, and an own-authorized supply invoice with a competitor passes without leaking into rival-strategy models; active isolation, withdrawal and disposal controls are added only after counsel admits the room. `P8 §45.3` line 223 still reads `` `DealCleanRoom` isolation, withdrawal, disposal and own-transaction controls when OPEN-CAP-4 admits it ``, wrongly gating the own-transaction control on room admission and omitting the default disabled-state `FQUARRY-REF-462` refusals.
2. **`BD-045` partner-review disposition (`P8 §46.3`/`BD-056` vs `BD-045`, `R5-cod_4-03`).** `R5-cod_4-03` updated `§46.3` (`Track the partner-review disposition within the M2 epic. Record an absent review as pending.`) and `BD-056` (`BD-045 records the partner review or its absence by M2.`), but `BD-045`'s own `Done when` row (line 403) omits it. Because `plan_to_beads.py` builds `BD-045.md` from `BD-045`'s row without quoting `§46.3` or `BD-056`'s `Done when`, an agent splitting the M2 epic from `BD-045.md` alone never sees the partner-review tracking requirement.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -221,5 +221,5 @@
 | M4 | GATE-VERIFY-01 | every M4 stage receipt | exit | WP-06 | BD-047 | date moves |
 | M4 | GATE-VERIFY-02 | lint: every M4 stage has a roster or OC calculation; every FACT anchored | exit | WP-06 | BD-047 | date moves |
-| M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes; `DealCleanRoom` isolation, withdrawal, disposal and own-transaction controls when OPEN-CAP-4 admits it | exit | WP-27 | BD-047 | date moves |
+| M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes; own-transaction control and `DealCleanRoom` controls in the state OPEN-CAP-4 leaves (disabled `FQUARRY-REF-462` refusals by default; active isolation, withdrawal and disposal only when counsel admits the room) | exit | WP-27 | BD-047 | date moves |
 | M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | date moves on authority, integrity or reconciliation breach; narrow: independently verified desk tier on a company-only coverage shortfall |
 | M4 | GATE-FA-01 | book admission: pin, spike, two held closes and release receipts (§39.7) | capability | WP-27 | BD-047 | KILL-PROG-FA |
@@ -401,5 +401,5 @@
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
 | BD-044 | M1 milestone bundle | BD-025, BD-064, BD-065 and other producers on `exit` rows claimed at M1 (M1 and M0–M1) | assembles the signed exit-stage receipts already issued, incl. BD-064's GATE-SCOPE-01 and BD-065's GATE-VERIFY-01/02 receipts, and the delivered-capability report (§45.1, §6.6); produces no stage receipt itself |
-| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards, operating loop, FP-1/2/4 and the integrated season | BD-044, BD-050, BD-052, BD-053, BD-055, BD-056, BD-063 | split all M2 rows, including WP-01, WP-06 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45). FA-1 acceptance cites the T0 recipe proof without depending on optional T1; FA-2 cites §22.8 rail/yard and transfer receipts. The split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052 and BD-053): an independent disposition, with only qualified scope routed to the dependent capability |
+| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards, operating loop, FP-1/2/4 and the integrated season | BD-044, BD-050, BD-052, BD-053, BD-055, BD-056, BD-063 | split all M2 rows, including WP-01, WP-06 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45). FA-1 acceptance cites the T0 recipe proof without depending on optional T1; FA-2 cites §22.8 rail/yard and transfer receipts. The split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052 and BD-053) and tracks the WP-31/BD-056 partner-review disposition (recording an absent review as pending by M2): an independent disposition, with only qualified scope routed to the dependent capability |
 | BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split all M3 rows including WP-01, WP-06 and WP-20's GATE-TWIN-DEC-01; keep FA-3 water closure, FA-3 fidelity, field physics and two-period accounting dispositions separate |
 | BD-047 | M4 epic: company tier, capital and scoped FA book admission | BD-046 | split all M4 rows including WP-01 and WP-06; qualify only admitted scopes; posted-book scope requires WP-26's two-period receipt |
```

## Rulings challenged

None.

## Checked and fine

Verified `P01_lead.md`, `P7_lead.md`, `P8_lead.md` and `PD_lead.md` in full (`P01_lead.md` and `PD_lead.md` confirmed steady-state with zero changes). Checked every R5 change from `I5_lead_P01-P7-P8-PD.md` (all 7 changes plus the E1 seam pass) and all 31 part changes in `I5_lead_R5_parts.md` for propagation into P01, P7, P8 and PD (only the gaps in `R6-agy_1-03` and `R6-agy_1-04` remained). Recomputed every quantitative formula, OC probability, binomial bound, request α sequence, dispatch pilot sizing, EVSI/regret table, Whiten two-bin step, bridge-formula table parity, custody/reclaim schedule, royalty/depletion chain and DCF figure across P01, P7 and PD with `python3 -I`; all match. Audited all 96 gates (164 §45.3 stage rows) side-by-side against their home sections across all 19 parts — including manual verification of all 25 mixed and narrow exit rows beyond `audit_fallbacks.py`'s scope — plus all 38 §46.2 work packages, all 81 baseline generated beads and transitive dependency closures, section/appendix/ADJ/FQUARRY-REF/type cross-references (`BoundStatuses`/`BoundDisposition` and `PublicHidingCommitment` seams), and `MOR_CASE.md` E### anchors. Baseline tool runs all exited 0 (`gen_registers.py` 963 ids / 0 problems, `assemble_plan.py --check` 48 sections + 10 appendices, `audit_fallbacks.py` 93 exit stages / 0 findings, `check_adr_rationale.py` 164 ADRs / 0 flagged, `audit_surface.py` 0 findings, `plan_to_beads.py` 81 beads / 293 edges / 0 cycles / 0 undeclared WP edges).
