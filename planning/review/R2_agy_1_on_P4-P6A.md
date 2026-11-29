# R2 — agy_1 review of P4 and P6A

Reviewed files: `planning/plan_parts/P4.md` (§§28–31) and `planning/plan_parts/P6A.md` (§§35–37, 39). Round 1
(`planning/review/R1_cod_2_on_P4-P6A.md`, integrated in `planning/review/I1_cod_4_P4.md` and
`planning/review/I1_agy_2_P6A.md`) and rulings `ADJ-R1-1..3` (`planning/brenner/analyses/ADJ_lead_X1-X8.md`
§12) were respected and not re-proposed. All sibling pins, crate names, versions, features and source paths
were checked read-only against `/Users/jemanuel/projects/` (`frankensim@1db0c11699`, `franken_mining@f3134cb2`,
`franken_accounting@455fd0fd` strictly via `git show 455fd0fd:<path>`, `asupersync@v0.7.0`,
`frankensqlite@v0.5.1`, `fastmcp_rust@v0.14.0`, `frankentui@v0.11.1`, `franken_markdown@v0.9.0`,
`franken_networkx@16d42659c`/`v0.4.1`, and `frankenscipy@v0.5.1`).

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-agy_1-01 | P6A:§37.4 | implementability | major | Pin `frankensim@1db0c11699` transitive leaf-lift closures (`fs-rand` → `fs_math::{det,dd,eft}`) and warn off `fs-math`/`fs-evidence` crate edges |
| R2-agy_1-02 | P6A:§35.7, §36.7, §37.7, §39.7 | seam | major | Align all eight P6A gates with `P8_lead` §§45.3/46/47 WP/BD owners, treatments, `ADJ-R1-2/3`, `KILL-PROG-MATDB`, and `455fd0fd` source anchors |
| R2-agy_1-03 | P4:§28–31; P6A:§35.2 | seam | major | Bind all eight P4 gates to `P8_lead` §§45.3/46/47 WP/BD owners (incl. `GATE-TWIN-DEC-01` `BD-045, BD-046`) and number six bare `ADJ-X*` refs |
| R2-agy_1-04 | P4:§29.6–30.7; P6A:§35.6–37.6 | ergonomics | major | Fix unparseable refusal next-actions and undeclared CLI flags (`corpus audit --manifest`, `twin` flags, `quality evaluate-use`, `plant compare-tiers`, `aggdb query`, `robot-docs tour`) |
| R2-agy_1-05 | P4:§28.3, §29.3, §30.3, §31.3 | implementability | minor | Add concise one-sentence `*Why:*` rationales to the eight P4 ADRs whose rationale is not explicitly stated (`ADR-TWIN-01, 02, 04, 05, 06, 07, 09, 10`) |
| R2-agy_1-06 | P6A:§35.3, §36.3, §37.3, §39.3 | implementability | minor | Add concise one-sentence `*Why:*` rationales to the ten P6A ADRs whose rationale is not explicitly stated (`ADR-SUB-02..04, ADR-RT-01, ADR-SCOPE-01..02, ADR-ACCT-21..24`) |

## Changes

### R2-agy_1-01 — Pin `frankensim@1db0c11699` transitive leaf-lift closures and crate-edge hazards

Read-only inspection of `/Users/jemanuel/projects/frankensim` at `1db0c11699` revealed two concrete leaf-closure
traps missing from `P6A.md` §37.4 L468–470 (which currently notes only `fs-ivl` needing `fs_math::eft`):
1. `git -C /Users/jemanuel/projects/frankensim show 1db0c11699:crates/fs-rand/src/lib.rs` imports `fs_math::det`,
   `crates/fs-math/src/det.rs` imports `crate::dd::Dd`, and `crates/fs-math/src/dd.rs` imports
   `crate::eft::{quick_two_sum, two_prod, two_sum}`. Meanwhile `crates/fs-math/Cargo.toml` carries an
   out-of-repo sibling path dependency `fsci-special = { path = "../../../frankenscipy/crates/fsci-special",
   version = "=0.4.0" }`. Lifting `fs-rand` Philox therefore requires lifting leaf files `fs_math::{eft, dd,
   det}` — never the `fs-math` crate.
2. `crates/fs-evidence/Cargo.toml` at `1db0c11699` depends on `fs-qty` (`#![feature(generic_const_exprs)]`), so
   lifting the evidence colour/class/bounds algebra must copy only the pure-Rust leaf modules
   (`crates/fs-evidence/src/{color,claim_class,useful_bound}.rs`), never the `fs-evidence` crate.

Recording both transitive leaf closures directly in §37.4 prevents implementing agents from breaking stable
builds or pulling hidden out-of-repo path edges into `main`.

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -465,11 +465,15 @@
 
 `registries/lifts.toml` records original blobs, their SHA-256, local digests, adapter diff and complete transitive
 file set. A consumed record matches after pin updates or is requalified. `xtask check-lifts` walks the closure
-and `xtask check-lift-drift` reports changed upstream blobs. Safe candidates at `1db0c11699` are `fs-rand` Philox,
-`fs-blake3`, deterministic helpers in `fs-math`, the evidence colour/class/bounds algebra and `fs-ivl` expansion
-and predicates. For the last lift include `fs_math::eft` and its required files (ADJ-X1-5, B1 §6.2). Require
-vectors for Philox keys, hash parity, bound/evidence transitions and degenerate geometry. Exact predicates can
-serve a qualified compiled producer within the §36 atlas (ADJ-X1-7).
+and `xtask check-lift-drift` reports changed upstream blobs. Safe leaf candidates at `1db0c11699` are `fs-rand`
+Philox, `fs-blake3`, deterministic leaf helpers in `fs-math` (`eft.rs`, `dd.rs`, `det.rs`), the pure-Rust evidence
+colour/class/bounds algebra (`fs-evidence/src/{color,claim_class,useful_bound}.rs`) and `fs-ivl` expansion and
+predicates. Keep lifts at the leaf-file level: `fs-rand/src/lib.rs` imports `fs_math::det` (which needs
+`fs_math::{dd,eft}`) and `fs-ivl/src/expansion.rs` imports `fs_math::eft`, while `crates/fs-math/Cargo.toml`
+carries an out-of-repo path edge to `../../../frankenscipy/crates/fsci-special =0.4.0` and
+`crates/fs-evidence/Cargo.toml` pulls nightly-only `fs-qty` (`#![feature(generic_const_exprs)]`) (ADJ-X1-5,
+B1 §6.2). Require vectors for Philox keys, hash parity, bound/evidence transitions and degenerate geometry. Exact
+predicates can serve a qualified compiled producer within the §36 atlas (ADJ-X1-7).
 
 **DESIGN.** Persist method edition, axes, units, original reported text, source snapshot, evidence class and
 support. Keep mineral, lithology, source facility and product sample as distinct identities. The TxDOT key
