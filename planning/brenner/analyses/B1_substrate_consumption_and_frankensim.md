# Pass B1 — Substrate, Consumption, FrankenSim/matdb Expansion, Geospatial Minimum, and Naming

| Field | Value |
|---|---|
| **Pass** | B1 — PU-5 / PU-6: Substrate, consumption, FrankenSim/matdb expansion, geospatial minimum, naming |
| **Pane** | `agy_1` (Wave 1, session `RS-20261128-how-should-frankenaggregates-b`) |
| **Pivotal question** | How should FrankenAggregates build on `asupersync`, the Franken suite, FrankenSim + `matdb`, and `franken_accounting` — fixing the build-graph split, per-dependency posture, single-`Cx` convergence, witnessed admission rule, `matdb` upstream/downstream expansion (including ASTM precision, TxDOT Tranche A1, and Whiten crushing), geospatial minimum, and public naming — without inheriting version skew, RED maturity, "consume nothing" decay, or silent math traps? |
| **Inputs read** | `intake/question_of_record.md`, `intake/MO-PASS-B1-B8.md`, `MOR_CASE.md` (header, Parts A–E: E001–E595), `planning/research/R1..R5` + `R6a` (§2.13–§3), `R6b` (§2.1), `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` (§13.4–§13.5, §30.5–§30.6, §31.3), primary sibling repos at pinned commits, live `crates.io` API (2026-11-28), live TxDOT CRSQC & BRSQC PDFs (2026-06-30 editions, fetched 2026-11-28 into pane scratch) |
| **Commits checked (read-only)** | `asupersync @ 22b64e628` (and tag `v0.7.0`, HEAD `+9`), `frankensim @ 1db0c11699` (and `20463525d`, HEAD `+1`), `franken_mining @ f3134cb2` (HEAD `+7`), `franken_accounting @ 455fd0fd` (HEAD `+1`), `frankensqlite @ 17176dfe4` (and tag `v0.5.1`, HEAD `+8`), `fastmcp_rust @ 83e91863` (HEAD `+0`), `frankentui @ 0cfce8dd` (HEAD `+1`), `franken_networkx @ 16d42659c` (and tag `v0.4.1`, HEAD `+11`), `frankenscipy @ f16c708bc` (HEAD `+1`) |
| **Scripts executed** | `deliverables/scripts/b1_whiten_circuit_test.py`, `deliverables/scripts/b1_substrate_and_txdot_probe.py` (both run via `python3 -I`; zero `cargo` calls) |
| **Beads filed** | `bb-4e3` (`H-B1-A`), `bb-2st` (`H-B1-B`), `bb-ca1` (`H-B1-C`), `bb-3h0` (`H-B1-D`), `bb-2kb` (`H-B1-E`) |
| **Label legend** | **FACT** = verified directly in primary code/data/API this pass; **FACT[U]** = secondary/unverified citation; **DESIGN** = architectural decision; **HYPOTHESIS** = testable claim with falsifier; **TARGET** = measurable threshold; **OPEN** = unresolved with fail-closed default |

---

## 0. Verdict (One Screen)