```

### R2-agy_1-02 — Align all eight P6A gates with `P8_lead` §§45.3, 46–47 and `455fd0fd` pin sources

Cross-checking every gate in `P6A.md` against `P8_lead.md` §§45.3, 46.2, 47 and `ADJ-R1-2/3` found four staging
and anchor gaps:
1. **`INT-NUM-001` (§35.7 L169, L192–197):** `P8_lead.md` §45.3 stages `INT-NUM-001` as three `exit` rows — M0
   (`WP-10/BD-021`: 50 `H-RAYON` cases × 1/4/16 threads = 150 outputs + M0 HiGHS/SciPy oracles), M1
   (`WP-14/BD-031`: production campaign LP vs HiGHS), and M1 (`WP-13/BD-029`: production Tally WLS vs SciPy) —
   with `date moves on oracle mismatch; narrow: fixed witnessed thread configuration`. `P6A.md` §35.7 omits all
   three WP/BD bindings and the fallback split.
2. **`GATE-SCOPE-01` (§36.7 L358–364):** `P8_lead.md` §45.3 stages `GATE-SCOPE-01` as an `exit` row at every
   milestone M0–M4 (`WP-01`, `BD-001/044/045/046/047`) with hard-stop `date moves (KILL-SCOPE-1)`. `P6A.md` §36.7
   omits the WP/BD bindings, M2–M4 allowlist exits and `ADJ-R1-2/3` disposition wording.
3. **`GATE-MATDB-01` & `GATE-FSIM-DRIFT` (§37.7 L541–563):** `P8_lead.md` §45.3 stages `GATE-MATDB-01` at M0
   (`WP-10/BD-021`) and M1 (`WP-12/BD-026`, paired with `GATE-VERIFY-03` FrankenSim pin) with narrowing fallback
   `KILL-PROG-MATDB`, and stages `GATE-FSIM-DRIFT` as an M1 `monitor` (`WP-12/BD-026`, non-blocking). `P6A.md`
   §37.7 omits the WP/BD owners, does not label `GATE-FSIM-DRIFT` as a `monitor`, and omits `KILL-PROG-MATDB`
   (listing only `KILL-QUAL-UPSTREAM` and `KILL-PLANT-T1`).
4. **`GATE-FA-01` & `GATE-ACCT-02` (§39.7 L776–836):** `P8_lead.md` §45.3 distinguishes M0 `exit` (`WP-10/BD-016`)
   and M1 `exit` (`WP-18/BD-042`, paired with `GATE-VERIFY-03`) from M2–M3 `GATE-ACCT-02` `capability`
   (`WP-26/BD-046`) and M4 `GATE-FA-01` book-admission `capability` (`WP-27/BD-047`, paired with `GATE-VERIFY-03`).
   `P6A.md` §39.7 omits those WP/BD owners, treatments and `ADJ-R1-2/3` wording. Also anchor `region` vs
   `location` directly to pin `455fd0fd` via `git show 455fd0fd:crates/fa-model/src/ids.rs` (`DIMENSION_KINDS`,
   L444–485: 8 kinds including `region`, excluding `location`) and refine `intake.rs` lines from `19,70–101` to
   exact `18–19,70–103@455fd0fd` (`MAX_INTAKE_BATCH_BYTES` on L18, `read_bounded` closing brace on L103).

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -166,7 +166,7 @@
 | GATE-SUB-STABLE-01 | M0, both native targets | 2/2 slim+process stable builds for stable Pass |
 | GATE-STACK-USE-01 | M0; every Consume row/target change | Graph, rights, use, behavior and feature checks pass |
 | INT-AS-001 | M0 native intake, M1 normal wedge | One runtime ID, live context, lab/native lifecycle controls |
-| INT-NUM-001 | M0–M1 per oracle case/build | Owned small kernels match registered exactness/tolerance |
+| INT-NUM-001 | M0 (WP-10/BD-021), M1 (WP-13/BD-029, WP-14/BD-031) | Owned kernels match HiGHS/SciPy oracles; 50-case thread parity |
 
 The two native targets are `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu`. For GATE-SUB-STABLE-01
 both runs use the same package release and effective profile. A stable failure remains in the gate record.
@@ -189,12 +189,14 @@
 ordinary-route intake fixture; WP-17 repeats the relevant assertions through the M1 wedge command before
 its integration witness qualifies.
 
-**TARGET.** INT-NUM-001 records oracle build, cases, tolerances, residuals and maximum error. For a threaded
-oracle comparison register the 50 frozen cases from B1's `H-RAYON` protocol and repeat at 1, 4 and 16 threads.
-There are 150 outputs per oracle build for this battery. Require 50/50 matching triples to claim bitwise thread
-parity there. On divergence keep reference runs fixed to a witnessed configuration and compare owned exact
-small LPs with HiGHS and compare binomial/alpha bounds and WLS with SciPy. Sparse PDLP also needs an
-independently verified feasible incumbent and certified bound (§§16, 21, ADJ-X4-2, ADJ-X5-4).
+**TARGET.** INT-NUM-001 is staged as three §45.3 `exit` rows: M0 (`WP-10/BD-021`) runs the 50 frozen cases from
+B1's `H-RAYON` protocol at 1, 4 and 16 threads (150 outputs per oracle build) plus M0 owned small-LP vs HiGHS
+and binomial/alpha bounds vs SciPy; M1 adds production campaign-LP parity vs HiGHS (`WP-14/BD-031`) and
+production Tally WLS parity vs SciPy (`WP-13/BD-029`). Record oracle build, cases, tolerances, residuals and
+maximum error. Require 50/50 matching triples to claim bitwise thread parity; an oracle mismatch moves the date,
+while thread divergence narrows to a fixed witnessed thread configuration with no thread-parity claim (ADJ-R1-2).
+Sparse PDLP also needs an independently verified feasible incumbent and certified bound (§§16, 21, ADJ-X4-2,
+ADJ-X5-4). Only an independent verifier `Pass` closes any §35.7 stage (ADJ-R1-3).
 
 - **KILL-SUB-RUNTIME.** If INT-AS-001 still fails after one M0 fix cycle (BET-4), use the bounded std
   threads/sockets supervisor for authorized local work with the same owned obligation and recovery contract.
@@ -355,13 +357,15 @@
 
 ### 36.7 Gates and kills
 
-- **GATE-SCOPE-01 (M0 onward TARGET).** Require exact membership (`7` main at M0 and `7 + 5 = 12` at M1,
-  excluding `xtask`, and `≤ 2` ingest through M1), zero undeclared releases or dependency back-edges and zero active
-  routes outside the scope/verb intersection. On a frozen control suite, accept 1/1 known-good scope and
-  detect all 7 negatives: unscheduled local crate, out-of-milestone verb, forbidden edge, drifted feature
-  manifest, silent stand-in for a missing real input, active alias to an unavailable route, and unparseable
-  refusal remedy. The unscheduled crate control includes a 13th main member at the M1 ceiling.
-  Require authored receipts and independently reproduced dispositions before marking Pass (IW-13).
+- **GATE-SCOPE-01 (M0–M4 `exit` TARGET; WP-01, BD-001/044/045/046/047).** Require exact milestone membership
+  (`7` main at M0, `7 + 5 = 12` at M1 excluding `xtask` and `≤ 2` ingest through M1, then the admitted §36.4/§45.2
+  crate, closure and verb allowlists at M2–M4, including conditional `fquarry-geo`), zero undeclared releases or
+  dependency back-edges and zero active routes outside the scope/verb intersection. On a frozen control suite,
+  accept 1/1 known-good scope and detect all 7 negatives: unscheduled local crate, out-of-milestone verb, forbidden
+  edge, drifted feature manifest, silent stand-in for a missing real input, active alias to an unavailable route,
+  and unparseable refusal remedy. The unscheduled crate control includes a 13th main member at the M1 ceiling.
+  A failure moves the milestone date under KILL-SCOPE-1 (§45.3, ADJ-R1-2). Only an independent verifier `Pass`
+  closes a stage; `PassSelfVerified` leaves it open (IW-13, ADJ-R1-3).
 - **KILL-SCOPE-1.** Stop promoting the offending package or route on any active scope or evidence-identity breach.
   Use the last qualified allowlist and registered wedge command. If its required evidence is unavailable, keep
   the capability pending. Preserve the evidence of drift for the scope owner.
@@ -538,28 +542,31 @@
 
 ### 37.7 Gates and kills
 
-- **GATE-MATDB-01 (M0–M1 TARGET, §18, ADJ-X1-1).** Require a lawful positive, 2/2 independently built packs,
-  exact claim IDs, canonical values, unit mappings, full usage digests and refusal readback. Require 5/5
-  registered negatives (mixed v3/constitutive profile, wrong program, missing selector, numeric CoTE, unsupported
-  `Validated` promotion). Exercise two rows with identical producer/material/property and different programs,
-  values and project flags; bind the index digest, refuse a swapped claim mapping, and compare both scoped
-  readbacks before promotion. Hold bulk authoring until this minimum passes. Each admitted family then requires
+- **GATE-MATDB-01 (M0 `exit` WP-10/BD-021; M1 `exit` WP-12/BD-026, §18, ADJ-X1-1).** M0 requires a lawful
+  positive, 2/2 independently built packs, exact claim IDs, canonical values, unit mappings, full usage digests
+  and refusal readback, plus 5/5 registered negatives (mixed v3/constitutive profile, wrong program, missing
+  selector, numeric CoTE, unsupported `Validated` promotion). Exercise two rows with identical
+  producer/material/property and different programs, values and project flags; bind the index digest, refuse a
+  swapped claim mapping, and compare both scoped readbacks before bulk authoring. M1 qualifies the loader path on
+  the pinned FrankenSim build (`GATE-VERIFY-03`, `WP-12/BD-026`) or closes on an independently receipted
+  fixed-fixture fallback under KILL-PROG-MATDB (§42.2, §45.3, ADJ-R1-2/3). Each admitted family then requires
   100% independent transcription agreement and 100% reader, identity and false-friend controls on a nonempty
   roster. Reuse GATE-QUAL-01 for method and true catalogue controls. Synthetic positive parity does not supply a
   lawful catalogue release.
-- **GATE-FSIM-DRIFT (from M1; quarterly and every affected pin change TARGET).** Require 1 FrankenSim git revision
-  across readers, registered lifts and parity tools. Match all `N/N` declared original blobs for that pin and
-  all `N/N` local adaptation records. Re-run the nonempty parity fixtures, compiler semantics/headers check,
-  maturity and evidence-ceiling probes. Record regressions before re-admission. A changed digest alone has no
-  default promotion or automatic refresh.
+- **GATE-FSIM-DRIFT (M1 `monitor`, WP-12/BD-026; quarterly and every affected pin change).** Non-blocking monitor
+  (§45.3, ADJ-R1-2): require 1 FrankenSim git revision across readers, registered lifts and parity tools, matching
+  all `N/N` declared original blobs and `N/N` local adaptation records. Re-run the nonempty parity fixtures,
+  compiler semantics/headers check, maturity and evidence-ceiling probes; withhold any affected pack on regression.
+  A changed digest alone has no default promotion or automatic refresh.
 - **GATE-PLANT-01 / GATE-PLANT-03** (§16). `b1_whiten_circuit_test.py` reproduces the direct adapter's missing
   70.699661/250 and 85.340289/400 tph (28.2799% and 21.3351% in the two synthetic dry-feed cases, ADJ R11). Explicit
   `(I − C)f` restores mass parity within `2.9e−14 tph` in that fixture. Include zero classified feed and the
   trapped-class negative. Algebraic parity qualifies only the circuit math. Promotion still needs the
   registered supported decision/feasibility flip and compute envelope at M2 (ADJ-X1-6, ADJ-P-12).
-- **KILL-QUAL-UPSTREAM** (§18). Rights, parity or maintainer rejection keeps the feeder local. Preserve the
-  eligible local typed cards and fixed-fixture analog. **KILL-PLANT-T1** (§16) retains T0 slates when Whiten
-  adds no supported decision value or fails the paired budget.
+- **KILL-PROG-MATDB** (§42.2) / **KILL-QUAL-UPSTREAM** (§18). Failed loader parity withholds the pack and narrows
+  to eligible typed local cards or the admitted fixed-fixture analog; upstream rights or maintainer rejection keeps
+  the independently qualified local pack local. **KILL-PLANT-T1** (§16) retains T0 slates when Whiten adds no
+  supported decision value or fails the paired budget.
 
 ### 37.8 OPEN, upstream asks and claim ceiling
 
@@ -775,9 +782,10 @@
 
 **FACT (source pin).** The native reviewed-feed caps are 128 rows, 32 summary legs and 8,192 canonical detail
 bytes (E414, `crates/fa-journal/src/external_subledger.rs:38–40,132–163@455fd0fd`). The 8,192-byte intake
-buffer (`crates/fa-cli/src/intake.rs:19,70–101@455fd0fd`, ADJ R5) is a read chunk; the operation's registered
-budget separately limits raw input (`MAX_INTAKE_BATCH_BYTES = 64 MiB` / document store limit). For the
-deliberately minimal fixture encoding, 65 header bytes plus 73 bytes per dimensionless row implies
+buffer (`crates/fa-cli/src/intake.rs:18–19,70–103@455fd0fd`, ADJ R5) is a read chunk; the operation's registered
+budget separately limits raw input (`MAX_INTAKE_BATCH_BYTES = 64 MiB` / document store limit). At `455fd0fd`,
+`DIMENSION_KINDS` (`crates/fa-model/src/ids.rs:444–485@455fd0fd`) registers `region` and omits `location`. For
+the deliberately minimal fixture encoding, 65 header bytes plus 73 bytes per dimensionless row implies
 `floor((8192 − 65)/73) = 111` rows. At 111/112/128 rows the sizes are 8,168/8,241/9,409 bytes. A larger header
 or dimensions reduce the feasible count. Preflight canonical detail bytes, legs and rows, and bound raw JSON
 under the bridge's route budget. The gross fold and independent review are separately required (E419–E420,
@@ -790,7 +798,8 @@
 qualification remains pending. Reproduce through the pinned native binary and record exact argv, byte counts,
 exit and envelope, body and binary digests, receipts and effect-count oracle.
 
-**TARGET (GATE-FA-01).** M0 runs KAT-AGG-01..15 under GATE-ACCT-01 and KAT-AGG-16 at the pinned FA build.
+**TARGET (GATE-FA-01; §45.3 stages).** M0 `exit` (`WP-10/BD-016`, narrow fallback KILL-FA-BRIDGE) runs
+KAT-AGG-16 at the pinned `455fd0fd` build (alongside GATE-ACCT-01 KAT-AGG-01..15 in `BD-021`).
 Register the KAT-AGG-16 observations below. Use the source arithmetic and working-tree observations to set
 cases and record actual outcomes independently on the target pin.
 
@@ -805,7 +814,8 @@
 | Lost ack, same capability | Exact plan recovers original entry/sequence, one effect |
 | Lost ack, rotated capability | Matching receipt proves one effect; read miss at a stale or partial cut exits 9 |
 
-At M1, extend through the runtime module's normal command. Register abort before send, after-persist/before-send
+At M1 `exit` (`WP-18/BD-042`, paired with `GATE-VERIFY-03` on the pinned build; narrow fallback KILL-FA-BRIDGE),
+extend through the runtime module's normal command. Register abort before send, after-persist/before-send
 restart, lost receipt after commit, unchanged and rotated grants, duplicate delivery, changed bytes under the
 same key, wrong book/effect receipt and close restart. Race a native invoice and a reviewed summary containing
 the same economic effect; repeat with a second partition or generation while the first is unknown, and assert
@@ -825,10 +835,13 @@
 pure-Rust fold versus FA. Require exact cents and roster agreement for every sampled case before promotion.
 Record measured per-call and end-to-end cost separately.
 
-**TARGET.** M2–M3 uses GATE-ACCT-02 for 2/2 held, tenant-approved period closes. M4 admission requires all
-prior gates, independently witnessed authenticated review/recovery, release scope and measured operating
-budget. GATE-AUTH-06 (§33) covers the accountable company disposition. The aggregate of all posted claims
-traces to matching receipts. Any unsupported consolidation remains a separately scoped worksheet.
+**TARGET.** M2–M3 stages GATE-ACCT-02 as a `capability` (`WP-26/BD-046`, fallback KILL-PROG-FA) for 2/2 held,
+tenant-approved period closes. M4 stages GATE-FA-01 book admission as a separate `capability` (`WP-27/BD-047`,
+paired with `GATE-VERIFY-03` on the FA book pin; fallback KILL-PROG-FA), requiring all prior gates, independently
+witnessed authenticated review/recovery, release scope and measured operating budget. GATE-AUTH-06 (§33) covers
+the synthetic company exit independently of book admission. Only an independent verifier `Pass` closes any stage
+(§40.5, ADJ-R1-2/3). The aggregate of all posted claims traces to matching receipts. Any unsupported
+consolidation remains a separately scoped worksheet.
 
 **KILL-FA-BRIDGE (BET-8, §25).** Freeze promotion on duplicate effects, unknown completeness, broken SoD,
 failed conformance or misleading book claims. Fall back to the signed local outbox and Workpapers, with
```

### R2-agy_1-03 — Bind all eight P4 gates to `P8_lead` §§45.3/46/47 WP/BD owners and number bare `ADJ-X*` refs

1. `P4.md` currently names WP/BD owners only for `GATE-TWIN-02` (`WP-29/BD-051`) and `GATE-TWIN-07`
   (`WP-29/BD-051`, `WP-20/BD-045`), leaving the other six P4 gates unbound to their `P8_lead.md` §§45.3/46/47
   owners: `GATE-TWIN-01` (`M0 exit`, `WP-10/BD-021`), `GATE-TWIN-03` & `GATE-TWIN-04` (`M2 capability`,
   `WP-20/BD-045`), `GATE-TWIN-05` (`M2 capability`, `WP-20/BD-045`), `GATE-TWIN-06` (`M3 capability`,
   `WP-25/BD-046`), and `GATE-TWIN-DEC-01` (`M2–M3 capability`, `WP-20 / BD-045, BD-046` — registered at M2 and
   claimed at M3).
2. Six bare section-level ruling citations (`ADJ-X4` on `P4.md` L486, L725, L767; `ADJ-X6` on `P4.md` L766,
   L785; `ADJ-X1` on `P6A.md` L25) do not match a numbered ruling in `ADJ_lead_X1-X8.md`. Replace each with its
   exact numbered ruling (`ADJ-X4-3`, `ADJ-X6-5`, `ADJ-X6-5/6`, `ADJ-X1-1`).

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -176,8 +176,8 @@
 
 | TARGET | Arithmetic, witness and consequence |
 |---|---|