- **Winning architecture (`H-B1-D`, `bb-3h0`, `origin: third_alternative` — SURVIVE, amended):** **Dual-lane, contract-first substrate** built around four Cargo closures (`main` on `asupersync =0.7.0`, `ingest` on `fsqlite =0.5.1`/`0.6.2` until `H-FSQL-NEXT`, `mcp` on `fastmcp-rust =0.14.0`/`0.6.2`, `oracle` dev-only) plus `franken_accounting` (`fa`/`fad`) strictly out-of-process. Closures share one std+serde `fquarry-wire` crate and content-addressed `exchange/` files; **zero** sibling runtime/physics types enter persisted schemas.
- **Anti-decay admission rule:** A `Consume` row is `admitted` only when `xtask check-stack-use` proves (1) one runtime package id per closure per target, (2) a non-test `asupersync::Cx` call site in `fquarry-runtime`, and (3) a passing `LabRuntime` determinism protocol (`assert_deterministic_for_seeds`) over cancellation, journal commit, and FA timeout. Mining's `=0.6.2` pin had zero `asupersync::` call sites in `fmine-*` (**FACT**).
- **FrankenSim & `matdb` expansion:** Never link `frankensim` in v1 (nightly-2026-07-06, `generic_const_exprs`, path `../asupersync`, `fs-ledger` path `../../../frankensqlite`, L1–L2 maturity, every `matdb` answer `Estimated`). Lift stable leaf files (`fs-rand` Philox, `fs-blake3`, `fs-evidence` color algebra, `fs-ivl` exact predicates). Author local sealed `aggdb` in **genuine `frankensim.matdb-manifest.v3` / `constitutive-v1` TSV** (mining's JSON `"v1"` fails upstream parsing), byte-parity-verified by pinned `xtask matdb-pack` subprocess, with an **upstream-eligible feeder** (card data + compiled oracle tests routed via owner) and **downstream-only** ASTM precision cards, empirical correlations, and prices.
- **Two empirical discoveries that amend the plan:**
  1. **Whiten-on-`ClosedGrindingCircuit` is FALSIFIED as a drop-in:** `ClassifierCard` hard-codes `rosin-rammler-water-bypass-classifier` (`separation.rs:116`), `ClosedGrindingCircuit::solve` omits Whiten's direct bypass $(I-C)f$ (21.3–28.3% mass error), and 100%-bypass feed refuses (`circuit.rs:210`). However, the internal breakage-zone kernel matches dense $(I-BC)^{-1}$ to $2.8 \times 10^{-14}$. **Decision:** own `fquarry-plant` Whiten solver reusing `circuit.rs:257`'s cancellation-free `escape` trick + explicit $(I-C)f$; upstream only the algebraic oracle test.
  2. **TxDOT Tranche A1 (`CRSQC` + `BRSQC`, both 2026-06-30) diverges across programs:** 65 unique shared `(producer_code, material_code)` keys differ on 57 RSLA, 50 RSMD, and 55 RSAI entries (e.g., `0050317/018`: CRSQC `RSSM=12, RSMD=15` vs BRSQC `RSSHM=31*, RSSST=36*, RSMD=26`), and 4 of 45 real limestone `018` rows have `CA-RSAI` 12–34 (falsifying R3's `≤10` lint). **Decision:** mandatory `agency_catalog_program` selector axis on every TxDOT pack.
- **Solvers & Geospatial:** Lift std-only `network_simplex_int.rs` from `franken_networkx @ 16d42659c` (HEAD overflow-safe rewrite; crates.io `0.4.1` predates it) and `fmine-lp` PDLP; own CSR road/rail/water graphs that refuse invalid weights (`fnx` silently defaults to `1.0`); consume `fsci-{stats,spatial,interpolate,opt} =0.5.1` gated on `H-RAYON` determinism. Confine all CRS, polygons, networks, and DEM/3DEP/imagery/LAS rasters to `ingest` (`fquarry-geo`, M0 oracle lane → M1 native), emitting CRS-free compiled artifacts to `main`.
- **Naming:** Prefix **`fquarry-`**; binaries `fquarry`, `fquarryd`, `fquarry-mcp`, `fquarry-tui`, `fquarry-verify`; refusals `FQUARRY-REF-nnn` (all 404 on crates.io 2026-11-28; avoids `fa`/`fad` collision and `fag*` slur optics).
- **Pre-M0 hard blocker (`GATE-LIC-01`):** `asupersync/LICENSE:18-39` (and every suite repo, including `frankenscipy` despite its `MIT` crates.io tag) carries the OpenAI/Anthropic rider explicitly covering "evaluation harness ... for machine learning." Owner/counsel clearance is required before evaluating Restricted-Party frontier agents in the gym.

---

## 1. The Paradox in B1 Terms

**◊ Paradox-Hunt.** The owner requires FrankenAggregates to be built on `asupersync` and the Franken suite, to leverage and expand FrankenSim and its materials database, and to use `franken_accounting` as the book of record (E001). Yet the suite at 2026-11-28 is split across **three incompatible `asupersync` minors** (`0.5.0` in FA with a capability-escalation bug, `0.6.2` in published `fsqlite 0.5.1` and `fastmcp-rust 0.14.0`, and `0.7.0` in `asupersync`, `ftui`, and `frankensqlite` HEAD), **three nightly toolchains** (`nightly-2026-07-06` + `generic_const_exprs` in FrankenSim, `nightly-2026-08-25` in `fastmcp_rust`, `nightly-2026-08-31` in `asupersync`/`fsqlite`/`fnx`), **zero geospatial crates**, **zero aggregate test properties in `matdb`**, and **one active licence rider (`RISK-17`)** whose text covers ML evaluation harnesses.

Push literally toward "consume everything in one Cargo graph" and the workspace either fails to compile, links duplicate runtimes (as `frankensim`'s working tree already did), or inherits FA's RED build and `0.5.0` escalation bug. Push toward "pin defensively and isolate" without teeth and you reproduce `franken_mining`'s failure mode: 15 stack-lock rows where only `fsqlite` is directly linked, zero `fmine-*` crates call `asupersync::`, and "format-compatible `matdb`" decays into JSON that `xtask matdb-pack` rejects (**⊘ Level-Split** between *build-graph coupling*, *wire/file-format parity*, and *runtime invocation*).

**𝓛 Recode.** "Consume" does not mean "compile every sibling in one Cargo lockfile." True suite leverage separates **four distinct couplings**: (1) in-process `Consume` where semver + toolchain + maturity align (`asupersync =0.7.0`, `franken-{kernel,evidence,decision} =0.7.0`, `fsci-* =0.5.1`, `ftui =0.11.1`); (2) provenance-guarded `Lift` for small std-only kernels ahead of crates.io or trapped in nightly workspaces (`network_simplex_int.rs`, `fmine-lp`, `fs-rand`, `fs-blake3`, `fs-evidence` color, `fs-ivl` predicates, `fmine-crs`); (3) `Subprocess` / sibling-closure airlocks for runtime-skewed or RED services (`fa`/`fad`, `xtask matdb-pack`, `ingest`/`fsqlite`, `mcp`/`fastmcp`); and (4) `Data` + `Oracle` contracts that emit genuine upstream TSV and verify parity against pinned sibling tools.

---

## 2. Competing Hypotheses

| ID (Bead) | Origin | Claim | Mechanism | Sharp Falsifier | Expected Evidence & Cheapest Discriminating Test |
|---|---|---|---|---|---|
| **H-B1-A** (`bb-4e3`) | `proposed` (status-quo baseline) | Copy `franken_mining`'s single-workspace layout on `asupersync =0.6.2` via `[patch.crates-io]`, link `fsqlite =0.5.1` and `fastmcp-rust =0.14.0` directly, emit mining-style JSON `matdb` manifests, and use prefix `fagg-`. | One `Cargo.lock` eliminates multi-workspace overhead while matching published `0.6.2` crates; mining's lock/xtask transfer as-is. | (1) Splits from `0.7.0` suite HEADs (`asupersync`, `frankensqlite`, `ftui`, `franken-kernel/evidence/decision`); (2) mining's gate allowed zero direct `asupersync::` calls; (3) JSON manifest fails `xtask matdb-pack`; (4) `fagg` collides with `fa*` and slur optics. | Primary `Cargo.toml`/`Cargo.lock` across 9 siblings; `git grep asupersync::` on `franken_mining`; `corpus.rs` vs `matdb_pack.rs`; `crates.io` query. |
| **H-B1-B** (`bb-2st`) | `proposed` | Consume `asupersync 0.7.0`, `frankensim` (including `ClosedGrindingCircuit` directly for Whiten crushing), `fnx-algorithms =0.4.1`, `fsci-* =0.5.1`, and `franken_accounting` directly as Cargo crates in one workspace, adding crusher/screen physics into `fs-material`. | Literal "consume, never fork" avoids lifts, subprocesses, and separate emitters; reuses FrankenSim's closed-circuit solver directly. | Any of: (1) FrankenSim requires `nightly-2026-07-06`/`generic_const_exprs`/path deps and splits `Cargo.lock`; (2) FA pins escalated `0.5.0` and is RED; (3) enumeration ratchet blocks `fs-material` additions; (4) `ClosedGrindingCircuit` refuses Whiten or drops $(I-C)f$; (5) `fnx 0.4.1` lacks overflow-safe simplex and defaults bad weights to `1.0`. | Primary source inspection at pinned commits (`fs-qty`, `fs-ledger`, `AGENTS.md`, `enumeration-ratchet.json`, `circuit.rs`, `separation.rs`, `fnx-algorithms`) + Python Whiten numerical test (`b1_whiten_circuit_test.py`). |
| **H-B1-C** (`bb-ca1`) | `proposed` | Use 4 closures (`main` `0.7.0`, `ingest`, `mcp`, `oracle`) + FA subprocess + call-site witness, lift `fnx` simplex HEAD and `fmine-lp`, keep `aggdb` strictly local (no upstream FrankenSim contributions), and omit rasters/lidar from `fquarry-geo`. | Clean runtime isolation without upstream `matdb` coordination or raster/lidar engineering cost. | (1) Violates owner E001 directive to expand FrankenSim `matdb` when `AGENTS.md:262-265` admits card data + oracle tests without touching the ratchet; (2) omitting DEM/3DEP/imagery rasters blocks FA-1/FA-3 survey reconciliation and FA-5 pit-change validation. | `frankensim/AGENTS.md:262-265`, `E001`, FA-1/FA-3/FA-5 specs, live TxDOT CRSQC/BRSQC audit. |
| **H-B1-D** (`bb-3h0`) | `third_alternative` | Separate **execution** (4 closures, std+serde `fquarry-wire` + `exchange/` CAS, one `asupersync =0.7.0` `Cx` in `main` enforced by call-site + `LabRuntime` witness), **materials** (local sealed `aggdb` in genuine `matdb-manifest.v3`/`constitutive-v1` TSV parity-checked by pinned `xtask` subprocess, with upstream card-data + oracle-test feeder and downstream ASTM precision/correlations/prices), **solvers** (lift `network_simplex_int` HEAD + `fmine-lp` PDLP + owned CSR graph + `fsci 0.5.1` under `H-RAYON` + FA subprocess), and **compiled-geo boundary** (`fquarry-geo` + oracle in `ingest`, emitting CRS-free compiled artifacts into `main`), under prefix `fquarry-`. | Format parity, witnessed call-site gates, and compiled artifact airlocks leverage every sibling's strengths today while quarantining version skew, nightly features, RED status, and ratchets. | (1) 4-closure overhead exceeds waiting for `fsqlite`/`fastmcp` `0.7`; (2) `asupersync 0.7.0` + `ftui` + `fsci` fail single-`Cx` build or determinism; (3) `RISK-17` rider legally bars gym evaluation of Restricted-Party agents; (4) TxDOT Tranche A1 fails parse/licence checks or clashes on `SingleClaimOnly`. | Run `b1_substrate_and_txdot_probe.py`, `b1_whiten_circuit_test.py`, live `crates.io` check, primary-source verification of all load-bearing MOR_CASE rows, and self-attack on closure/rider costs. |
| **H-B1-E** (`bb-2kb`) | `proposed` | Bypass the Franken suite and FrankenSim for mainstream Rust/C crates (`tokio`, `rusqlite`, `petgraph`, GDAL/PROJ, HiGHS), keeping Franken tools as optional exporters. | Mature production libraries immediately remove pre-1.0 churn, nightly toolchains, missing GIS/MILP, and `RISK-17`. | Directly violates owner E001 non-negotiables and suite `deny.toml` bans; only admissible as an owner-authorized fallback if `KILL-LIC-1` or `INT-AS-001` permanently blocks suite adoption. | `MOR_CASE` E001, `franken_mining/deny.toml:262-294`, `asupersync/LICENSE:18-39`. |

---

## 3. Tests, Refuter-First

Every load-bearing `MOR_CASE` `DIGEST-ART` / `DIGEST-EXT` row used below was **independently re-verified** directly from primary git commits (`git -C <repo> show <commit>:<path>`), live `crates.io` API responses, or live TxDOT PDFs on 2026-11-28.

### 3.1 Test 1 — Refuting `H-B1-A` (asupersync split, mining admission decay, JSON/TSV incompatibility, naming)

- **Suite runtime divergence (FACT, `b1_substrate_and_txdot_probe.py` + live `crates.io` 2026-11-28):**
  - Published `crates.io` runtimes: `asupersync 0.7.0`, `franken-{kernel,evidence,decision} 0.7.0` (zero `asupersync` dep; `franken-evidence` depends only on `serde`, `serde_json`), `ftui-runtime 0.11.1` (optional `asupersync ^0.7.0`) **vs** `fsqlite 0.5.1` (`fsqlite-core 0.5.1` has two non-optional normal deps on `asupersync ^0.6.2`) and `fastmcp-rust 0.14.0` (`asupersync =0.6.2`). Re-verified E496, E499–E502, E519–E520, E526, E530.
  - Primary repo HEADs: `frankensqlite @ 17176dfe4` already bumped `Cargo.toml:216` from `"0.6.2"` (`v0.5.1:Cargo.toml:216`) to `"0.7.0"`, noting `"Cx appears in public APIs ... a release built from this pin is breaking for callers"` (`Cargo.toml:211-215`, re-verified E521–E523). Live churn check shows `+9` commits on `asupersync`, `+8` on `frankensqlite`, `+11` on `franken_networkx`, `+7` on `franken_mining` since cutoff — proving fast drift toward `0.7.0`.
  - Feature drift between tag and HEAD (re-verified E505–E508): `asupersync @ v0.7.0:Cargo.toml:178` has `service-protocols = []` and `:336` `sqlite = ["dep:rusqlite", "dep:sqlparser"]`, whereas `22b64e628:Cargo.toml:227,385` changed both to pull `"full-runtime"`. Pinning from HEAD rather than tag silently breaks feature expectations.
- **Mining's "consume nothing" decay (FACT, primary check):**
  - `git -C franken_mining grep -l 'asupersync::' f3134cb2 -- crates/` returns **only** `crates/fmine-authz/CONTRACT.md` — **zero `.rs` files in any `fmine-*` crate** (re-verified E534).
  - `franken_mining @ f3134cb2:crates/fmine-projection/Cargo.toml:22` links `fsqlite = "=0.5.1"` (native-only), which drags `asupersync 0.6.2` into `Cargo.lock` via `Cargo.toml:86-87`'s `[patch.crates-io]` to rev `a5d23e8dd`; `fmine-runtime/Cargo.toml` depends only on `fmine-core` and `fmine-ledger` (re-verified E109–E111, E531, E533, E535).
- **JSON vs TSV matdb breakage (FACT, primary check):**
  - `franken_mining @ f3134cb2:crates/fmine-materials/src/corpus.rs:21,238` sets `MATDB_MANIFEST_SCHEMA = "frankensim.matdb-manifest.v1"` and writes `{"schema":"frankensim.matdb-manifest.v1",...}` JSON (re-verified E253, E379).
  - `frankensim @ 1db0c11699:xtask/src/matdb_pack.rs:107-116` (`MATDB_PACK_COMPILER_SEMANTICS_VERSION = 13`) parses tab-separated manifests whose line 1 must equal `frankensim.matdb-manifest.v1`…`v9` (re-verified E315, E319). Mining's "compatible" JSON fails upstream compilation on line 1.
- **Naming collision & optics (FACT, live `crates.io` 2026-11-28):**
  - All 11 candidate names return HTTP 404: `fquarry`, `fquarryd`, `fquarry-mcp`, `fquarry-tui`, `fquarry-verify`, `fquarry-core`, `fagg`, `faggr`, `fagr`, `fstone`, `fagx`.
  - `fa` (`dtrebbien/fa-rs` `0.1.4`) and `fad` (`bearcove/fad` `0.1.0`) are already taken on crates.io, AND `franken_accounting @ 455fd0fd` names its binaries `fa` (`crates/fa-cli/Cargo.toml:18-19`) and `fad` (`crates/fad/Cargo.toml:17-18`) (re-verified E551–E552, E592–E594). Any `fa*` prefix (`fagg`, `faggr`, `fagr`, `fagx`) shares shell tab-completion and `fa*`/`FA_*` namespace with the accounting subprocess; `fag*` additionally reads as a slur in public registries; `fstone` collides with `fs*` (`fs-*`, `fsqlite`, `fsci`, `fsym`) and excludes sand-and-gravel pits.
- **Result:** `H-B1-A` is **KILLED**.

### 3.2 Test 2 — Refuting `H-B1-B` (FrankenSim direct linking, Whiten crusher test, FA 0.5.0/RED, `fnx`/`fsci` traps)

- **FrankenSim direct-Cargo impossibility & `MOR_CASE E581` audit correction (FACT, primary check):**
  - `frankensim @ 1db0c11699` pins `nightly-2026-07-06` (`rust-toolchain.toml:15`), enables `#![feature(generic_const_exprs)]` (`crates/fs-qty/src/lib.rs:20`), path-patches `asupersync = { path = "../asupersync" }` (`Cargo.toml:201`), and `crates/fs-ledger/Cargo.toml` hard-codes `fsqlite = { path = "../../../frankensqlite/crates/fsqlite" }` (re-verified E337–E338, E580, E582).
  - **Audit correction to `MOR_CASE E581` (R5:E86):** At committed `git show 1db0c11699:Cargo.lock`, only **one** `asupersync` entry exists (line 117, `0.6.2`, no `source` field). In the **working tree** `frankensim/Cargo.lock` (after `../asupersync` bumped to `0.7.0`), Cargo split the lock into **two** `asupersync` packages: `0.6.2` from `crates.io` (line 117) and `0.7.0` from path `../asupersync` (line 169). This proves in real time that path-patching `../asupersync` causes silent dual-runtime splits whenever a sibling moves!
  - Maturity & acceptance fences (re-verified E323–E325, E328–E335): `capability-maturity.json` lists 27 capabilities (`17 L2`, `10 L1`, **0 ≥ L3**, neither `matdb` nor `comminution` listed); `fs-matdb/src/query.rs:1971-1993` always attaches `ModelEvidence` (forcing `color_of` in `fs-evidence/src/color.rs:728-735` to `Estimated` and truncating receipt identity to an 8-byte `ProvenanceHash` prefix); `Unstated` uncertainty becomes `NumericalCertificate::no_claim()` (`query.rs:1483-1486`); `AGENTS.md:238-265` + `enumeration-ratchet.json` freeze `fs-material` at `errors=303`, `candidates=125`, `traits=62`, `with_fns=424` until Component v1 (`fs-ports/CONTRACT.md:99` is `v0`). Only **card data** and **oracle tests for existing leaf laws** fit the upstream menu without breaching the ratchet.
  - Lift drift (re-verified E373–E376): `10,907` commits elapsed between mining's `20463525d` pin and `1db0c11699`; `4/14` lifted files changed (`fs-math/src/det.rs`, `fs-sparse/src/{lib,direct,precond}.rs`), while `10/14` (including `fs-rand/src/philox.rs`, `fs-blake3/src/lib.rs`, `fs-evidence/src/{color,claim_class,useful_bound}.rs`) are byte-identical.
- **Whiten-crusher-on-`ClosedGrindingCircuit` empirical test (FACT, `deliverables/scripts/b1_whiten_circuit_test.py` + `circuit.rs` / `separation.rs`):**
  - Standard Whiten (1972) crusher equations: $x = f + B C x \Rightarrow p = (I - C)(I - B C)^{-1} f$. Substituting $x' = C x$ yields internal breakage feed $x' = C f + \operatorname{diag}(C) B x'$ and product $p = (I - C)f + (I - C) B x'$.
  - **Code check 1 (`separation.rs:113-131`):** `ClassifierCard::from_model_card` requires `source.law.0 == "rosin-rammler-water-bypass-classifier" && source.law_version == 1` with 3 parameters (`corrected-cut-size`, `sharpness`, `water-recovery-to-underflow`). It **refuses** Whiten's piecewise compact-support $C(d)$ ($0$ for $d < K_1$, $1$ for $d \ge K_2$).
  - **Code & numerical check 2 (`circuit.rs:244-370`, `b1_whiten_circuit_test.py`):** Running `circuit.rs`'s exact triangular loop (`escape = s * (r * fragmented + q) + purged`) with $s=1, r=C, f_{\text{in}} = Cf$:

    | Test fixture | Direct Whiten $\sum p$ (tph) | `x'` vs $C x_{\text{dir}}$ max err | Raw `circuit.rs` `product` (`overflow`) $\sum$ (tph) | Missing bypass $(I-C)f$ (tph / %) | `bypass + overflow` vs Direct Whiten max err |
    |---|---:|---:|---:|---:|---:|
    | 3-class cone crusher (CSS 25 mm, $K_1=18, K_2=45$) | 250.000 | $2.84 \times 10^{-14}$ | 179.300 | **70.700 (28.3%)** | $7.11 \times 10^{-15}$ |
    | 6-class limestone cone (CSS 19 mm, $K_1=14, K_2=36$) | 400.000 | $2.84 \times 10^{-14}$ | 314.660 | **85.340 (21.3%)** | $2.84 \times 10^{-14}$ |
    | 100%-bypass fine feed ($f = [0,0,200]$, all $d < K_1$) | 200.000 | — | **REFUSED** (`circuit.rs:210`, `dry_fresh > 0`) | 200.000 (100%) | — |
    | Unbreakable oversize ($C_0=1, B_{00}=1$) | Singular (refused) | — | **REFUSED** (`circuit.rs:282`, `TrappedClass`) | — | Consistent refusal |

  - **Verdict on the Whiten hypothesis:** **Algebraically TRUE** for the internal breakage-zone subproblem (machine-precision $2.8 \times 10^{-14}$ agreement, and `circuit.rs:257`'s `escape` formulation avoids catastrophic cancellation in $1 - C_i B_{ii}$ and detects trapped oversize); **FALSIFIED as a drop-in reuse of FrankenSim's `ClosedGrindingCircuit`** due to Rosin-Rammler hard-coding, 21–28% missing pre-breakage bypass mass, and zero-$Cf$ refusal.
- **`franken_accounting @ 455fd0fd` incompatibility (FACT, primary check):**
  - Pins `asupersync = "=0.5.0"` (`Cargo.toml:64`, rev `78b64636e`, re-verified E404, E548), which carries the `Cx<cap::None>` → `Cx<cap::All>` child-region capability escalation fixed in `asupersync v0.6.0` (`CHANGELOG.md:775-783`, re-verified E503).
  - Verified status is **RED** (`README.md:16`, re-verified E398). `units.toml` has 13 units and **zero mass units**, even though `conversion_laws.toml:41-76` defines mass laws against unregistered codes (`XAU_OZ`, `OZ`, `GRAM`, `KG`) (re-verified E408–E409). `fa-cli/src/external_subledger.rs:60-71,104-115` whitelists only `source_digest, account, side, amount, entity, party` and rejects any extra dimension with `"unsupported field"` even though kernel `fa-journal/src/external_subledger.rs:46-52` holds `dimensions: Vec<(u32, VId)>` (re-verified E415–E417). `crates/fa/src/consolidation.rs:1-20,206` confirms consolidation posts nothing and does not eliminate unrealized profit in inventory (re-verified E421–E422).
- **`franken_networkx @ 16d42659c` & `frankenscipy @ f16c708bc` traps (FACT, primary check):**
  - `fnx-algorithms`: `network_simplex_int.rs` at HEAD `16d42659c` is **1,138 lines, 15 `#[test]`**, std-only, overflow-safe `i128` intermediates (`23519093f`, 2026-11-22), whereas `crates.io` `0.4.1` (tag `v0.4.1`, published 2026-11-21) is **877 lines, 6 `#[test]`** without the overflow fix (re-verified E557–E561). Worse, `fnx-algorithms/src/lib.rs:1928-1933` (Dijkstra) and `:11937-11958` (Edmonds-Karp) silently `.unwrap_or(1.0)` on missing, negative, or non-finite weights/capacities (re-verified E562–E563) — turning an impassable haul bridge into a `$1/st` road!
  - `frankenscipy`: `fsci-opt/src/linprog.rs:208-216` takes dense `&[Vec<f64>]` with no presolve (`:38-39`); `milp` defaults to `max_nodes = 2_048` (`lib.rs:1800`) branching on first fractional variable, no cuts, no QP; `fsci-spatial/src/lib.rs:1` requires `#![feature(portable_simd)]` and is Euclidean-only; `fsci-linalg` and `fsci-sparse` depend on `rayon` (normal dep on crates.io 0.5.1, re-verified live) creating thread-count determinism risk (`H-RAYON`); and `frankenscipy/Cargo.toml:29` declares `license = "MIT"` (published as `MIT` on crates.io!) while `LICENSE:1` carries the OpenAI/Anthropic Rider (re-verified E568–E579).
- **Result:** `H-B1-B` is **KILLED**.

### 3.3 Test 3 — Refuting `H-B1-C` & Stress-Testing `H-B1-D` (TxDOT Tranche A1 Live Audit & RISK-17)

- **TxDOT CRSQC + BRSQC live empirical audit (FACT, `b1_substrate_and_txdot_probe.py`, fetched 2026-11-28):**
  - **CRSQC** (`concrete-rated-source-quality-catalog.pdf`, 2026-06-30, SHA-256 `79906cfa38dd08e720fa33b24f136d94cf06de83aa0c4c27982ac69b539fb58f`): **0 copyright notices**, **204 unique producer rows** (`115` carry comma-separated multi-material codes like `018, 061`; `33` out-of-state `00xxxxx`; `80` carry `*` project-testing flags with inconsistent spacing `19 *` vs `5*`), top codes `062` (60), `063` (58), `018` (45), `061` (42), `012` (21). Re-verified E384–E389: line 111 legend indeed mislabels `FA - RSAI = Coarse Aggregate Rated Source Acid Insoluble`, and `CoTE` (`144` numeric values in `[3.6, 6.3]`) prints **no unit** (`µε/°F` vs `µε/°C` remains `OPEN` until Tex-428-A is verified).
  - **BRSQC** (`bituminous-rated-source-quality-catalog.pdf`, 2026-06-30, SHA-256 `67a9735a30b9f03ac273d2e431181e307629abb119e46d1d1d3709016191d1ba` — live URL fixed from R3's 404!): **0 copyright notices**, **127 rows** (`122` unique producers, `33` out-of-state), explicitly lists `Tex-260-F`, `Tex-410-A`, `Tex-411-A`, `Tex-461-A`, `Tex-612-J`, plus separate **Table 10 (Microsurfacing `RSSMS`)** and **Table 11 (Lightweight Surface Treatment: `RSPS`, `RSFT`, `Abs`, `Unit Wt.` in `lb./ft.3`)**.
  - **Discovery A — R3's limestone lint falsified:** On CRSQC, siliceous gravel `012` (`n=21`) has `CA-RSAI ∈ [85, 100]` (`0 < 80`, holds), **but** crushed limestone `018` (`n=45`) has `CA-RSAI ∈ [0, 34]` with **4 legitimate rows `> 10`**: `0914710` Pate (`12`), `2407135` Sun City Rock (`12`), `0040111` Vulcan Alanza (`34`), `1516320` Vulcan Medina (`12`). Hard-failing transcription at `> 10` causes false rejects on real siliceous limestones.
  - **Discovery B — Cross-catalog divergence forces a new selector axis:** Across **65 unique shared `(producer_code, material_code)` keys** in CRSQC and BRSQC on the **exact same date (2026-06-30)**, **57 differ on RSLA, 50 differ on RSMD, and 55 differ on RSAI** (and `RSSM` differs from `RSSHM`/`RSSST`, e.g., `0050317/018`: CRSQC `RSLA=28, RSSM=12, RSMD=15, CA-RSAI=4` vs BRSQC `RSLA=31, RSSHM=31*, RSSST=36*, RSMD=26, RSAI=6`; `0713409/018`: `RSLA=31, RSSM=18, RSMD=23` vs `RSLA=32, RSSHM=26, RSSST=22, RSMD=22`). Merging both catalogs under `(producer_code, material_code)` without an `agency_catalog_program` selector axis triggers immediate `SingleClaimOnly` refusal on 98%+ of overlapping quarries!
- **Upstream eligibility check (refuting `H-B1-C`):** `frankensim @ 1db0c11699:AGENTS.md:262-265` explicitly welcomes **card data** and **oracle tests for existing leaf laws**; `xtask/src/matdb_pack.rs` supports `manifest.v3` + `constitutive-v1` with zero Rust enum/trait changes in `fs-material`. Refusing upstreaming leaves E001 unsatisfied without technical necessity. Likewise, excluding DEM/3DEP/imagery rasters blocks FA-1/FA-3 volumetric survey checks (`fmine-io/src/las.rs:11-29` refuses LAZ and caps at 2M points, re-verified E251; `fdgr` has zero volumetrics, E585) and FA-5 3DEP pit-change checks. Thus `H-B1-C` is **DOWNGRADED**.
- **RISK-17 Licence Rider audit (FACT, primary check):** `asupersync @ 22b64e628:LICENSE:18-39` defines `"Restricted Parties"` as OpenAI, Anthropic, affiliates, and anyone `"acting directly or indirectly on behalf of, for the benefit of, or under the direction of"` them, and defines prohibited `"use"` to include `"benchmarking, testing, analyzing ... or incorporating the Software or any Derivative Works into any ... evaluation harness, or pipeline for machine learning"` (re-verified E591). Every single one of the 9 checked suite repos carries this exact rider in `LICENSE:1`. This does **not** kill `H-B1-D` for owner-controlled internal runs, but it **forbids** launching a public or third-party gym evaluating OpenAI/Anthropic agents without explicit written owner waiver / counsel clearance (`GATE-LIC-01`).
- **Refuting `H-B1-E`:** Directly contradicts E001 ("built on asupersync and the franken suite; really leverage and expand on frankensim ...; franken_accounting as the book of record") and suite `deny.toml` bans (`tokio`, `rusqlite`, `petgraph`, C solver FFI, E539). **KILLED** as primary architecture; retained solely as out-of-process `Oracle` lane and owner-ratified nuclear fallback under `KILL-LIC-1`.

### 3.4 Primary-Source Re-Verification Ledger (`MOR_CASE` Audit Trail)

| `MOR_CASE` Row(s) | Primary Source Re-Checked (2026-11-28) | Outcome | Key Detail Verified / Amended |
|---|---|---|---|
| `E109–E111, E531–E537` | `franken_mining @ f3134cb2`: `Cargo.toml`, `fmine-projection/Cargo.toml`, `fmine-runtime/Cargo.toml`, `git grep asupersync::` | **CONFIRMED** | Zero `.rs` files in `fmine-*` contain `asupersync::`; `0.6.2` arrives solely through `fsqlite =0.5.1`. |
| `E251, E253, E379` | `franken_mining @ f3134cb2`: `fmine-materials/src/corpus.rs:21,238`; `fmine-crs/CONTRACT.md` | **CONFIRMED** | `fmine-materials` emits JSON `{"schema":"frankensim.matdb-manifest.v1",...}`, incompatible with TSV `xtask matdb-pack`; `fmine-crs` has WGS84 UTM + Helmert + mine-grid hull only. |
| `E315–E338, E373–E376` | `frankensim @ 1db0c11699`: `rust-toolchain.toml`, `Cargo.toml`, `AGENTS.md`, `capability-maturity.json`, `enumeration-ratchet.json`, `xtask/src/matdb_pack.rs`, `fs-evidence/src/color.rs`, `fs-matdb/src/query.rs`, `fs-qty/src/lib.rs`, `fs-ledger/Cargo.toml` | **CONFIRMED** | `nightly-2026-07-06`, `generic_const_exprs`, path `../asupersync` + `../../../frankensqlite`, 923 `seed-v1` entries (873 packs), 27 capabilities (`17 L2`, `10 L1`), semantics v13, `4/14` lifted files drifted over 10,907 commits. |
| `E581` | `frankensim`: `git show 1db0c11699:Cargo.lock` vs working-tree `frankensim/Cargo.lock` | **CORRECTED** | Committed `1db0c11699:Cargo.lock` has **only** `asupersync 0.6.2` (line 117); **working-tree** `Cargo.lock` split into `0.6.2` (crates.io, line 117) + `0.7.0` (path `../asupersync`, line 169). Proves path-patch split risk live. |
| `E349–E353` | `frankensim @ 1db0c11699`: `comminution/circuit.rs:200-415`, `separation.rs:101-225`, `b1_whiten_circuit_test.py` | **EXTENDED** | Internal breakage kernel matches dense $(I-BC)^{-1}$ to $2.8 \times 10^{-14}$; drop-in Whiten **FALSIFIED** (Rosin-Rammler hard-coding, 21.3–28.3% omitted bypass $(I-C)f$, zero-$Cf$ refusal). |
| `E384–E390` | Live TxDOT `CRSQC` (SHA-256 `79906cfa...`) & `BRSQC` (SHA-256 `67a9735a...`), both 2026-06-30, `b1_substrate_and_txdot_probe.py` | **EXTENDED** | Verified 204 CRSQC rows (115 multi-material, 80 `*`), 127 BRSQC rows (incl. Tables 10–11), 0 copyright notices, FA-RSAI legend erratum, missing CoTE unit; **falsified** R3's `018 CA-RSAI ≤ 10` lint (4/45 in `12..34`); **discovered** 65/65 shared `(prod,mat)` keys diverge across catalogs (`57` RSLA, `50` RSMD, `55` RSAI). |
| `E398, E404, E408–E409, E415–E422, E548–E553` | `franken_accounting @ 455fd0fd`: `README.md:16`, `Cargo.toml:64`, `units.toml`, `conversion_laws.toml`, `fa-cli/src/external_subledger.rs`, `fa-journal/src/external_subledger.rs`, `fa/src/consolidation.rs`, `fa-money/src/{amount,unit}.rs` | **CONFIRMED** | RED status, `asupersync =0.5.0`, 13 units (0 mass) vs unregistered mass laws, CLI feed field whitelist refuses dimensions, `consolidate` posts nothing and skips unrealized inventory profit. |
| `E496–E508, E519–E530, E591` | `asupersync @ 22b64e628` & `v0.7.0`, `frankensqlite @ 17176dfe4` & `v0.5.1`, `fastmcp_rust @ 83e91863`, `frankentui @ 0cfce8dd`, live `crates.io` API | **CONFIRMED** | `v0.6.0` fixed `Cx<cap::None>` escalation; `v0.7.0` tag vs HEAD `service-protocols`/`sqlite` feature divergence; `fsqlite-core 0.5.1` non-optional `^0.6.2`; `asupersync/LICENSE:18-39` rider explicitly covers ML evaluation harnesses. |
| `E557–E579, E592–E594` | `franken_networkx @ 16d42659c` & `v0.4.1`, `frankenscipy @ f16c708bc`, live `crates.io` API | **CONFIRMED** | `network_simplex_int.rs` HEAD 1,138 LOC/15 tests vs `v0.4.1` 877/6; silent `1.0` default in Dijkstra & Edmonds-Karp; dense LP/2,048-node MILP/no QP/`portable_simd`/`rayon` deps/`MIT`-vs-rider mismatch in `frankenscipy`; all 11 `fquarry*` + candidate names 404 on crates.io while `fa`/`fad` exist. |

---

## 4. Self-Attack on `H-B1-D`

What is weakest in `H-B1-D`, and what observation would make us abandon it?

1. **Multi-closure friction tax vs waiting for `fsqlite` `0.6.0` (`^0.7`):** Running 4 workspaces (`main`, `ingest`, `mcp`, `oracle`) + `exchange/` staging/promotion + `fa` subprocess + `xtask matdb-pack` subprocess introduces 3 `Cargo.lock` files, 3 toolchains (`nightly-2026-08-31`, `nightly-2026-08-25`, `nightly-2026-07-06` for FrankenSim parity), and serialization overhead across airlocks. *Counter-check:* `frankensqlite @ 17176dfe4` already bumped to `asupersync 0.7.0` on 2026-11-27 (`2fd94f0f7`). If `fsqlite 0.6.0` publishes on crates.io before M0 kickoff (`H-FSQL-NEXT`), `ingest` immediately collapses its runtime split (keeping `fquarry-geo` separated only to isolate heavy parsers/projection from `main` kernels). **Abandonment observation:** If `exchange/` maintenance + cross-workspace CI exceeds 15% of M0 engineering hours while `fsqlite 0.6.0` is live, collapse `ingest` into `main` behind a feature-isolated crate boundary (keeping only `mcp` and `fa` isolated).
2. **`asupersync =0.7.0` + `ftui 0.11.1` + `fsci-* 0.5.1` uncompiled hypothesis:** No `cargo` build ran in this pass (forbidden by host load). `asupersync` README calls it `"Experimental, pre-1.0"`, carries 722 open / 90 P0 beads, half its 24 lab oracles are unfed (E514–E518), and `fsci-spatial`/`fsci-linalg` require `#![feature(portable_simd)]` + `rayon` (`H-RAYON`). **Abandonment observation:** If `INT-AS-001` fails to compile a single-`Cx` `main` closure on macOS arm64 + Linux x86_64 or fails `assert_deterministic_for_seeds` over 1,000 seeds within 2 weeks of M0 kickoff, trigger **Fallback A-F** (`std` threads/sockets daemon preserving the region/obligation API, recorded debt bead) and drop `fsci-spatial` in favor of lifted `fmine-crs` + own 2D TIN (`fs-ivl` predicates + Bowyer-Watson).
3. **`RISK-17` existential trap for the gym:** Because the owner wants an AI-agent gym (E001) and frontier agents include OpenAI/Anthropic models, the rider in `asupersync/LICENSE:18-39` could legally prohibit running Anthropic/OpenAI agents inside an `asupersync`/`frankensim`-based harness unless the owner (who is the copyright holder, `Jeffrey Emanuel`, `LICENSE:27`) grants an express written license/exception for FrankenAggregates gym evaluation! **Abandonment observation:** If counsel advises that no written rider carve-out can permit evaluating OpenAI/Anthropic agents in the gym, `KILL-LIC-1` fires and forces an owner decision between restricting the gym to non-restricted models or splitting the harness onto rider-free code (`H-B1-E`).
4. **Nightly lock-in from `fsci-spatial` / `asupersync`:** Consuming `fsci-spatial` forces `#![feature(portable_simd)]` in the dependency graph, and `asupersync` defaults include `nightly-outcome-try`. **Mitigation baked into `H-B1-D`:** `fquarry-*` crates forbid `#![feature(...)]` (`xtask check-features`), `asupersync` disables `default-features` (keeping `nightly-outcome-try` off), and `fsci-spatial` is confined strictly to `fquarry-survey` (optional until M1) so `main` can compile on stable Rust the moment `asupersync` stabilizes.

---

## 5. Verdicts and Bead Updates

| Hypothesis | Bead ID | Origin | Verdict | Confidence | Role in Final Design |
|---|---|---|---|---|---|
| **H-B1-A** (Single-workspace mining copy on `0.6.2`, JSON `matdb`, `fagg-`) | `bb-4e3` | `proposed` | **KILL** | `high` | Rejected for runtime, `matdb`, and naming; reuse only `deny.toml` bans, `lifts.toml` provenance/SHA-256 checks, `refusals.toml` codegen, and per-target closure audit. |
| **H-B1-B** (Direct Cargo link of FrankenSim, suite HEADs, FA; drop-in Whiten on `ClosedGrindingCircuit`) | `bb-2st` | `proposed` | **KILL** | `high` | Rejected for build coupling, `0.5.0` escalation, ratchet breach, and Whiten bypass/classifier mismatch; salvage `circuit.rs:257` `escape` algebra as an upstream oracle test and `fquarry-plant` pattern. |
| **H-B1-C** (4-closure `0.7.0` + local-only `aggdb` + raster-free geo) | `bb-ca1` | `proposed` | **DOWNGRADE** | `high` | Multi-closure isolation, lifts, and `fquarry-` naming adopted; local-only `aggdb` and raster exclusion retained only as explicit fallbacks (`KILL-GEO-1`, upstream stall). |
| **H-B1-D** (Witnessed 4-closure `0.7.0` core + TSV-parity `aggdb` with upstream feeder + compiled-geo boundary + `fquarry-`) | `bb-3h0` | `third_alternative` | **SURVIVE (amended)** | `medium` | **Primary architecture**, amended with: (1) mandatory TxDOT `agency_catalog_program` axis + soft limestone CA-RSAI anomaly check; (2) original `fquarry-plant` Whiten solver; (3) pre-M0 `GATE-LIC-01`; (4) M0 oracle-lane geo deferring `fquarry-geo` rasters to M1 (≤12 main crates). |
| **H-B1-E** (Mainstream Rust/C stack: `tokio`, `rusqlite`, GDAL/PROJ, HiGHS) | `bb-2kb` | `proposed` | **KILL** | `high` | Rejected as production graph; retained strictly as out-of-process `Oracle` lane and owner-ratified fallback under `KILL-LIC-1`. |

All five beads were updated in `/Users/jemanuel/projects/franken_aggregates/planning/brenner` via `br update` with matching `state` (`killed|downgraded|survived`) and `confidence`.

---

## 6. Recommended Design

### 6.1 Build-Graph Closures, Pin Policy, Single-`Cx` Convergence, and Witnessed Admission

**DESIGN — Closure topology (4 Cargo workspaces + 2 external subprocesses):** Root `Cargo.toml` sets `[workspace] exclude = ["ingest", "mcp", "oracle"]`; each workspace owns its own `Cargo.lock` and `rust-toolchain.toml`.

| Closure | Path | Toolchain | `asupersync` ID | Members | Consumes / Runs | Collapse / Exit Condition |
|---|---|---|---|---|---|---|
| **main** | `/` | `nightly-2026-08-31` (zero `#![feature]` in `fquarry-*`) | **Exactly one:** crates.io `=0.7.0`, `default-features = false` | ≤ 12 `fquarry-*` crates through M1 (see §6.3) + `xtask` | `asupersync =0.7.0`, `franken-{kernel,evidence,decision} =0.7.0`, `fsci-{stats,interpolate,opt} =0.5.1` (M1: `fsci-spatial`), `ftui =0.11.1` (M2), `franken-markdown =0.9.0` no-`batch` (M2) | Permanent |
| **ingest** | `ingest/` | `nightly-2026-08-31` | None at M0; `=0.6.2` only when `fsqlite =0.5.1` admitted (never named) | `fquarry-ingest`, `fquarry-geo`, `fquarry-projection` | `fsqlite =0.5.1` (`blocking` API only); external oracles (`curl`, `bsdtar`, `pdftotext`, PROJ/GDAL/PDAL) | Runtime split collapses into `main` once `H-FSQL-NEXT` (`fsqlite 0.6.0` on `^0.7`) ships; `fquarry-geo` stays parser-isolated |
| **mcp** | `mcp/` | `nightly-2026-08-25` | `=0.6.2` (via `fastmcp-rust`) | `fquarry-mcp` (M1) | `fastmcp-rust =0.14.0`, path `../crates/fquarry-wire` | Stays out-of-process even after `UA-FMCP-1` (`0.7.x`) so MCP crashes never kill `fquarryd` |
| **oracle** | `oracle/` (dev/CI only) | `nightly-2026-08-31` | Any (never production) | `fquarry-oracles` | `fnx-algorithms =0.4.1`, `fnp-ndarray =0.6.0`, `fp-frame =0.7.1`; subprocesses HiGHS, NetworkX, SciPy, PROJ/GDAL/PDAL | Never ships |
| **FA worker** | none | FA's | None in any `fquarry` lock | Called by `fquarry-fa-bridge` | Pinned `fa`/`fad` binary digest + `exit_codes.toml` digest | Subprocess permanently (new ADR required even if FA moves off `0.5.0` and goes GREEN) |
| **matdb parity** | none | `nightly-2026-07-06` (pinned FrankenSim checkout) | None in any `fquarry` lock | Called by `xtask check-matdb-parity` in CI | Pinned `frankensim @ 1db0c11699` `xtask matdb-pack` | Revisit only if FrankenSim leaves nightly + stabilizes `fs-matdb` on `0.7.x` |

**DESIGN — Cross-closure airlock (`INV-SUB-1`):**
- Closures share **only** `fquarry-wire` (`std` + `serde`/`serde_json`; zero `asupersync`, `fsqlite`, `frankensim`, or `fa` types).
- Artifacts cross from `ingest` → `main` strictly as content-addressed `exchange/<format-id>/<blake3>/` objects promoted by digest + golden-reader validation (`FMT-GEO-1` compiled site/network/volume artifact, `FMT-CORPUS-1` public-data bundle, `FMT-SNAP-1` resolver snapshot). `mcp` ↔ `main` crosses via local Unix-socket NDJSON (`FMT-ENV-1`). `main` ↔ `fa` crosses via fresh per-call working directory (`FMT-FAINTENT-1`, FA `README.md:1935`).

**DESIGN — Version-pin policy (`P-1..P-7`):**
1. Exact crates.io pins (`=x.y.z`) for all `Consume` rows; git SHA + blob SHA-256 for all `Lift` rows; binary + `exit_codes.toml` SHA-256 for `Subprocess`/`Oracle` rows. Zero path dependencies to sibling working trees.
2. **Tag-only feature selection:** Every `asupersync` feature in `Cargo.toml` is verified against `git show v0.7.0:Cargo.toml` (never HEAD): `default-features = false`, explicit `slim-runtime-profile` + `process` (for `fa`/ingest subprocesses; `nightly-outcome-try`, `sqlite`, `kafka`, `tls-native-roots`, `service-protocols` strictly OFF).
3. **One `Cx` per closure:** `asupersync::Cx` is confined exclusively to `fquarry-runtime` and `fquarryd`. Pure domain kernels (`fquarry-plant`, `fquarry-market`, `fquarry-tally`, `fquarry-gym` steppers) take **no** `asupersync` dependency; they receive explicit domain clock (`AggTime`), Philox `StreamKey`, and a cooperative `cancel: &mut dyn FnMut() -> bool` predicate. `franken_kernel::Cx`, `fs_exec::Cx`, and `fsqlite_types::cx::Cx` are banned from `fquarry-*` source via `xtask check-runtime-ids`.
4. **Region tree (`CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>` from `asupersync/src/cx/cap.rs:85`):**
   - `ProcessRegion(fquarryd)` → `CompanyRegion{company_id}` (`rest_for_one`):
     - `JournalWriterRegion <0,1,0,1,0>` (single writer; wall clock journaled as receipt evidence only)
     - `WorldTickRegion{scenario} <0,0,0,0,0>` (`checkpoint()` between ticks; zero IO/random/time)
     - `ReplicateRegion{scenario} <1,0,0,0,0>` (`JoinSet` + bulkhead fan-out; deterministic Philox seeds as inputs)
     - `AgentSessionRegion{agent}* <0,1,0,1,0>` (bounded `Budget{deadline, poll_quota, cost_quota}`)
     - `FinanceBridgeRegion <0,1,0,1,0>` (spawns pinned `fa`/`fad`)
     - `IngestBridgeRegion <0,1,0,1,0>` (invokes `ingest` binary)
     - `OperationsRegion <1,1,0,1,0>` (CLI socket, `mcp` socket, TUI feed)
5. **Anti-decay admission rule (`GATE-STACK-USE-01`):** A `franken-stack.lock` `Consume` row stays `candidate` and cannot transition to `admitted` until ALL FIVE pass in CI:
   1. Per-target `cargo metadata` / `cargo tree` confirms **1** package ID per closure (checking `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu` separately so wasm32 `tokio` edges cannot false-fail, `fm/xtask/src/int_as.rs:228-237`).
   2. `deny.toml` passes (`tokio`, `rusqlite`, `petgraph`, `arrow`, `openssl`, C solver FFI banned; `multiple-versions = "deny"` with pair-by-pair justification; `LICENSE` SHA-256 verified against `GATE-LIC-01`).
   3. **Call-site witness:** `xtask check-stack-use` verifies ≥ 1 non-test `.rs` symbol import in the confined crate (e.g., `asupersync::Cx` in `fquarry-runtime/src/**`).
   4. **Runtime protocol witness (for `FQ-AS-00`):** `LabRuntime` test `lab_protocol_determinism` passes `assert_deterministic_for_seeds` over `N = 1,000` seeds exercising mid-tick agent cancellation, two-phase `mpsc` journal commit obligation, and FA subprocess timeout (never relying on the 12 unfed lab oracles, E514).
   5. **Transitive side-effect record:** Any forced feature (e.g., `fsci`'s `serde_json` `preserve_order`), thread pool (`rayon`), or duplicate-crate skip is recorded in `franken-stack.lock`.

```toml
# franken-stack.lock — canonical witnessed admission row (DESIGN, schema_version = 2)
[[foundation]]
id = "FQ-AS-00"
name = "asupersync"
posture = "consume"
closure = "main"
pin = "=0.7.0"
source = "crates.io"
features_from_tag = ["slim-runtime-profile", "process"]   # verified against git tag v0.7.0
default_features = false
confined_to = ["fquarry-runtime", "fquarryd"]
license_id = "LicenseRef-MIT-OpenAI-Anthropic-Rider"
license_sha256 = "<sha256 of LICENSE at v0.7.0>"          # checked by GATE-LIC-01
admission_gate = "INT-AS-001"
call_site_gate = "xtask check-stack-use: non-test asupersync::Cx in fquarry-runtime/src/**"
protocol_witness = "fquarry-runtime::tests::lab_protocol_determinism (N=1000 seeds)"
transitive_effects = ["9 deny.toml duplicate-version skips; zero rayon normal dep"]
fallback = "Fallback A-F: std threads/sockets daemon preserving region/obligation types"
status = "candidate"                                       # becomes admitted only when all 5 checks pass
```

```rust
// fquarry-wire (std + serde only; zero sibling runtime/physics types)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoClaimFlags; // ZST: custom Serialize emits 5 constant `false` fields, no setters:
// reserve_disclosure_claim, execution_authorized, geotechnical_signoff,
// regulatory_compliance_claim, source_qualification_claim (INV-002 + R2 Pedigree)

// fquarry-core kernel boundary (zero asupersync dependency in domain kernels)
pub struct KernelStepInput<'a> {
    pub sim_time: AggTime,                  // domain clock (Event/Hour/Day/Week/Quarter/Year), never asupersync::Time
    pub rng_key: PhiloxStreamKey,           // (scenario, replicate, company, site, day, process), never Cx::random_u64
    pub should_cancel: &'a mut dyn FnMut() -> bool, // bridged to Cx::checkpoint() inside fquarry-runtime only
}
```

### 6.2 Per-Dependency Posture Matrix & `franken_accounting` Bridge

| Lock ID | Foundation | Posture | Pin / Source | Confined To | Fallback (with Debt Bead) |
|---|---|---|---|---|---|
| `FQ-AS-00` | `asupersync` | **Consume** | crates.io `=0.7.0`, defaults off, `slim-runtime-profile` + `process` (from tag `v0.7.0`) | `fquarry-runtime`, `fquarryd` | `Fallback A-F`: std threads/sockets daemon keeping region/obligation types |
| `FQ-FK-00` | `franken-{kernel,evidence,decision}` | **Consume** | crates.io `=0.7.0` (zero `asupersync` dep) | `fquarry-claim`, `fquarry-decide` | Schema-compatible local types |
| `FQ-FSIM-00` | `frankensim` leaf kernels | **Lift** | git `1db0c11699`: `fs-rand/src/philox.rs`, `fs-blake3/src/lib.rs`, `fs-math/src/det.rs`, `fs-evidence/src/{color,claim_class,useful_bound}.rs`, `fs-ivl/src/{expansion,predicates}.rs` | `fquarry-core`, `fquarry-claim`, `fquarry-geo` | Permanent lift (`KILL-3`), audited quarterly by `GATE-FSIM-DRIFT` |
| `FQ-MATDB-00` | `frankensim` `matdb` + `xtask` | **Data + Subprocess Oracle** | git `1db0c11699` (semantics v13, `manifest.v3`, `constitutive-v1`) | `fquarry-materials`, `xtask` | Local sealed `aggdb` only (own TSV parser) |
| `FQ-FNX-00` | `franken_networkx` | **Lift (HEAD) + Oracle** | Lift `network_simplex_int.rs` @ `16d42659c` (1,138 LOC, std-only, overflow-safe); crates.io `=0.4.1` in `oracle/` only | `fquarry-market::net` (lift); `fquarry-oracles` | Own successive-shortest-path integer MCF |
| `FQ-FSCI-00` | `frankenscipy` | **Consume** | crates.io `=0.5.1`: `fsci-stats`, `fsci-interpolate`, `fsci-opt` (M0/M1); `fsci-spatial` (M1, `fquarry-survey` only). **Never** `fsci-linalg`/`fsci-sparse` in scored lanes until `H-RAYON` passes | `fquarry-plant`, `fquarry-market`, `fquarry-survey` | Lifted `fmine-lp` + own QR OLS / Bowyer-Watson TIN |
| `FQ-FMINE-00` | `franken_mining` | **Lift + Pattern** | Lift @ `f3134cb2`: `fmine-lp` (CSR PDLP + certified dual bound), `fmine-crs` (UTM/Helmert/hull), `fmine-recon` (generalize `[dry_st, water_st]` + N products, drop 128/64/48 caps), `fmine-flow::{graph,balance}`, `fmine-geom::volcert`, `fmine-io::{xlsx,zip_inflate,dxf,las}` | `fquarry-plant`, `fquarry-tally`, `fquarry-geo` | Own PDLP / WLS / readers |
| `FQ-FSQL-00` | `frankensqlite` | **Consume (ingest → main)** | crates.io `=0.5.1` in `ingest/` (`blocking`, `fts5`, `rtree`) → move to `main` on `^0.7` (`H-FSQL-NEXT`) | `fquarry-projection`, `fquarry-ingest` | Journal + in-memory indexes at M0 |
| `FQ-FA-00` | `franken_accounting` | **Subprocess** | git `455fd0fd` + `fa`/`fad` binary & `exit_codes.toml` SHA-256 | `fquarry-fa-bridge` | Signed canonical `PostEntry` outbox + BLAKE3 trial-balance verifier |
| `FQ-FMCP-00` | `fastmcp-rust` | **Consume (mcp)** | crates.io `=0.14.0` in `mcp/` | `fquarry-mcp` (M1) | CLI NDJSON robot envelope (`fquarry --json`) |
| `FQ-FTUI-00` | `frankentui` | **Consume (main, M2)** | crates.io `=0.11.1` (optional `asupersync-executor` on `0.7.0`) | `fquarry-tui` (M2) | CLI + Markdown reports |
| `FQ-FMD-00` | `franken_markdown` | **Consume no-`batch` (M2)** | crates.io `=0.9.0`, `default-features = false` | `fquarry-cli` / reports (M2) | Plain Markdown |
| `FQ-ORA-*` | HiGHS, NetworkX, SciPy, PROJ, GDAL, PDAL, `pdftotext`, `curl`, `bsdtar` | **Oracle** | Pinned version + binary SHA-256 | `oracle/`, `ingest/` | Per-fixture golden hash |
| `FQ-AVOID` | `frankengraphdb`, `frankensearch` (until `^0.7`), `frankenjax`, `frankentorch`, `franken_nlp`, `fs-ledger`, `fs-exec`, `fs-qty`, `sec_full_text_search_api`, `smartedgar_mcp`, `franken_trends` (M0) | **Avoid** | — | Banned in `deny.toml` | — |

**DESIGN — `franken_accounting` bridge workarounds & consolidated upstream asks (`455fd0fd`):**
- Because `fa subledger detail` refuses dimensions beyond `entity`/`party` (`fa-cli/src/external_subledger.rs:104-115`), `units.toml` has no mass unit, and `fa consolidate` posts nothing and skips unrealized inventory profit (`consolidation.rs:1-20,206`), `fquarry-fa-bridge` (M1): (1) computes all aggregates subledgers locally (stockpile FIFO/LIFO/WAVG layers, UoP & §613 percentage depletion by `end_use_class`, ARO, severance/delivery sales tax, intersegment eliminations); (2) posts **monthly money-only `PostEntry` summaries** carrying all registered FA dimensions (`cost_center`, `product`, `region`, `segment`) + BLAKE3 Merkle Workpaper digest via fresh-cwd `fa post --dry-run` → signed outbox → `fa commit --plan`; (3) carries tons/yd³ in Workpapers until `UA-AGG-1` lands; (4) satisfies FA's reviewer-independence rule in Sim via a world-owned `Referee` principal labelled `"referee-reviewed, not human-audited"` (`FA README.md:748`).
- **Consolidated extractive-suite FA asks (shared with mining & forestry):** `UA-FA-1` (P0) register `ST`, `TONNE`, `YD3`, `M3` units + exact `ST→KG` (`90718474/100000`) and `YD3→M3` (`0.764554857984`) laws (never `ton↔yd³`); `UA-FA-2` (P0, trivial) expose kernel's existing `dimensions` field on `fa subledger detail`; `UA-FA-3` (P0) posted consolidation eliminations incl. unrealized inventory profit; `UA-FA-4` (P0 Real) authenticated SoD (V19) + V34/V38 performance; `UA-FA-5` (P1) registry-driven book-to-tax reason codes (`PercentageDepletionExcess`, etc.) and UoP depletion schedule.

### 6.3 Crate Map (Aggregates-Local vs Upstream; ≤ 12 Main Crates Through M1)

Follow `franken_forestry` `ADR-SCOPE-01..04`: **modules first, crates when earned; no LOC budget registry** (owner waiver E130); milestone-locked crate & verb allowlist (`registries/scope.toml`, `GATE-SCOPE-01`).

| Workspace | Crate | Milestone | Responsibility & Key Modules |
|---|---|---|---|
| `main` (1) | `fquarry-wire` | M0 | Std + serde wire/exchange types (`FMT-ENV-1`, `FMT-GEO-1`, `FMT-CORPUS-1`, `FMT-FAINTENT-1`, `NoClaimFlags` ZST with 5 always-false flags incl. `source_qualification_claim`); shared by all 4 closures; zero runtime deps |
| `main` (2) | `fquarry-core` | M0 | Typed IDs (`SiteId`, `ProductId`, `ProducerCode`), units (`TonUnit {Short, Metric}`, `TonDenominator`, `FreightBasis`, `Money` exact `i128` at FA scale), `AggTime`/`QuadTemporalStamp`, lifted Philox/BLAKE3/det, generated `FQUARRY-REF-nnn` refusal catalog |
| `main` (3) | `fquarry-claim` | M0 | `Claim<T>` with `EvidenceClass`, `KnowledgeState`, typed `UuForm` (consumed/mirrored from `fs-evidence`: `FlippingUnknown`, `UnknownPlausibilityBound`), `AdditivityClass` (refuses averaging non-additive specs), `SourceQualification`, `Fence` antitrust guard, `compile_fail` doctests |
| `main` (4) | `fquarry-materials` | M0 | Sealed `aggdb` TSV reader/emitter, full 32-byte receipt hashes, four-identity model (`Mineral`, `Lithology`, `SourceFacility`, `ProductSample`), method-precision cards, three-valued spec checks (`Pass`/`Fail`/`Indeterminate`), `constitutive-v1` correlation card runner |
| `main` (5) | `fquarry-ledger` | M0 | Append-only delta ledger, root-last CAS, forecast register-before-resolve ledger, `fs-eproc` analogue monitors, first-publication snapshots |
| `main` (6) | `fquarry-plant` | M0 | `grizzly` (original Whiten crusher solver + screen/wash/energy/wear cards), `slate` (lifted `fmine-lp` PDLP joint-product balance + Lane duals), `ledge`/`muckpile` cards, `survey` volume consumer (`fsci-spatial` TIN at M1) |
| `main` (7) | `fquarry-tally` | M0 | Generalized WLS reconciliation + gross-error localization + `[dry_st, water_st]` N-product stockpile smoother (lifted/generalized from `fmine-recon`/`fmine-flow`), scale tickets (`ScaleTicket`), CGP/st LMDI waterfall |
| `main` (8) | `fquarry-market` | M0 | Owned CSR road/rail/water graph (refuses bad weights), super-source multi-source Dijkstra `haulshed` catchments, lifted `network_simplex_int` transportation/SPE, `bidroom` quotes, `loadout` queues, `captive` integration, `almanac` workable days, `franken_railroads`-shaped `TariffItem`/`DemurrageRule` |
| `main` (9) | `fquarry-gym` | M0 | Sealed worlds, misspecification families, `PolicyArtifact`, baselines, planted exploits, CRN + alpha-spending scorer (`fquarry-sealer` binary built from separate `sealer` bin target/OS user) |
| `main` (10) | `fquarry-runtime` | M0 | **Sole `asupersync =0.7.0` owner** (`Cx`, region tree, `Budget`, `LabRuntime` protocol harness), `fquarryd` daemon, `fquarry-fa-bridge` module (M1; splits to crate only when > 1 consumer) |
| `main` (11) | `fquarry-cli` | M0 | `fquarry` CLI, `robot-docs`, generated verb/refusal tables (`fquarry-tui` added at M2 as crate #12 or workspace member post-M1) |
| `main` (12) | `fquarry-verify` | M0 | Std-only offline trust root (`fquarry-verify` binary: CAS, transcripts, receipts, `.fab` bundles, `SyncCert`) |
| `main` (tool) | `xtask` | M0 | Not a shipped crate; enforces `check-stack-use`, `check-runtime-ids`, `check-crossings`, `check-lifts`, `check-matdb-parity`, `check-features`, `check-allowlist` |
| `ingest` | `fquarry-geo`, `fquarry-ingest`, `fquarry-projection` | M0/M1 | CRS/vector/raster/network compiler (§6.6), EDGAR/MSHA/USGS/DOT/OSM ingestors, rebuildable `fsqlite` projections |
| `mcp` | `fquarry-mcp` | M1 | `fastmcp-rust =0.14.0` sidecar driven from shared `verbs.toml` via `fquarry-wire` |
| `oracle` | `fquarry-oracles` | M0 | Dev-only differential harnesses (HiGHS, NetworkX, `fnx 0.4.1`, SciPy, PROJ/GDAL/PDAL) |

### 6.4 FrankenSim & `matdb` Expansion Program

**DESIGN — Upstream vs Downstream split (honoring `AGENTS.md:262-265` and `enumeration-ratchet.json`):**

| Lane | What Goes Here | Format & Parity | Licence Tier |
|---|---|---|---|
| **Upstream-eligible feeder** (`data/aggdb/upstream/` → submitted via owner as pack + `AGGREGATES_*.md` guide + compiled `xtask` oracle test; never edited directly in `frankensim/data/matdb`) | 1. **Tranche A1:** TxDOT CRSQC + BRSQC (2026-06-30) rated-source packs (with `agency_catalog_program` axis)<br>2. **Lithology reference cards** (limestone, dolomite, granite, traprock, sandstone/quartzite, natural S&G, manufactured sand, slag, RCA, RAP — strictly open-source method-keyed measurements; never calcite/quartz crystal densities)<br>3. **Tranche A2–A3:** FHWA LTPP extracted-aggregate SG/gradation (`TST_AG01/02/04/05`) & FHWA-RD-97-148 RCA/RAP/slag<br>4. **Comminution cards:** open-access Bond *crushing* (impact) Wi, Bond abrasion index `Ai`, aggregate-lithology JK `A×b`, UCS (`D7012`) & point-load (`D5731`)<br>5. **Oracle tests on existing leaf laws:** D3042 acid-insoluble stoichiometry on existing calcite pack (`100.0894 g/mol`); Whiten breakage-zone triangular reduction oracle against `ClosedGrindingCircuit` | Genuine `frankensim.matdb-manifest.v3` + `matdb-source.v1` TSV; compiled byte-identically by pinned `xtask matdb-pack` (semantics v13) | `T-OPEN` (US Gov / CC-BY-4.0) or `T-FACTS` (`Attributed-Numerical-Facts-Only`, owner/counsel confirmed for state DOTs) |
| **Downstream-only (`data/aggdb/local/`, never upstreamed)** | 1. **ASTM/AASHTO method-precision packs** (copyright-sensitive precision figures; no standard text redistributed)<br>2. **Empirical correlation cards** (`constitutive-v1`: Whiten `K1/K2/K3` & `t10→tn`, Karra/VSMA screen capacity/efficiency, Bond `Ai` liner wear `(Ai+0.22)/11`, Kuz-Ram/Swebrec blast fragmentation, USBM RI 8507 PPV, conveyor ISO 5048, rolling resistance, asphalt `Pba`/VMA, TxDOT Item 3065 `RSSM·MD/RSMD`, `UCS = k·Is50`)<br>3. **Prices, freight tariffs, company/site proprietary LIMS & quarry-specific QC histories** | `constitutive-v1` TSV + sealed `aggdb` index with **full 32-byte BLAKE3 receipt hashes** (fixing `fs-matdb`'s 8-byte prefix truncation, `query.rs:1990-1992`) | `T-FACTS`, `T-PROPRIETARY`, or `T-QUARANTINE` (quarantine packs never export) |

**DESIGN — Test-method-keyed property catalog (zero bare property names; all SI normalized in TSV; every card carries mandatory selector axes + refusal tests):**
- **Gradation & Fines:** `gradation-mass-fraction-passing-astm-c136` (curve on `sieve-opening` [m], monotone non-increasing KAT + FM recomputation KAT), `fines-passing-75um-washed-astm-c117` (C117 ≥ dry-sieve KAT; refuses merge with dry sieve), `fineness-modulus-astm-c136`.
- **Density, SG, Absorption, Voids:** `bulk-specific-gravity-od-astm-c127`, `bulk-specific-gravity-ssd-astm-c127`, `apparent-specific-gravity-astm-c127`, `absorption-mass-fraction-astm-c127` (and `-c128` fine equivalents; exact identity KAT $G_{sb,\text{SSD}} = G_{sb,\text{OD}}(1+A)$ and $G_{sb,\text{OD}} \le G_{sb,\text{SSD}} \le G_{sa}$), `bulk-density-astm-c29` [kg/m³] (`consolidation-procedure` axis: loose ≤ rodded KAT + voids identity with C127).
- **Abrasion, Soundness, Durability:** `la-abrasion-loss-astm-c131` (axes: `grading` A–D, `revolutions=500`; refuses swap with `la-abrasion-loss-astm-c535` 1000-rev), `sulfate-soundness-loss-astm-c88` (axes: `sulfate-salt` ∈ `{na2so4, mgso4}`, `cycles=5`; refuses Na↔Mg swap), `micro-deval-loss-astm-d6928` (and `aashto-t327` / `tex-461-a`; calibration aggregate KAT 19.1% ± 1.6% **FACT[U]**), `acid-insoluble-residue-astm-d3042` (`tex-612-j`; calcite stoichiometry KAT), `polish-value-aashto-t279` / `psv-en-1097-8` / `txdot-sac` (refuses cross-scale conversion), `asr-expansion-astm-c1260` (14-day strain) vs `asr-expansion-astm-c1293` (1-yr strain; refuses deriving C1293 from C1260), `acr-expansion-astm-c586` (carbonate axis).
- **Shape & Cleanliness:** `flat-and-elongated-astm-d4791` (axes: `ratio` ∈ `{2,3,5}`, `basis` ∈ `{mass, count}`; monotonicity 3:1 ≥ 5:1 KAT), `fractured-faces-astm-d5821` (≥2-face ≤ ≥1-face KAT), `sand-equivalent-astm-d2419` ([0,100], refuses equivalence with MBV), `uncompacted-voids-astm-c1252`, `plasticity-index-astm-d4318` (`NP` distinct enum state, never `0`).
- **Comminution & Rock Mechanics:** `bond-crushing-work-index-metric-tonne` / `-short-ton` (`J/kg`; refuses `bond-ball-mill-work-index-*` key), `bond-abrasion-index-ai`, `jk-drop-weight-a`, `jk-drop-weight-b` (`kg/J` via `3600 J/kg per kWh/Mg`), `uniaxial-compressive-strength-astm-d7012` (refuses `compressive-strength-method-unspecified` granite card), `point-load-index-is50-astm-d5731`.
- **Mandatory TxDOT AQMP axes (empirically derived):** `producer_code` (`DDCCCSS`), `material_code` (`012`, `018`, `019`, `051`, `061`, ...), `agency_catalog_program` ∈ `{txdot-aqmp-concrete, txdot-aqmp-bituminous-hma, txdot-aqmp-bituminous-st, txdot-aqmp-bituminous-ms, txdot-aqmp-lightweight}`, `project_testing_flagged` (`*` → `0|1`), `rating_window_years=2`, `sampling_min_per_year=2`, `cote_unit_verified` (`0` until Tex-428-A read → refuses numeric CoTE use in calculations until verified!).

**DESIGN — Encoding ASTM precision (repeatability $s_r$, reproducibility $s_R$, $d2s$) without breaking the compiler:**
- Because `xtask/src/matdb_pack.rs:2131-2163,2985` admits only `unstated | absolute <n> <unit> <conf> 1 | relative <n> <unit> <conf> 1` with `conf ∈ (0,1)`, **never** stuff $s_r$, $s_R$, or $d2s$ into a claim's `uncertainty` record!
- Instead, author a dedicated **method-precision pack** per standard+edition (e.g. `astm-c131-precision`) using standard `matdb-source.v1` scalar claims: `precision-repeatability-1s`, `precision-reproducibility-1s`, `precision-repeatability-cv`, `precision-reproducibility-cv`, `precision-d2s-repeatability`, `precision-d2s-reproducibility`, keyed by selector axes `edition`, `statistic_basis`, `level_range_lower/upper`, with `uncertainty unstated` on the precision constants themselves.
- Every primary test-result claim retains its true `uncertainty` (`unstated` unless the lab reported one). In the gym, `fquarry-materials::lab_model` composes true bench property + lab bias $\mathcal{N}(0, s_R^2 - s_r^2)$ + repeat error $\mathcal{N}(0, s_r^2)$ to emit a typed `SimulatedObservation`, and `spec_check` returns **three-valued** `Pass | Fail | Indeterminate` whenever $|x - \text{limit}| < 1.96 s_R$. File upstream ask `UA-FSIM-1` for a native `method-precision-v1` profile and `AggregateTestContext` (modelled on `HardnessTestContext`, `fs-matdb/src/lib.rs:621-635`).

```tsv
# Example 1: TxDOT Tranche A1 pack — genuine frankensim.matdb-manifest.v3 + properties.tsv (DESIGN)
# Disambiguates producer 0713409 / mat 018 across CRSQC (RSLA 31, RSSM 18) vs BRSQC (RSLA 32, RSSHM 26, RSSST 22)
frankensim.matdb-manifest.v3
pack_id	txdot-aqmp-2026-06-30-0713409-018
redistribution	permitted	Selected attributed numerical facts only; no TxDOT PDF layout redistributed
citation	TxDOT AQMP CRSQC (sha256:79906cfa...) & BRSQC (sha256:67a9735a...), 2026-06-30, producer 0713409, mat 018
license	Attributed-Numerical-Facts-Only-No-Source-Document-License
source	txdot-rows	properties.tsv	material-tsv-v1
property	rsla	la-abrasion-loss-tex-410-a	dimensional
property	rssm	magnesium-sulfate-soundness-loss-tex-411-a	dimensional
axis	agency_catalog_program	agency-catalog-program	dimensional   # 1=CRSQC, 2=BRSQC-HMA, 3=BRSQC-ST
axis	rating_window_years	rating-window-years	dimensional

# Example 2: Downstream ASTM precision pack (properties.tsv excerpt — zero standard text redistributed)
frankensim.matdb-source.v1
observation	c131-prec	ASTM C131 single-operator & multilab CV precision parameters	ASTM C131 precision statement (FACT[U] secondary copy; verify licensed edition)	Method precision only, not specimen uncertainty
scalar	c131-sr-cv	c131-prec	precision-repeatability-cv	0.020	1	constant
scalar	c131-sR-cv	c131-prec	precision-reproducibility-cv	0.045	1	constant
uncertainty	c131-sr-cv	unstated	-	-	-	-
uncertainty	c131-sR-cv	unstated	-	-	-	-
```

```rust
// fquarry-plant::grizzly — original Whiten crusher solver (DESIGN; borrows circuit.rs:257 escape stability)
pub struct WhitenCrusherSolution {
    pub bypass_tph: Vec<f64>,       // (I - C) * f  [explicit pre-breakage bypass; omitted by ClosedGrindingCircuit]
    pub breakage_feed_tph: Vec<f64>,// x' = C*f + diag(C)*B*x' solved triangularly via escape = C_i*fragmented_i + (1-C_i)
    pub product_tph: Vec<f64>,      // bypass + (I - C) * B * x'; closes mass to <= 1e-12 rel; zero-Cf returns pure bypass
    pub trapped_refusal: Option<SizeClassId>, // fires when C_i == 1.0 && fragmented_i == 0.0 && numerator > 0.0
}
```

**DESIGN — `matdb` & FrankenSim drift/honesty gates:**
- `GATE-FSIM-PIN`: single `frankensim` git rev in `franken-stack.lock`.
- `GATE-FSIM-DRIFT` (quarterly, `xtask substrate-probe` ported from `b1_substrate_and_txdot_probe.py`): checks (a) blob SHA-256 of every lifted file, (b) `MATDB_PACK_COMPILER_SEMANTICS_VERSION` (`13`) and manifest versions (`v1..v9`), (c) live re-checks of key assumptions (0 aggregate test methods upstream, `Validated` admission still unimplemented, maturity table).
- `GATE-MATDB-PARITY`: every upstream-eligible `aggdb` TSV pack compiles cleanly under pinned `xtask matdb-pack` (subprocess) and yields byte-identical claim IDs/values under `fquarry-materials`'s reader.
- `GATE-MATDB-NO-PROMOTE`: hard refusal (`FQUARRY-REF-210`) if any claim depending on a FrankenSim `matdb` answer or correlation card emits colour above `Estimated` (until upstream ships anchored-source receipts AND FA records external L4 V&V).
- `GATE-MATDB-FALSE-FRIEND`: CI lint refusing known false-friend keys (`surface_soundness`, acoustic `peak_particle_velocity`, `fs-lattice`, cyclone-as-screen, ball-mill-Wi-as-crushing, crystal-density-as-rock-SG).

### 6.5 Naming Decision (`fquarry-`)

- **Prefix:** **`fquarry-`** (crates `fquarry-wire`, `fquarry-core`, ..., `fquarry-verify`).
- **Binaries:** `fquarry` (CLI), `fquarryd` (daemon), `fquarry-mcp` (MCP island), `fquarry-tui` (TUI), `fquarry-verify` (offline verifier), `fquarry-sealer` (separate OS-user gym sealer).
- **Identifiers:** Refusal codes `FQUARRY-REF-nnn`; env vars `FQUARRY_*`; binary format magic `FQRY`; stack-lock rows `FQ-*-00`.
- **Rationale:** All 11 `fquarry*` names returned HTTP 404 on crates.io (2026-11-28) and have zero local workspace collisions. Eliminates `fa*` shell/env/glob overlap with `franken_accounting`'s `fa`/`fad` subprocesses, avoids `fag*` public slur optics, and avoids `fs*` crowding (`fstone`). Note: sand-and-gravel pits are first-class `SiteKind::Pit` entities inside `fquarry`; if the owner overrules to `faggr-` (also 404, non-slur, still shares `fa*`), register `RISK-NAME-1` per mining §28.1.

### 6.6 Geospatial Minimum (`fquarry-geo` in `ingest`, Compiled-Artifact Boundary)

The Franken suite has **zero** geospatial crates (**FACT**; `fmine-crs` has WGS84 UTM + 7-param Helmert + local mine-grid hull only, no Albers/LCC/rasters/polygons; `fsci-spatial` KDTree is Euclidean-only with no haversine; `fdgr` has zero volumetrics). Copy `franken_forestry`'s proven compiled-geo boundary (`INV-LB-5/6`, `ADR-DATA-07`): **no `main`-closure kernel ever parses a GIS file or holds raw CRS coordinates.** `fquarry-geo` lives strictly in `ingest/` and emits sealed, CRS-free `FMT-GEO-1` artifacts (compiled `SiteGeometry`, truck-gate snaps, CSR haul graphs with `CostPerTonMicros(i64)` / `Minutes(u32)` / `Meters(u32)` / bridge-limit tags, and surveyed/3DEP stockpile volume enclosures) into `exchange/`.

| Capability | Build In `fquarry-geo` (M0 Oracle → M1 Native) | Explicitly Refuse (`FQUARRY-REF-13x`) |
|---|---|---|
| **CRS subset** | Lift `fmine-crs` (WGS84 UTM 10N–19N, 7-param Helmert, local quarry-grid hull guard) + add CONUS Albers Equal Area (`EPSG:5070`, primary U.S. area/catchment CRS), `EPSG:4326`/`4269` (WGS84/NAD83 geodetic + exact Vincenty/haversine helper), LCC 2SP & Transverse Mercator (State Plane zones). Parity against PROJ oracle ≤ 1 mm forward, ≤ 1 µm round-trip (`GATE-GEO-02`) | `NAD27`/NADCON grid shifts, vertical-datum transformations (`NAVD88↔NGVD29`), arbitrary PROJ strings, unregistered EPSG codes, combining mixed CRSs |
| **Points & Polygons** | Lift Shewchuk exact predicates `orient2d`/`orient3d`/`incircle` from `frankensim/crates/fs-ivl/src/{expansion,predicates}.rs`; 2D polygons with holes (OSM quarry outlines, county parcels, permit setbacks, buffer zones); point-in-polygon, exact planar area in `EPSG:5070` (`cm²`), polygon-boundary × road intersection for truck gates; WKB/WKT, GeoJSON, Shapefile, GeoPackage (via `fsqlite` in `ingest`) | Silent auto-repair of self-intersecting rings, geodesic buffering, 3D solid CSG topology, native Esri FileGDB (oracle lane only) |
| **Road / Rail / Water Network Graphs** | Build typed CSR multigraph (`fquarry-market::net` / compiled by `fquarry-geo`) from OSM roads + NBI posted-bridge weight caps + NTAD/NARN rail spurs + USACE docks/waterways; snap quarry truck gates with declared tolerance; directed multi-source Dijkstra with FOB super-source + lifted `network_simplex_int` for MCF | Silent weight/capacity defaulting (`fnx` trap!), straight-line distance circles as delivered cost (`G-HAUL-1`), road-alignment CAD design, full VRP routing in M0 |
| **Rasters & Lidar-Derived Products** | **M0:** Oracle lane (GDAL/PDAL external subprocess, tagged `Transferred`) produces 3DEP DEM tiles, NAIP/Sentinel-2 quarry-footprint change masks, and gridded stockpile DSMs. **M1:** GeoTIFF/COG reader (nearest + area-weighted resampling), 2D TIN differencing (`fsci-spatial::Delaunay` + lifted `fmine-geom::volcert` outward-rounded enclosure), streaming LAS 1.4 reader (lifting/raising `fmine-io/src/las.rs`'s 2M cap) | Raw drone photogrammetry / SfM / bundle adjustment (external inputs only), in-graph LAZ/LASzip decoding at M0–M1 (oracle PDAL converts LAZ → LAS/COG), writing GeoTIFF at M0, interpolating categorical rasters (NLCD) |

```rust
// fquarry-geo (ingest/ closure ONLY) -> FMT-GEO-1 compiled artifact promoted through exchange/
pub enum CrsCode { Epsg4326, Epsg4269, Epsg5070, UtmWgs84(u8, Hemisphere), UtmNad83(u8, Hemisphere), StatePlane(u32) }
pub struct CompiledGeoArtifact {                  // crosses exchange/ into main/; ZERO raw coordinates in main kernels
    pub artifact_hash: Blake3Digest,
    pub manifest_crs: CrsCode,                    // provenance only; main kernels never project
    pub producer: GeoProducer,                    // OracleLane { tool_digests } | NativeFquarryGeo { gate_receipt }
    pub sites: Vec<CompiledSiteFootprint>,        // area_cm2: u64 (EPSG:5070), snapped gate_node_ids, link_grade A..E
    pub haul_graph: HaulGraphCsr,                 // typed edges: CostPerTonMicros(i64), Minutes(u32), max_gvw_lb: Option<u32>
    pub surveys: Vec<CompiledStockpileVolume>,    // outward-rounded [vol_m3_lo, vol_m3_hi], ScaleState (fdgr pattern)
}
```

### 6.7 Bets, Gates, Kill Criteria (Arithmetic Up Front), and OPEN Items

| ID | Type | Statement / Threshold & Arithmetic | Milestone / Owner |
|---|---|---|---|
| **GATE-LIC-01** | Gate / `KILL-LIC-1` | Written owner waiver / counsel review of `asupersync/LICENSE:18-39` (`RISK-17`) covering gym evaluation of OpenAI/Anthropic agents + state-DOT `matdb` licence posture + `frankenscipy` `MIT`-vs-rider metadata discrepancy. **Kill:** if barred with no waiver, restrict gym to non-restricted models or trigger owner review of `H-B1-E` harness split. | Pre-M0 / Owner + Counsel |
| **INT-AS-001** | Gate / `KILL-AS-1` | Single `asupersync =0.7.0` ID in `main` per target (macOS arm64 + Linux x86_64); `xtask check-stack-use` finds live `asupersync::Cx` in `fquarry-runtime`; `lab_protocol_determinism` passes `assert_deterministic_for_seeds` for $N = 1,000$ seeds ($0/1000$ failures ⇒ upper 95% one-sided failure rate $< 3/1000 = 0.3\%$). **Kill:** if failing after 2 weeks at M0, engage `Fallback A-F` (std daemon) with debt bead. | M0 WP-02 |
| **INT-NUM-001** (`H-RAYON`) | Gate | Run `fsci-{stats,interpolate,opt}` (and M1 `fsci-spatial`) at `RAYON_NUM_THREADS ∈ {1, 4, 16}` across 50 golden fixtures: require 50/50 bit-identical BLAKE3 digests (else pin `RAYON_NUM_THREADS=1` in scoring lanes). Differential vs HiGHS/SciPy: LP relative dual gap ≤ $10^{-7}$ up to 500 vars (`H-LP-SCALE`); lifted `fmine-lp` PDLP ≤ $10^{-6}$ on larger sparse LPs. | M0 / M1 |
| **INT-MATDB-001** | Gate | All Tranche A0 (~25 method cards) + Tranche A1 (204 CRSQC + 127 BRSQC rows, separated by `agency_catalog_program`) compile under pinned `frankensim @ 1db0c11699` `xtask matdb-pack` with 0 errors, 100% double-transcription match, and 100% pass on refusal/identity/false-friend KATs. | M0 |
| **INT-FA-001** | Gate | 18-case FA conformance suite (`FA-ACC-AGG-01..18` incl. 128-row accept, 129-row refuse, extra-dim feed refuse, `PostEntry` dim round-trip, reviewer=uploader refuse, zero `fa*` crate in lock) passes against pinned `fa`/`fad` digest. **Fallback:** signed outbox + local BLAKE3 trial-balance verifier if FA remains RED. | M1 |
| **GATE-GEO-01..03** | Gate / `KILL-GEO-1` | CRS parity vs PROJ on $10^4$ CONUS points: ≤ 1 mm forward, ≤ 1 µm round-trip; polygon area parity vs oracle ≤ $10^{-6}$ rel; synthetic conical pile TIN volume error ≤ 0.5% at 0.1 m spacing (`H-VOL`). **Kill:** if not passed by Month 9, freeze `fquarry-geo` and stay on oracle-lane compiled artifacts. | M1 (Month 9) |
| **BET-1** (`H-FSQL-NEXT`) | Bet | `fsqlite` publishes `0.6.0` on `asupersync ^0.7` before M1, collapsing `ingest`'s runtime split. **Falsifier:** `crates.io:fsqlite` still requires `^0.6.2` at M1 kickoff → keep `ingest` closure indefinitely. | M1 |
| **BET-2** | Bet | Upstream FrankenSim accepts Tranche A1 TxDOT card data + D3042/Whiten oracle tests within 1 minor release cycle without breaching `enumeration-ratchet.json`. **Falsifier:** rejected or stalled > 90 days → keep `aggdb` local (`H-B1-C` fallback) while maintaining TSV parity. | M1 |

**OPEN items (all fail-closed):**
- **`OPEN-B1-1` (`RISK-17` rider for third-party frontier agents):** Fail-closed default: gym runs owner-authorized / non-restricted models only until `GATE-LIC-01` written clearance.
- **`OPEN-B1-2` (TxDOT `CoTE` unit in CRSQC):** Fail-closed default: `cote_unit_verified = 0`; any numeric thermal calculation using CRSQC `CoTE` refuses (`FQUARRY-REF-204`) until Tex-428-A confirms `×10⁻⁶/°F` vs `/°C`.
- **`OPEN-B1-3` (State-DOT / ASTM precision licence boundaries for upstreaming):** Fail-closed default: ASTM precision packs stay `T-FACTS` downstream-only (zero standard text); TxDOT packs stay in `T-QUARANTINE` for upstream export until counsel signs off on `Attributed-Numerical-Facts-Only`.
- **`OPEN-B1-4` (Owner ratification of `fquarry-` prefix vs `faggr-`):** Fail-closed default: `fquarry-` (all crates/binaries 404 on crates.io, zero collisions).
- **`OPEN-B1-5` (`fquarry` internal `Money` scale vs `fa-money`):** Fail-closed default: `i128` at unit's registered FA scale (`2` for USD, verified in `INT-FA-001` spike); zero floats in money paths.

---

## 7. Flagship Check & Falsifier (b) Re-Check

| Flagship | How B1's Architecture Serves It |
|---|---|
| **FA-1 (Metro-fringe limestone quarry)** | `main` (`0.7.0`, ≤12 crates) runs `fquarry-plant` (original Whiten crusher + `fmine-lp` PDLP Slate), `fquarry-tally` (generalized WLS + scale tickets), `fquarry-market` (CSR haulshed + lifted `network_simplex_int`), `fquarry-materials` (TxDOT limestone `018` + ASTM precision-aware spec checks), `fquarry-geo` TIN survey volumes (M0 oracle → M1 native), and `fquarry-fa-bridge` subprocess accounting. |
| **FA-2 (Regional network + rail yard)** | Owned CSR multimodal road+rail graph (`fquarry-market::net`) with `franken_railroads`-shaped `TariffItem`/`DemurrageRule`; lifted overflow-safe `network_simplex_int` solves multi-quarry-to-yard-to-metro MCF bit-identically; `fquarry-fa-bridge` computes intersegment transfer eliminations locally since FA's `consolidate` posts nothing. |
| **FA-3 (Seasonal S&G wash plant)** | `aggdb` carries natural S&G (`012`/`062`) lithology-fraction cards, C117 washed fines, D2419 SE, C1260/C1293 ASR, and `constitutive-v1` settling/wash cards; `fquarry-geo` handles pit DEM/pond volumes and parcel footprints in `EPSG:5070`. |
| **FA-4 (Multi-region aggregates company)** | `asupersync` `CompanyRegion` tree supervises multi-site replicates + `AgentSessionRegion` budgets + `FinanceBridgeRegion` (`fa`/`fad` subprocess with 16-task close order, §613 end-use depletion, ARO, PPA subledgers); `fquarry-mcp` island + `fquarry-tui` expose unified `verbs.toml` surface. |
| **FA-5 (Metro market twin from public data)** | `ingest` closure runs EDGAR/MSHA/USGS/OSM/TxDOT parsers, `fquarry-geo` snaps truck gates + NBI bridges + NARN rail spurs + 3DEP/Sentinel-2 pit masks, and promotes CRS-free compiled networks + `fsqlite` R-tree/FTS5 projections through `exchange/`. |

**Falsifier (b) re-check for B1's domain (PU-5/PU-6):** *Does any decisive substrate/materials/geospatial quantity lack BOTH a published quantitative model AND free calibration/validation data?*
- **Does NOT fire overall**, but reveals **two real free-data gaps** that must be marked explicitly rather than papered over:
  1. **Published & free:** TxDOT CRSQC + BRSQC (331 real rated rows across lithologies, live 2026-06-30), FHWA LTPP extracted aggregate SG/gradation, FHWA-RD-97-148 RCA/RAP/slag, USBM RI 8507 PPV, open-access Bond/JK/Austin papers, USGS 3DEP / NAIP / Sentinel-2 / OSM / NBI / NTAD / NARN, and published Whiten/Karra/Bond/Kuz-Ram/Swebrec/Shewchuk/Snyder math.
  2. **Lacks free primary data (carry as `Estimated` / `OPEN`):** (a) **Current-edition ASTM/AASHTO precision tables** ($s_r$, $s_R$, $d2s$) and **VSMA/CEMA screen/conveyor factor tables** are copyrighted/paywalled (only older secondary copies are public, **FACT[U]**); (b) **OEM crusher-specific Whiten parameters ($K_1, K_2, K_3$ vs CSS/liner wear)** for commercial aggregate cone/jaw/HSI crushers have published model forms but **no free public OEM calibration catalog** (must be elicited/fitted from open papers or synthetic/partner data, tagged `ModelledUncalibrated` until site-fitted).

---

## 8. Plan-Ready Summary

- **Prefix & binaries:** `fquarry-` crates; binaries `fquarry`, `fquarryd`, `fquarry-mcp`, `fquarry-tui`, `fquarry-verify`, `fquarry-sealer`; refusals `FQUARRY-REF-nnn`; env `FQUARRY_*`; magic `FQRY`.
- **Closure topology (4 workspaces + 2 subprocesses):**
  - `main/` (`nightly-2026-08-31`, 0 `#![feature]` in `fquarry-*`, `asupersync =0.7.0` single ID): 12 crates through M1 (`fquarry-wire`, `fquarry-core`, `fquarry-claim`, `fquarry-materials`, `fquarry-ledger`, `fquarry-plant`, `fquarry-tally`, `fquarry-market`, `fquarry-gym`, `fquarry-runtime`, `fquarry-cli`, `fquarry-verify`) + `xtask`.
  - `ingest/` (`fquarry-geo`, `fquarry-ingest`, `fquarry-projection`; `fsqlite =0.5.1` isolated until `H-FSQL-NEXT`).
  - `mcp/` (`nightly-2026-08-25`, `fquarry-mcp` on `fastmcp-rust =0.14.0`).
  - `oracle/` (dev-only `fquarry-oracles`: `fnx 0.4.1`, HiGHS, NetworkX, SciPy, PROJ/GDAL/PDAL).
  - Out-of-process workers: `fa`/`fad` (`455fd0fd` digest-pinned, `fquarry-fa-bridge`) and `frankensim @ 1db0c11699` `xtask matdb-pack` (CI parity only).
- **Posture highlights:** Consume `asupersync =0.7.0` (`slim-runtime-profile` + `process` from tag `v0.7.0`), `franken-{kernel,evidence,decision} =0.7.0`, `fsci-{stats,interpolate,opt} =0.5.1` (`fsci-spatial` M1), `ftui =0.11.1` (M2). Lift `fnx/network_simplex_int.rs @ 16d42659c`, `fmine-lp`, `fmine-crs`, `fmine-recon` (generalized), `fmine-flow`, `fmine-geom::volcert`, `fs-{rand,blake3,det,evidence/color,ivl/predicates} @ 1db0c11699`. Never link `frankensim` or `franken_accounting` crates.
- **Core types & seams:** `fquarry-wire` (`FMT-ENV-1`, `FMT-GEO-1`, `FMT-CORPUS-1`, `FMT-FAINTENT-1`, `NoClaimFlags` ZST with 5 always-false flags); `TonUnit`, `TonDenominator`, `FreightBasis`, `Money(i128)`; `AggDbReceipt` (32-byte BLAKE3); `SpecCheckVerdict {Pass, Fail, Indeterminate}`; `WhitenCrusherSolver` (own solver with $(I-C)f$ bypass + `circuit.rs:257` `escape`); `CrsCode` confined to `fquarry-geo`.
- **Verbs (substrate/materials/geo slice):** `fquarry doctor`, `fquarry stack verify`, `fquarry matdb pack|query|check-parity`, `fquarry geo compile`, `fquarry exchange promote`, `fquarry book sync|verify`.
- **Registries:** `franken-stack.lock`, `registries/scope.toml`, `registries/lifts.toml`, `registries/verbs.toml`, `registries/refusals.toml`, `registries/measurands.toml`, `registries/qualifications.toml`, `registries/crs.toml`, `deny.toml`.
- **`matdb` expansion:** Local sealed `data/aggdb/` in genuine `matdb-manifest.v3` + `constitutive-v1` TSV; upstream feeder = Tranche A1 TxDOT CRSQC+BRSQC (with mandatory `agency_catalog_program` axis) + lithology/LTPP/Bond-crushing cards + D3042/Whiten-algebraic oracle tests; downstream-only = ASTM precision packs, correlations, prices.
- **Gates & kill criteria:**
  - `GATE-LIC-01` / `KILL-LIC-1` (Pre-M0 `RISK-17` OpenAI/Anthropic rider waiver before third-party gym agents).
  - `INT-AS-001` / `GATE-STACK-USE-01` (`1` runtime ID/closure/target, live `asupersync::Cx` call site, `LabRuntime` $N=1,000$ seeds deterministic; `KILL-AS-1` → std daemon `Fallback A-F`).
  - `INT-NUM-001` (`H-RAYON` 1/4/16-thread digest match; LP ≤ $10^{-7}$ vs HiGHS).
  - `INT-MATDB-001` + `GATE-FSIM-DRIFT` + `GATE-MATDB-NO-PROMOTE` + `GATE-MATDB-FALSE-FRIEND`.
  - `INT-FA-001` (18-case FA bridge conformance; fallback signed outbox).
  - `GATE-GEO-01..03` / `KILL-GEO-1` (PROJ ≤ 1 mm, area ≤ $10^{-6}$, TIN ≤ 0.5%; Month 9 kill → oracle lane).
- **OPEN (fail-closed):** `OPEN-B1-1` (`RISK-17` gym waiver → non-restricted models only); `OPEN-B1-2` (TxDOT CoTE unit → refuse numeric use); `OPEN-B1-3` (DOT/ASTM upstream licence → quarantine export); `OPEN-B1-4` (owner `fquarry-` ratification → default `fquarry-`); `OPEN-B1-5` (`Money` scale → FA unit scale).