-| GATE-TWIN-01 · M0 semantics | All 12 base fixtures from B6 §6.9 and 3 added adversarial controls must pass, 15/15. |
-| GATE-TWIN-02 · M1 identity | Recover frozen must-find controls, then require 0/60 material A-grade errors. |
+| GATE-TWIN-01 · M0 `exit` (WP-10/BD-021) | All 12 base fixtures from B6 §6.9 and 3 added adversarial controls must pass, 15/15. |
+| GATE-TWIN-02 · M1 `exit` (WP-29/BD-051) | Recover frozen must-find controls, then require 0/60 material A-grade errors. |
 
 The §45.3 stage register governs exit and capability scope. Only an independent `Pass` closes those stages.
 `PassSelfVerified` leaves it open. An independently admitted fallback narrows scope and keeps the original
@@ -396,7 +396,7 @@
 
 ### 29.8 Gates and kills
 
-**TARGET · GATE-TWIN-03 (M2 publisher reconciliation capability)** Freeze one reference edition per metric.
+**TARGET · GATE-TWIN-03 (M2 `capability`, WP-20/BD-045)** Freeze one reference edition per metric.
 Report relative absolute error `abs(rollup - published) / abs(published)` for positive quantities. R8 B1 annual U.S.
 commodity tolerance is 3%. B2 state annual tolerance is 10% at or above 30 million metric tonnes and 20% below
 on the matched producer-report basis. B3 uses absolute percentage-point (pp) error ≤3 pp on Q1 share for a frozen
@@ -416,9 +416,9 @@
 version part of the forecast target key. Freeze production versus shipments, unit, freight basis, acquisitions
 and comparable prior period before comparison. E018, E1018, ADJ-X6-4.
 
-**TARGET · GATE-TWIN-04 (M2 transfer capability, pending)** At one measured support, assign 30 independent primary
-blocks and require 25 successes. Before outcomes open, freeze the assigned roster, link rules, minimum row and mass
-coverage by stratum, and common baseline cohort. Keep unmatched, suppressed and ancestry-unresolved blocks in
+**TARGET · GATE-TWIN-04 (M2 `capability`, WP-20/BD-045, pending)** At one measured support, assign 30 independent
+primary blocks and require 25 successes. Before outcomes open, freeze the assigned roster, link rules, minimum row
+and mass coverage by stratum, and common baseline cohort. Keep unmatched, suppressed and ancestry-unresolved blocks in
 assigned coverage. Shared or unproved ancestry and below-target coverage preclude success. If the mass denominator
 is unverifiable, report conditional diagnostics on the determinable cohort and keep broader transfer pending.
 Each success has ≥75% coverage of registered 80% intervals, WIS (weighted interval score) at or below the frozen
@@ -483,7 +483,7 @@
 | Nearest qualified delivered cost at fixed prices (H-B4-A, ADJ-X4-1) | DOWNGRADE | Baseline after legal checks. |
 | Dated metro topology (H-B6-C, ADJ-X6-5/6) | AMEND | Candidate graph plus independent segment certificates. |
 | Capacity-constrained fulfilment (H-B4-B, ADJ-X4-2) | AMEND | Conditional allocation with explicit shortages. |
-| Local elasticities or rival strategy inferred from public margins (H-B4-C, ADJ-X4) | KILL | Use scenario demand. |
+| Local elasticities or rival strategy inferred from public margins (H-B4-C, ADJ-X4-3) | KILL | Use scenario demand. |
 
 ### 30.3 Decisions
 
@@ -689,7 +689,8 @@
 
 ### 30.8 Gates and kills
 
-**TARGET · GATE-TWIN-05 (M2 tabular FA-5 capability)** Replay North Troy and both yards at historical dates,
+**TARGET · GATE-TWIN-05 (M2 tabular FA-5 `capability`, WP-20/BD-045)** Replay North Troy and both yards at
+historical dates,
 with an out-of-scope control. For discovery, an independent evaluator commits the Denison and lookalike labels
 before the run. Freeze the general dated corpus, destination roster, code, seeds and scoring rules. Run ordinary
 candidate search without target-specific seeds, manual graph edits or evaluator labels. Cite the input rows and
@@ -712,7 +713,8 @@
 are grouped before counting. The tail describes the 24/30 threshold and gives no joint power for all criteria.
 B6 §6.9, X6 §§1/4, ADJ-X6-5.
 
-**TARGET · GATE-TWIN-06 (M3 spatial FA-5 capability)** Reproduce admitted tabular claims on the spatial graph with
+**TARGET · GATE-TWIN-06 (M3 spatial FA-5 `capability`, WP-25/BD-046)** Reproduce admitted tabular claims on the
+spatial graph with
 matching cuts and dispositions. Require exact stock settlement at the registered quantum, the GATE-TWIN-05 route
 fixture criteria on applicable spatial cases and zero scope promotions from geometry alone. Score independent
 footprint checks at their own dates, support and label tolerance. A geography producer substitution reruns
@@ -722,7 +724,7 @@
 transfer mass suspends affected reach/fulfilment outputs. Keep `CandidateMetroMap` and scoped evidence
 as fallback. If spatial qualification misses, keep admitted tabular FA-5 with external compiled geometry.
 The adjudicated removal of the eight-metro-quarter gate leaves route, reconciliation and support-specific
-quantity evidence as separate release conditions. ADJ-X4, ADJ-X6-5/6.
+quantity evidence as separate release conditions. ADJ-X4-3, ADJ-X6-5/6.
 
 ### 30.9 OPEN
 
@@ -763,8 +765,8 @@
 |---|---|---|
 | Same-report point rake (H-B6-A, X6 §2A) | KILL | Frozen comparator for aggregation and action sensitivity. |
 | Fitted posterior (H-B6-B, ADJ-X6-3/5, IW-03) | DOWNGRADE | Conditional draws and separate stresses. |
-| Default bounds engine (H-B6-D, ADJ-X6, X6 §2D) | DOWNGRADE | Certified bounds at a common information cut. |
-| Above-floor price choice (H-B4-D2, ADJ-X4) | DOWNGRADE | Bounds until controlled own-price evidence. |
+| Default bounds engine (H-B6-D, ADJ-X6-5, X6 §2D) | DOWNGRADE | Certified bounds at a common information cut. |
+| Above-floor price choice (H-B4-D2, ADJ-X4-3) | DOWNGRADE | Bounds until controlled own-price evidence. |
 
 ### 31.3 Decisions
 
@@ -782,7 +784,7 @@
 admitted worlds can justify a comparative claim under the manifest. Latent future outcomes and private unrelated
 facts stay invisible to both policies at action time. Cost/feasibility assumptions that apply to either policy
 enter the same world. Certification needs paired feasibility across the full registered set. Gate the default
-surface on the DFW cohort in GATE-TWIN-DEC-01. ADJ-X6, ADJ-P-4, BET-3.
+surface on the DFW cohort in GATE-TWIN-DEC-01. ADJ-X6-5/6, ADJ-P-4, BET-3.
 
 **FACT · synthetic evidence value** The same B6 endpoints with 90% versus 10% weight at low A move expected
 quarterly option value from +$22,500 to −$13,500. An independent lower bound of 31,000 available qualified st
@@ -953,7 +955,8 @@
 distance to constraints and ranks before and after admission. Collapsed holdout mechanisms require a revised
 generator and fresh holdout. X6 §§2D/4.
 
-**TARGET · GATE-TWIN-DEC-01 (M2–M3 capability, pending)** Register 30 DFW decision-opportunity blocks. Freeze minimum
+**TARGET · GATE-TWIN-DEC-01 (M2–M3 `capability`, WP-20 / BD-045, BD-046, pending)** Register 30 DFW
+decision-opportunity blocks at M2 and claim the closing disposition at M3 (§45.3). Freeze minimum
 affected volume, evidence, baseline, action timing, cost/horizon and outcome expiry before recruitment. Include
 independently settled route changes, expiry and supply/demand cases. Compare paired actual alternatives with
 held outcomes or independent recomputation at identical support. Score ≥24 actionable and ≥20 material wins

--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -22,7 +22,7 @@
 |---|---|---|
 | Single graph and transitive runtime | KILL (H-B1-A, X1) | Check tooling and negative use-site control |
 | One graph for suite and numerics | KILL (H-B1-B, X1, ADJ-P-1/2/3) | Data, Worker and Oracle contracts |
-| Local typed pack and bounded compiled inputs | RESURRECT (H-B1-C, ADJ-X1) | Early analog and fallback (§37) |
+| Local typed pack and bounded compiled inputs | RESURRECT (H-B1-C, ADJ-X1-1) | Early analog and fallback (§37) |
 | Closure-specific contracts | AMEND (H-B1-D, ADJ-X1-3/4, ADJ-P-2/3) | Build and runtime witnesses |
 | General-purpose libraries | KILL (H-B1-E, X1) | External references and bounded fallback |
 
```

### R2-agy_1-04 — Fix unparseable refusal next-actions and undeclared CLI flags across P4 and P6A

Under `P5.md` §34.5 `INV-SURF-11` and `P6A.md` §36.5/§36.7 (`G-SCOPE-1`, `GATE-SCOPE-01` negative control 7:
*"unparseable refusal remedy"*), every displayed refusal next action must parse under the receiving verb's
registered signature and required flags. Seven concrete mismatches violate that contract:
1. **`P4.md` §29.6 L376 & §29.7 L389:** `fquarry corpus audit --require-noncircular` omits `--manifest <path>`,
   which `P6B.md` §38.7 L436 and L456 require (`fquarry corpus audit --manifest <path> --require-noncircular`).
2. **`P4.md` §29.6 L375 vs §29.7 L384:** `FQUARRY-REF-452` calls `fquarry twin rollup --series <id>
   --native-basis --show-exclusions`, but §29.7 L384 declares neither `[--native-basis]` nor `[--show-exclusions]`
   and requires `--support`, `--vintage`, `--known-at`.
3. **`P4.md` §30.6 L666–668 vs §30.7 L677–682:** `FQUARRY-REF-453`/`454`/`455` invoke `--show-unverified` and
   `--legal-only` (neither declared in §30.7) while omitting the required selector flags declared in §30.7; also
   spell out the actual §20–§22 subcommands (`route check|explain`, `catchment show`, `allocate balance|explain`)
   on L682.
4. **`P6A.md` §35.6 L151 & §36.6 L347:** `FQUARRY-REF-531` and `FQUARRY-REF-533` emit bare `fquarry robot-docs`,
   whereas `P5.md` §34.7 L1127–1130 requires a subcommand (`fquarry robot-docs tour`).
5. **`P6A.md` §37.6 L524–529:** `FQUARRY-REF-204` uses `--raw-only` (absent from `P3A.md` §18.6 L1114
   `fquarry aggdb query --property cote`), `FQUARRY-REF-116` adds undeclared `--property KEY` (versus `P3A.md`
   §18.6 L1113 `fquarry aggdb query --list-methods`), `FQUARRY-REF-210` omits `--ship-at TIME --cut DIGEST`
   required by `P3A.md` §18.7 L1124, and `FQUARRY-REF-831` omits `--window FROM..TO` required by `P3A.md` §16.7
   L610.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -372,8 +372,9 @@
 | FQUARRY-REF-452 | 4 | Incompatible basis, unresolved support or excluded cell values block the requested roll-up. |
 | FQUARRY-REF-270 (§38) | 3 | Independent validation has shared or unproved ancestry. |
 
-- For 452 use `fquarry twin rollup --series <id> --native-basis --show-exclusions`.
-- For 270 use `fquarry corpus audit --require-noncircular` before any physical-output gate.
+- For 452 use `fquarry twin rollup --series <id> --support <grain> --vintage <id> --known-at <instant> --native-basis
+  --show-exclusions`.
+- For 270 use `fquarry corpus audit --manifest <path> --require-noncircular` (§38.7) before any physical-output gate.
 
 **DESIGN** A degraded roll-up delivers admitted components, suppressed/unknown mass when publishable, discrepancies,
 evidence and time scope, and `next_actions`. Rejected holdouts identify the overlap path or unsupported field
@@ -381,13 +382,13 @@
 
 ### 29.7 Verbs
 
-- `fquarry twin rollup --series <id> --support <grain> --vintage <id> --known-at <instant>` returns a typed
-  Claim, source-unit and basis controls, excluded rows and a `RollupReceipt`.
+- `fquarry twin rollup --series <id> --support <grain> --vintage <id> --known-at <instant> [--native-basis]
+  [--show-exclusions]` returns a typed Claim, source-unit and basis controls, excluded rows and a `RollupReceipt`.
 - `fquarry twin validate --protocol <id> --corpus <digest> --support <grain>` returns a frozen score report
   with its baseline, blocks, missing outcomes and measures. The permissioned runner dereferences holdout labels
   after the submitted prediction is locked.
-- `fquarry corpus audit --require-noncircular` and the §11 `forecast register`, `forecast resolve` and
-  `forecast score` verbs retain their existing owners. Day-1 tapes are monitors as adjudicated in ADJ-P-6.
+- `fquarry corpus audit --manifest <path> --require-noncircular` (§38.7) and the §11 `forecast register`,
+  `forecast resolve` and `forecast score` verbs retain their existing owners. Day-1 tapes are monitors (ADJ-P-6).
 
 **DESIGN** Reality publishes registered public observations and support-matched analyses. Replay reconstructs a
 chosen frozen vintage, with retrospective labels where needed. Sim takes admissible archetype inputs and
@@ -663,9 +664,11 @@
 | FQUARRY-REF-454 | 3 | Allocation request would price a legal restriction. |
 | FQUARRY-REF-455 | 4 | Requested allocation lacks supported bounds for unknown supply or demand. |
 
-- For 453 use `fquarry twin coverage --metro DFW --show-unverified`.
-- For 454 use `fquarry twin balance --metro DFW --legal-only`.
-- For 455 use `fquarry twin balance --metro DFW --show-residuals`.
+- For 453 use `fquarry twin coverage --metro DFW --product <id> --use <id> --as-of <date> --known-at <instant>
+  --show-unverified`.
+- For 454 use `fquarry twin balance --metro DFW --quarter <quarter> --support <grain> --scenario <id> --legal-only`.
+- For 455 use `fquarry twin balance --metro DFW --quarter <quarter> --support <grain> --scenario <id>
+  --show-residuals`.
 
 **DESIGN** Return evidence IDs, candidate reach, assessed product/use and period, and an unresolved-reason list.
 `next_actions` point to missing road, gate, material, date, contract, unload or stock evidence. §18 and
@@ -674,12 +677,14 @@
 
 ### 30.7 Verbs
 
-- `fquarry twin coverage --metro DFW --product <id> --use <id> --as-of <date> --known-at <instant>` reports
-  candidate inventory, inclusion denominator and the four assessment labels with their witnesses. It shows
-  source/use approval separately from qualification on the exact shipment lot.
-- `fquarry twin balance --metro DFW --quarter <quarter> --support <grain> --scenario <id> --show-residuals`
-  returns constraints, stock/flow bands, validation receipt and eligible service, displacement and shortfall.
-- Reuse the `fquarry route`, `fquarry catchment` and `fquarry allocate` verbs of §§20–22 for their admitted uses.
+- `fquarry twin coverage --metro DFW --product <id> --use <id> --as-of <date> --known-at <instant>
+  [--show-unverified]` reports candidate inventory, inclusion denominator and the four assessment labels with their
+  witnesses. It shows source/use approval separately from qualification on the exact shipment lot.
+- `fquarry twin balance --metro DFW --quarter <quarter> --support <grain> --scenario <id> [--legal-only]
+  [--show-residuals]` returns constraints, stock/flow bands, validation receipt and eligible service, displacement
+  and shortfall.
+- Reuse the `fquarry route check|explain`, `fquarry catchment show` and `fquarry allocate balance|explain` verbs of
+  §§20–22 for their admitted uses.
   Each request carries a frozen cost and equipment basis and a bounded output purpose.
 
 **DESIGN** Reality reads public candidate and certified-scope evidence, with prices and flow allocations labelled

--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -148,7 +148,7 @@
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
 | FQUARRY-REF-530 | 8 | Pin, feature union or runtime witness fails | `fquarry doctor --json` |
-| FQUARRY-REF-531 | 4 | Optional closure, oracle or worker unavailable before dispatch | `fquarry robot-docs` |
+| FQUARRY-REF-531 | 4 | Optional closure, oracle or worker unavailable before dispatch | `fquarry robot-docs tour` |
 | FQUARRY-REF-532 | 5 | Worker I/O failure before possible effect | `fquarry doctor --json` |
 | FQUARRY-REF-232 | 8 | Exchange object fails verification (§13) | `fquarry ledger verify --head HEAD` |
 | FQUARRY-REF-310 | 9 | Sim-local commit unknown (§33) | `fquarry action status --occurrence ID` |
@@ -344,7 +344,7 @@
 
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
-| FQUARRY-REF-533 | 4 | Verb or integration milestone unavailable | `fquarry robot-docs` |
+| FQUARRY-REF-533 | 4 | Verb or integration milestone unavailable | `fquarry robot-docs tour` |
 | FQUARRY-REF-534 | 8 | Active scope diverges from allowlist or evidence | `fquarry doctor --json` |
 | FQUARRY-REF-301 | 7 | World disallows the modeled effect (§33) | `fquarry robot-docs verb action prepare` |
 
@@ -521,12 +521,12 @@
 
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
-| FQUARRY-REF-204 | 3 | CoTE reporting unit remains unknown | `fquarry aggdb query --property cote --raw-only` |
-| FQUARRY-REF-210 | 3 | Colour exceeds `Estimated` | `fquarry quality evaluate-use --lot ID --spec ID` |
-| FQUARRY-REF-116 | 3 | Cross-method or false-friend query | `fquarry aggdb query --property KEY --list-methods` |
+| FQUARRY-REF-204 | 3 | CoTE reporting unit remains unknown | `fquarry aggdb query --property cote` |
+| FQUARRY-REF-210 | 3 | Colour exceeds `Estimated` | `fquarry quality evaluate-use --lot ID --spec ID --ship-at TIME --cut DIGEST --json` |
+| FQUARRY-REF-116 | 3 | Cross-method or false-friend query | `fquarry aggdb query --list-methods` |
 | FQUARRY-REF-872 | 3 | Identity/program axis fails | `fquarry aggdb compile-pack --manifest PATH --validate` |
 | FQUARRY-REF-873 | 3 | Profile/parity/rights fail | `fquarry aggdb compile-pack --manifest PATH --check-parity` |
-| FQUARRY-REF-831 | 3 | Trapped class or envelope (§16) | `fquarry plant compare-tiers --regime ID --explain` |
+| FQUARRY-REF-831 | 3 | Trapped class or envelope (§16) | `fquarry plant compare-tiers --regime ID --window FROM..TO --explain --json` |
 
 `fquarry aggdb query --producer CODE --material CODE --program KEY --json` returns the exact selection,
 source or derived class, axes, scoped evidence locator and next action. `aggdb compile-pack --manifest PATH
```

### R2-agy_1-05 — Add missing one-sentence `*Why:*` rationales to P4 ADRs

Checking all ten owned ADRs in `P4.md` (`ADR-TWIN-01..10`) against `P01_lead.md` §0.1/§0.3:
- **`ADR-TWIN-03` (§29.3)** and **`ADR-TWIN-08` (§30.3)** already state their rationales clearly in their
  paragraphs (checked and left untouched).
- **`ADR-TWIN-01, 02, 04, 05, 06, 07, 09, 10`** specify *what* to build without a dedicated `*Why:*` sentence
  (and for `05, 06, 07, 10`, the section's `.2 Verdicts on method` does not supply the missing rationale either).
  Add one grounded `*Why:*` sentence to each. (Note: if applied alongside `R2-agy_1-03`, both replace `ADJ-X6`
  with `ADJ-X6-5/6` on L785.)

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -31,14 +31,18 @@
 owns parsing, spine and projection modules, licence checks and content-addressed exchange manifests. Compile one
 bounded external-producer geography case through the oracle lane in M0–M1. Through M1 the consumer is
 `fquarry-market::public` when admitted. M2 unlocks `fquarry-twin` on a qualified use and the §36 allowlist.
-Apply §13 exchange integrity checks, including context binding and root-last publication. ADJ-X1-4/7, ADJ-P-1/3.
+Apply §13 exchange integrity checks, including context binding and root-last publication. *Why:* one shared spine
+prevents divergent corrections while separate national and metro views keep state totals from silently promoting
+site-level claims. ADJ-X1-4/7, ADJ-P-1/3.
 
 **ADR-TWIN-02** Use opaque IDs and append-only, bitemporal relation assertions. Mining registration, extraction
 site, stationary or portable plant, permit, reported operator/controller, legal parent, project-use qualification
 and gate each have their own IDs. A single place can host several elements and registrations. A share transaction
 changes an entity relation. An asset deal changes the edges for the assets inside the deal's perimeter. Keep
 announcement, legal closing, operational handover and registry updates on their own dates. Preserve competing readings
-of a historical operating perimeter until scoped evidence resolves them. ADJ-X6-1/2, IW-06.
+of a historical operating perimeter until scoped evidence resolves them. *Why:* administrative keys lag M&A and
+collapse distinct physical roles (Summit still appears on 57 MSHA IDs 21 months post-close), so mutating or
+merging them corrupts historical perimeters. ADJ-X6-1/2, IW-06.
 
 **FACT** The Summit closing exhibit dates completion to February 10, 2025. The November 27, 2026 MSHA snapshot
 still contains 57 active or intermittent IDs with the Summit controller string, an administrative relation.
@@ -265,7 +269,9 @@
 A hurdle model may distinguish a reported inactive episode from missing activity, then estimate positive quantity
 per operator hour conditional on site type, rock, subunit and reporting support. Include controller effects and
 shared shocks where the data support them. Test opt-in features and uncertain link selections as declared variants.
-This preserves interpretable archetype scenarios while site transfer is pending. ADJ-X6-3/5, IW-03.
+This preserves interpretable archetype scenarios while site transfer is pending. *Why:* freezing simpler
+baselines on identical cuts prevents crediting pooled complexity unless it beats hours-only and no-hours models
+out of sample. ADJ-X6-3/5, IW-03.
 
 **ADR-TWIN-05** Partition the bench by measurement lineage, geography, common report/owner groups and first release.
 MVC-0 preserves a source and support roster, development and test commitments and known-answer fixtures in separate
@@ -273,7 +279,9 @@
 jurisdiction under its own preregistered experiment. Contemporary 2025 files already inspected belong to the
 retrospective pilot. MVC-1 may add independently held-out spatial/topological checks. Imagery can test dated
 footprint and observed activity at its support. A quantity claim needs aligned physical measurements. MVC-2 is
-tenant-contingent and governed by §§24, 38. ADJ-X2-4/6, ADJ-X6-3/4/5, P02 §C04.
+tenant-contingent and governed by §§24, 38. *Why:* shared USGS/MSHA imputation, multi-site owners and already
+inspected 2025 files leak across naive random splits and inflate apparent transfer accuracy. ADJ-X2-4/6,
+ADJ-X6-3/4/5, P02 §C04.
 
 ### 29.4 Types and interfaces
 
@@ -492,8 +500,9 @@
 upstream rail and water origins across state and national boundaries. Preserve the outside-origin and unknown
 classes until a query-specific proof and coverage evidence justify truncation. Retain excluded candidates and reasons.
 One historical replay and one withheld contemporary discovery case exercise different failures. Defer any second
-metro until a version is frozen and the target support can be tested on a different geography or mode mix.
-ADJ-X6-5/6, ADJ-X1-7, IW-07, IW-10.
+metro until a version is frozen and the target support can be tested on a different geography or mode mix. *Why:*
+proving candidate discovery and qualification tabularly on one multimodal deficit metro avoids premature GIS
+sprawl and metro-specific overfitting. ADJ-X6-5/6, ADJ-X1-7, IW-07, IW-10.
 
 **ADR-TWIN-07** Require independent, dated evidence for physical path, legal truck access, product/use eligibility
 and operable service. Truck checks include laden and empty states, turns, bridges, axle layouts and segment
@@ -502,7 +511,8 @@
 qualified lot flow. Rail and water paths separately require acceptance, usable rights, receiving and dispatch
 windows, equipment and capacity. Preserve lot provenance and any requalification across yard transfers.
 Candidate, ineligible, prohibited, unknown and verified have distinct consequences for search and fulfilment.
-ADJ-X1-2/7, ADJ-X4-1, ADJ-X6-5.
+*Why:* a physically nearest source can still be weight-barred, lack project lot qualification or lack terminal
+capacity, so collapsing those four checks admits illegal or infeasible supply. ADJ-X1-2/7, ADJ-X4-1, ADJ-X6-5.
 
 **ADR-TWIN-08** Build use-specific demand and a time-expanded stock/flow balance, then place bounds on it.
 A market boundary defined by roads and rights can move as openings, closures and approvals change. A snapshot
@@ -775,14 +785,17 @@
 rejection, distortion near boundaries and pre/post rank changes. Register alternative support assumptions and
 retain exceptional structural witnesses outside the posterior weights. Observation equivalence allows either
 extreme to be plausible. Sample frequency is conditional on the generator, and needs calibration before any
-real-frequency interpretation. H-B6-B, IW-03, X6 §4, ADJ-X2-2.
+real-frequency interpretation. *Why:* generating concealed site realizations inside the sealer from public ranges
+keeps agents from reading or overfitting to point guesses that public data cannot identify. H-B6-B, IW-03,
+X6 §4, ADJ-X2-2.
 
 **ADR-TWIN-10** A public comparison is a bound on two feasible policies sharing the decision-time information
 set, comparator, feasibility rules, horizon and observables for recourse. A positive certified lower margin across
 admitted worlds can justify a comparative claim under the manifest. Latent future outcomes and private unrelated
 facts stay invisible to both policies at action time. Cost/feasibility assumptions that apply to either policy
 enter the same world. Certification needs paired feasibility across the full registered set. Gate the default
-surface on the DFW cohort in GATE-TWIN-DEC-01. ADJ-X6, ADJ-P-4, BET-3.
+surface on the DFW cohort in GATE-TWIN-DEC-01. *Why:* per-world hindsight recourse or dropping infeasible worlds
+can invert a verified sign and credit an illegal or dominated policy (§31.3). ADJ-X6-5/6, ADJ-P-4, BET-3.
 
 **FACT · synthetic evidence value** The same B6 endpoints with 90% versus 10% weight at low A move expected
 quarterly option value from +$22,500 to −$13,500. An independent lower bound of 31,000 available qualified st
```

### R2-agy_1-06 — Add missing one-sentence `*Why:*` rationales to P6A ADRs

Checking all twelve owned ADRs in `P6A.md` (`ADR-SUB-01..04`, `ADR-RT-01`, `ADR-SCOPE-01..03`,
`ADR-ACCT-21..24`):
- **`ADR-SUB-01` (§35.3)** and **`ADR-SCOPE-03` (§36.3)** already state their rationales clearly in their
  paragraphs (checked and left untouched). Cross-referenced `ADR-QUAL-03/04` (§18) and `ADR-PLANT-03` (§16) live
  in `P3A.md`.
- **`ADR-RT-01`, `ADR-SUB-03`, `ADR-SCOPE-02`, and `ADR-ACCT-24`** lack a rationale in both their paragraphs and
  `.2 Verdicts on method`; **`ADR-SUB-02`, `ADR-SCOPE-01`, `ADR-SUB-04`, `ADR-ACCT-21`, `ADR-ACCT-22`, and
  `ADR-ACCT-23`** also benefit from an explicit one-sentence `*Why:*` anchored to the verified sibling-repo and
  capacity facts. Add one concise `*Why:*` sentence to each.

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -34,14 +34,20 @@
 - **ADR-SUB-02. Resolve closures independently, on demand.** Give each activated workspace its own lock and
   toolchain selection. Compile shared `fquarry-wire` from the same local source. Explicitly exclude the other
   workspaces from main. New transitive edges must earn admission before changing the effective feature union.
+  *Why:* sibling pins require incompatible `asupersync` versions (`0.5.0`, `0.6.2`, `0.7.0`) and nightly features,
+  so a single workspace would force duplicate runtimes or nightly toolchains into `main`.
 - **ADR-RT-01. Keep the context in the supervisor.** `fquarry-runtime` owns `asupersync::Cx`, region lifetime,
   cancellation and worker reaping. Domain inputs carry the registered `AggTime`, Philox inputs and `KernelCtl`.
   The driver checks cancellation at bounded steps and the writer resolves occurrence status at interruption.
   A host deadline can stop execution and record an outcome. Sim event time follows the domain clock (§§9, 13, 32).
+  *Why:* confining `Cx` to the supervisor keeps domain crates pure, deterministic under `LabRuntime`, offline
+  verifiable and portable to the `KILL-SUB-RUNTIME` std fallback without rewriting domain logic.
 - **ADR-SUB-03. Target stable and keep reference tools in their lane.** Stable slim+process on both native targets
   is a gate. A recorded M0 fallback pins `nightly-2026-08-31` for the same feature set. A nightly-only dependency
   seeking admission to main needs its own ADR and pin. An upstream repository toolchain file is source
-  evidence (ADJ-P-2). Local statistical and optimization kernels require independently checked answers.
+  evidence (ADJ-P-2). Local statistical and optimization kernels require independently checked answers. *Why:*
+  `fsci-stats`/`spatial`/`linalg` require `portable_simd` unconditionally whereas `asupersync` `slim-runtime-profile`
+  does not, so isolating oracles keeps `main` reproducible on stable Rust.
 
 ### 35.4 Types, pins and interfaces
 
@@ -242,11 +248,15 @@
 - **ADR-SCOPE-01. Modules first and splits by admitted use.** A module has a contract section, typed public
   boundary and forward dependency direction from the start. A milestone unlock authorizes evaluation of a split.
   Split when a qualified consumer needs an independent boundary, or the atlas calls for one at release. Require
-  parity at the registered routes. Preserve persisted schemas during a packaging-only split.
+  parity at the registered routes. Preserve persisted schemas during a packaging-only split. *Why:* delaying crate
+  splits until an admitted consumer exists avoids mining's 44-crate premature sprawl (lesson L1) while preserving
+  clean seams.
 - **ADR-SCOPE-02. Record scope in one milestone registry.** `registries/scope.toml` binds enabled local packages
   and verb IDs to the current milestone, owner, consumer and required evidence. Use `registries/verbs.toml`
   for the route definitions (§34). A package budget is enforced through exact membership plus the count ceiling.
-  Approval of the scope change and any newly required graph or surface evidence precedes activation.
+  Approval of the scope change and any newly required graph or surface evidence precedes activation. *Why:* a
+  single machine-checked registry prevents unscheduled crates, stray verbs or unproved routes from shipping ahead
+  of their milestone allowlist.
 - **ADR-SCOPE-03. Separate measurement from milestone disposition.** Store denominators, controls and route
   inventories as `ScopeCheckEvidence` inside a §40.5 `VerifyBundle`. `fquarry-verify` issues the common
   five-state `GateVerdict` (`Pass`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`; §40.5, ADJ-R1-3).
@@ -409,7 +419,9 @@
 - **ADR-SUB-04. Lift supported leaves by transitive source closure.** Freeze the audited FrankenSim revision,
   rights and all required blobs. Copy a leaf only when a local admitted consumer can exercise it on stable and
   verify its known answers against the pinned implementation. Keep dependencies and local adaptations visible.
-  `fs-qty`'s `generic_const_exprs` and working-tree dependency edges are facts about the pin (E337–E338).
+  `fs-qty`'s `generic_const_exprs` and working-tree dependency edges are facts about the pin (E337–E338). *Why:*
+  linking FrankenSim crates directly pulls nightly `fs-qty` and out-of-repo path edges (`fs-math` → `fsci-special`)
+  into `main`, whereas audited leaf closures stay stable and verifiable.
 - **ADR-QUAL-03** (§18). Use a local-first aggdb with a genuine dual-pack bundle. Keep catalogue metadata and
   law identities explicit. Send owner-routed data and independent checks only after scope, rights and parity
   pass. Compiled local pack bytes serve the admitted readers. The FrankenSim compiler runs in CI.
@@ -625,20 +637,28 @@
 - **ADR-ACCT-21. Put the gym fold over the same `EconomicEvent` stream.** The local pure-Rust fold scores every
   assigned world at exact amount basis and records `NotBookedInFA`. Freeze the sampled audit worlds and the
   money/coverage projections in advance. Recompute the paired projections through the FA fixture path and
-  compare exact amounts and source roster. Preserve decision results as model conditional (§32, ADJ-X7-2).
+  compare exact amounts and source roster. Preserve decision results as model conditional (§32, ADJ-X7-2). *Why:*
+  spawning `fa` per scored effect needs ~65,733 CPU-s across 557,056 posts against a 43,200 CPU-s study budget,
+  while sharing `EconomicEvent` keeps sampled FA parity exact.
 - **ADR-ACCT-22. Use a single reviewed slot per book effect.** A slot carries immutable intent and plan bytes,
   the effect roster, the outbox key and the exact grant tuple supplied for the plan. The outbox advances by
   revision within one fenced book writer. A lost receipt leaves the slot live for reconciliation, which closes
-  over the same effect coordinates. This keeps the retry boundary distinct from Sim commit (§33, ADJ-X7-1).
+  over the same effect coordinates. This keeps the retry boundary distinct from Sim commit (§33, ADJ-X7-1). *Why:*
+  binding one fenced slot and grant tuple prevents duplicate book postings or key drift after a lost ack or grant
+  rotation.
 - **ADR-ACCT-23. Keep only reviewed money and evidence references in the worker.** Cross the boundary at the
   registered money scale and rounding rule, leaving tons, survey, product-use and carrier basis in §25's
   workpapers. Choose a single native event or summary posting owner. Preserve gross legs and dimensional
-  evidence. A local combined elimination worksheet has its own scope and provenance (E420–E424, ADJ-P-5).
+  evidence. A local combined elimination worksheet has its own scope and provenance (E420–E424, ADJ-P-5). *Why:*
+  FA `455fd0fd` has no aggregate mass/volume units or ERP inventory scope, so physical and tax custody belong in
+  §25 workpapers while FA owns monetary effects.
 - **ADR-ACCT-24. Qualify the bridge at the scheduled levels.** M0 runs the KAT battery at the pin. M1 exercises
   the native worker in `fquarry-runtime::fa_bridge` on bounded fixtures. M2–M3 admits tenant-gated two-period
   Shadow comparison. M4 unlocks `fquarry-fa-bridge`, accounting pack and receipt-backed company book status
   after independent admission. A Shadow close reconciles against operator-provided evidence read-only
-  (ADJ-X7-8, §§24–25, 33). Any local write capability is confined to an admitted disposable Sim book.
+  (ADJ-X7-8, §§24–25, 33). Any local write capability is confined to an admitted disposable Sim book. *Why:*
+  staging isolates pin conformance and retry safety on a RED-status upstream binary (`455fd0fd`) before tenant
+  closes or posted-book claims depend on it.
 
 ### 39.4 Types and subprocess interface
 
```

## Rulings challenged

None. `ADJ-R1-1..3`, `ADJ-P-1..12`, `ADJ-X1-1..7`, `ADJ-X4-1..6`, `ADJ-X6-1..6`, and `ADJ-X7-1..9` were checked
against sibling repositories and `python3 -I` recomputations and all hold.

## Checked and fine

- **All arithmetic in `P4.md` recomputed with `python3 -I`:** §28.1 MSHA portable shares (`1,059/4,334 = 24.43 %`,
  `2,963/6,029 = 49.15 %`); §28.8 grade bound (`1 − 0.05^(1/60) = 4.870 % → 4.87 %`); §29.1 USGS S&G display gap
  (`(923 − 870)/870 = 6.092 % → 6.09 %`, `1,480 + 923 = 2,403` vs published `2,400`); §29.4 PA discrepancy
  (`103,947,203 − 103,945,203 = 2,000`, `128,800 − 126,800 = 2,000`); §29.8 `GATE-TWIN-04` binomial tails
  (`P(X ≥ 25 | 30, 0.90) = 0.92681`, `P(X ≥ 25 | 30, 0.65) = 0.02326`, `1 − 0.05^(1/3) = 63.16 %`); §30.4 E714
  lane-mile (`5,280 × 12 × (8/12) / 27 × 1.45 = 2,268.44 st = 2,057.90 t`) and cost control (`$22.80` vs `$26.20`,
  gap `$3.40/st`); §30.8 `GATE-TWIN-05` binomial tails (`P(X ≥ 24 | 30, 0.85) = 0.84742`,
  `P(X ≥ 24 | 30, 0.60) = 0.01718`); §31.1/§31.3 rail-option fixture (`+$27,000`, `−$3,000`, `−$18,000`, break-even
  `29,000 st`; weights `+$22,500`/`−$13,500`; bounds `−$6,000`, `+$15,000`, `+$12,000`, `5,000-st` cap `−$3,000`;
  recourse minimax `$5`); §31.7 USGS MIS (`4 × 38 = 152`); §31.8 `GATE-TWIN-DEC-01` nested joint tail (`0.60352`)
  and isolated win tail (`0.89427`).
- **All arithmetic in `P6A.md` recomputed with `python3 -I`:** §35.7 `1 − 0.05^(1/1000) = 0.299125 % → 0.2991 %`
  and `50 × 3 = 150`; §36.7 `7 + 5 = 12`; §37.1 `6,218/6,397 = 97.202 % → 97.20 %`; §37.7 Whiten bypass error
  (`70.699661/250 = 28.2799 %`, `85.340289/400 = 21.3351 %`); §39.7 FA detail cap (`floor((8192 − 65)/73) = 111`,
  `111 → 8,168 B`, `112 → 8,241 B`, `128 → 9,409 B`) and confirmation CPU sizing (`4,096 × 2 × 68 = 557,056`,
  `× 0.118 = 65,732.61 → 65,733 s`); §39.8 exact unit conversions (`2,000 × 0.45359237 = 907.18474 kg`,
  `0.9144³ = 0.764554857984 m³`).
- **Sibling repository pins, crate names, versions and source anchors verified read-only:**
  - `asupersync@v0.7.0` (`d4e24e82`): `asupersync`, `franken-kernel`, `franken-evidence`, `franken-decision` all
    `=0.7.0`; `slim-runtime-profile = ["runtime-core", "native-runtime"]`; `process`, `sqlite`, `service-protocols`,
    `simd-intrinsics`, `nightly-outcome-try` present; `src/lib.rs:98` gates `portable_simd` on `simd-intrinsics`;
    `src/lab/oracle/determinism.rs:769–799` uses `LabConfig::new(seed)`; `rust-toolchain.toml` pins
    `nightly-2026-08-31`.
  - `frankensqlite@v0.5.1`: `fsqlite =0.5.1`, `asupersync = { version = "0.6.2", default-features = false }`
    (`^0.6.2`, `0.6.2` in lockfile).
  - `fastmcp_rust@v0.14.0`: `crates/fastmcp/Cargo.toml` package name `fastmcp-rust =0.14.0`, `asupersync = "=0.6.2"`.
  - `frankentui@v0.11.1`: `ftui =0.11.1`; `crates/ftui-runtime/Cargo.toml` `asupersync-executor = ["dep:asupersync"]`
    with `asupersync = { version = "0.7.0", optional = true }` (default features enabled).
  - `franken_markdown@v0.9.0`: package `franken_markdown =0.9.0`; `batch = ["cli", "dep:asupersync"]` pulls
    `asupersync = "0.6.2"`.
  - `franken_networkx@16d42659c` & `v0.4.1`: `crates/fnx-algorithms/src/network_simplex_int.rs` present at
    `16d42659c`, workspace version `0.4.1`.
  - `frankenscipy@v0.5.1`: `fsci-stats`, `fsci-spatial`, `fsci-linalg` carry unconditional
    `#![feature(portable_simd)]` on L1; `fsci-interpolate` and `fsci-opt` do not.
  - `frankensim@1db0c11699`: `fs-qty` `#![feature(generic_const_exprs)]`, `MATDB_PACK_COMPILER_SEMANTICS_VERSION = 13`,
    `SURFACE_MANIFEST_HEADER = "frankensim.matdb-manifest.v9"`, `redistribution` permitted check,
    `xtask/src/matdb_pack.rs:17–34,2183–2193` numeric validity tokens.
  - `franken_mining@f3134cb2`: 44 workspace members, zero Rust-code `asupersync::` use sites in `crates/fmine-*`
    (the single grep match is a `CONTRACT.md` note confirming `asupersync` is unlinked).
  - `franken_accounting@455fd0fd` (via `git show 455fd0fd:<path>`): `Cargo.lock` pins `asupersync = 0.5.0`;
    `crates/fa-journal/src/external_subledger.rs:38–40,132–163` (`128` rows, `32` legs, `8,192` bytes);
    `crates/fa-cli/src/external_subledger.rs:107–112` (6 detail fields `source_digest`, `account`, `side`,
    `amount`, `entity`, `party`); `crates/fa-cli/src/intake.rs:18–19,70–103` (`64 MiB` / `BUFFER_BYTES = 8192`);
    `crates/fa-journal/src/plan.rs:584–624` (capability currency/commitment checked before `recorded_plan`);
    `crates/fa-model/src/limits.rs:105` (`MAX_CLOSE_RUN_TASKS = 16`); `registries/units.toml` (13 currency/count/hour
    units, zero aggregate mass/volume units); `README.md` status `RED`; CLI verbs `invoice`, `bill`, `tb`, `post`,
    `commit`, `subledger`, `consolidate` and `crates/fad` present; `FA-REF-192`/`111`/`034` present.
- **IDs & line widths:** Every registered ID (`KILL-PLANT-T1`, `KILL-QUAL-UPSTREAM`, `OPEN-SURF-13`,
  `OPEN-AUTH-5`, etc.) resolves in `GEN_registers.md`, `P6A.md` §39.6 `acct` verbs match `P3C.md` §25.6–§25.7,
  and both `P4.md` and `P6A.md` have 0 prose lines exceeding 118 columns.
