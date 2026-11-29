# R3 — FrankenSim and its materials database (matdb): what FrankenAggregates can consume, and an aggregates matdb expansion program

**Survey date:** 2026-11-28.
**Pins read:** `frankensim` HEAD `1db0c116997d5a8fcbd06483c1ecb48b9de44578` (2026-11-28 11:46 -0500); `franken_mining` HEAD `f3134cb295a874e7118b36f50a57fecc2605e91e`. `franken_forestry` and `franken_chemistry` are not git repos: cited as "working tree 2026-11-28".
**Method:** read-only. Repo facts come from `git ls-tree`/`git rev-parse` against the pinned commits, or from files whose paths `git status` shows as unmodified relative to HEAD (`data/matdb`, `xtask`, `crates/fs-matdb*`, `crates/fs-material/src/comminution*`, `capability-maturity.json` and `AGENTS.md` were all clean; the only dirty file in the paths I read was `crates/fs-material/src/thermochemical_gas/nonideal/flash/enthalpy.rs`, which this report does not rely on). No builds, tests or cargo were run. Nothing outside this file was written, except a scratch copy of one downloaded public PDF (TxDOT catalogue) under the session scratchpad.
**Starting point:** `/Users/jemanuel/projects/franken_forestry/planning/research/R3_frankensim_and_materials_database.md` (written at frankensim `fa79f7eb05`). I re-checked every number reused from it at `1db0c11699`; the differences are flagged.

**Labels.** FACT = verified this session against the anchor given. FACT[U] = cited but not verified against the primary source (usually a paywalled ASTM/AASHTO standard, or my own domain knowledge). DESIGN = a proposal for FrankenAggregates (FA). HYPOTHESIS = testable; the test is named. TARGET = a goal number. OPEN = undecided or unknown. Anchors use `path:line @ commit`; `fs@1db0c116` abbreviates `frankensim @ 1db0c11699`, `fm@f3134cb2` abbreviates `franken_mining @ f3134cb2`. `DR1:n`/`DR2:n` are lines of the owner's two deep-research files.

---

## 0. Executive summary (decision-relevant findings)

1. **FACT — matdb is real, large and strict, but it contains no aggregates engineering data at all.** `data/matdb/seed-v1/` holds 923 tracked entries at HEAD: 873 pack directories (each with a `manifest.tsv`), 49 Markdown guides and one TSV (`instrument-axis-convention.tsv`) (`git ls-tree` @ fs@1db0c116). The 873 packs carry 6,397 claims (5,611 scalar, 746 curve, 37 sample, 3 surface2d) and 2,735 observations. A grep over every `data/matdb` file finds **zero** occurrences of ASTM C131/C535/C88/C127/C128/C136/C117/C29/C1260/C1293/C1252, D4791/D2419/D6928/D3042/D5821, AASHTO T96/T327, "Los Angeles", "Micro-Deval", "sand equivalent" or "flat and elongated"; the only "soundness" is a particleboard's *surface soundness* in MPa (a false friend). The plan's own priority table lists "Asphalt/bitumen, sand, gravel, clay/soil, granite and limestone" as "No dedicated bulk bundles", priority B–C, effort high (`docs/MATERIAL_DATA_EXPANSION_PLAN.md:316` @ fs@1db0c116).

2. **FACT — what exists for aggregate-adjacent geomaterials is a thin set of mineral and specimen references, each fenced against exactly the misuse FA would be tempted into.** One rock (Jining biotite granite: density 2600 kg/m³, P-wave speed 3054.85 m/s, method-unspecified E 21.73 GPa, ν 0.24, method-unspecified compressive strength 156.27 MPa); calcite and quartz optical-crystal references (density, cp, directional k); dolomite and kaolinite mineral densities and Mohs ranges; NBS/USGS thermochemistry for calcite, dolomite, gypsum, anhydrite, portlandite and quartz; CFAST model-input concrete and brick thermal rows; one NIST concrete cylinder (Mixture IV, made with coarse **limestone** aggregate at 854 kg/m³); a Moreno-Maroto lightweight-aggregate concrete; Quikrete 5000 and CTS Cement All datasheets. Their observation rows state the fences explicitly, for example "No limestone, marble, cement, aggregate porosity or crystal failure law is inferred" (calcite) and "it does not identify a dolostone, limestone aggregate, mixed gangue or a calcined dolime product" (dolomite).

3. **FACT — every matdb answer is Estimated; the path to Validated does not exist yet.** `material_answer` always attaches a model card (`crates/fs-matdb/src/query.rs:1971-1993` @ fs@1db0c116). `color_of` returns Estimated for any carded model and says "A future typed anchored-source receipt is the admission path for `Validated`" (`crates/fs-evidence/src/color.rs:728-735`). An `Unstated` uncertainty maps to a numerical NoClaim (`query.rs:1478-1486`), so its dispersion is infinite. FA must never present a FrankenSim material value as validated.

4. **FACT — uncertainty is almost always a marked absence.** Of 6,397 uncertainty rows, 6,218 (97.2 %) are `unstated`, 172 `absolute`, 5 `relative` and 2 `bounded` (counted). The compiler admits only `unstated | absolute <n> <unit> <confidence> 1 | relative <n> <unit> <confidence> 1`, with confidence strictly in (0,1) (`xtask/src/matdb_pack.rs:2131-2163, 2985`). There is **no grammar for ASTM precision statements**: no repeatability or reproducibility standard deviation, no d2s limit, no inter-laboratory population. This is the main schema gap for aggregates (§5.5).

5. **FACT — test conditions are encoded as prose plus integer "selector" axes, not as a typed test protocol.** The granite pack requires the caller to assert `source_test_method_known=0`, `source_specimens_matched=0`, `source_test_temperature_known=0` and `source_moisture_content_known=0` (`data/matdb/seed-v1/granite-jining-chen-yin-2024/properties.tsv:6-48`). Its test refuses any query that flips one of them (`xtask/tests/material_catalog_expansion/solders_minerals.rs:491-545`). 3,854 of 6,397 claims carry at least one `*known*=[0,0]` axis (counted). The only typed test protocol in the runtime is hardness: "A hardness query must name the complete test, not only its scale" (`crates/fs-matdb/src/lib.rs:143`; `hardness.rs:1-60`). **DESIGN:** aggregate tests should use method-keyed property names plus method and grading selector axes now, and ask upstream for a typed aggregate-test context later (§5.1, §7.4).

6. **FACT — licences are free text and the gate only checks that they are non-empty.** The compiler requires `redistribution<TAB>permitted<TAB><terms>` and non-empty `citation` and `license` records (`matdb_pack.rs:1221-1330`). The store refuses only empty licence or redistribution strings (`crates/fs-matdb-store/src/lib.rs:1007-1060`). Licence tally: 461 `Attributed-Numerical-Facts-Only-No-Source-Document-License`, 110 `Work-of-the-US-Government-Public-Use-Permitted`, 103 `Published-Scientific-Facts-Attribution-Retained`, 55 NIST, 46 `CC-BY-4.0` plus 13 spelled differently, and others. **DESIGN:** FA needs its own licence allowlist gate, as franken_chemistry plans with its four tiers (§7).

7. **FACT — the comminution stack is the strongest directly useful physics, but it is a grinding stack, not a crushing-and-screening stack.** `fs-material::comminution` (14,575 lines including tests) provides:
   - a Bond ball-mill card that refuses P80 < 70 µm (`crates/fs-material/src/comminution.rs:11,68,199`);
   - JK drop-weight t10 = A(1−e^(−b·Ecs)) with its inversion (`comminution/drop_weight.rs:202-264`);
   - experimentally fitted Austin selection and breakage laws (`comminution/austin.rs:350`);
   - a constant-rate population balance solved by uniformization with a stated Poisson-tail bound (`comminution/kinetics.rs:1-23`);
   - grind-to-target inversion (`comminution/kinetics/target.rs:170`);
   - continuous perfectly mixed mills, triangular closed-circuit solves with recycle and purge (`comminution/circuit.rs:1-20`), and Bond power at the solved state.

   There is **no crusher model, no screen model, no crushing work index, no Bond abrasion index, and no t10→tn family** (grep). The only classifier law is a hydrocyclone Rosin–Rammler partition with water bypass (`crates/fs-material/src/separation.rs:1-27`).

8. **HYPOTHESIS — Whiten's crusher model fits the existing triangular circuit solver unchanged.** Write the crusher's internal flow as x' = C·f + diag(C)·B·x' and its product as p = (I−C)(f + B·x'). This is the `ClosedGrindingCircuit` form x = f + s·diag(r)·B·x with s = 1, r = C and feed C·f. **Test:** a 3-class fixture compared against a direct dense (I−BC)⁻¹ inversion, plus mass closure. If it holds, a crusher needs only a new classification-function card and a breakage card, which is closer to the upstream "card data + adapter" menu than a new solver.

9. **FACT — the other aggregates physics is absent, or present only as false friends.**
   - No granular/DEM/angle-of-repose/stockpile/segregation code. The `fs-contact` multicontact is certified rigid-body contact, not bulk granular flow.
   - No slope stability: the only pressure-sensitive plasticity is Deshpande–Fleck, which "is not an asymmetric soil cap" (`crates/fs-material/src/plastic/porous.rs:13`).
   - No blast vibration: "peak particle velocity" in `fs-aeroac` is acoustic.
   - No conveyor energy ("conveyor" appears only in kitchen code); no haul-road rolling resistance (`fs-tribo` rolling loss is contact-patch rolling of spheres).
   - No settling, thickener or washing (`crates/fs-material/src/slurry.rs:3-7`).
   - No groundwater or wells. The 1D wet-liquid transport is "not … a Richards solver" in its instantaneous branch (`porous/wet/liquid.rs:10-11`); `fs-porous` is 1D, food-motivated, with HACCP no-claims (`crates/fs-porous/CONTRACT.md:214-230`).
   - No aggregate–binder interaction.

   **DESIGN:** FA builds these as its own correlation cards (§6).

10. **FACT — maturity is honest and low.** `capability-maturity.json` registers 27 capabilities: 17 at L2 and 10 at L1, nothing at L3 or above. "Nothing here is L4 or L5, because the external V&V corpus … do[es] not exist yet" (`capability-maturity.json:4`). Neither matdb nor comminution is registered as a capability. L4 is "the first level at which the word 'validated' may appear in user-facing prose" (`docs/MATURITY_LEVELS.md:74`).

11. **FACT — upstream acceptance is narrow until the Component contract freezes.** Per `AGENTS.md:262` @ fs@1db0c116, the accepted work is "compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws". The contract is still "v0" (`crates/fs-ports/CONTRACT.md:99`). `enumeration-ratchet.json` caps `fs-material.errors` at 303, `traits` at 62 and `with_fns` at 424; a new crusher module with its own `*Error` type would breach the ratchet. **DESIGN:** FA's first upstream contributions are aggregate card data plus oracle tests, routed through the owner (§7.3).

12. **FACT — the mining precedent is "lift-only, own sealed corpus", and the MINING_* data was landed *inside* FrankenSim by FrankenSim work, not pushed by franken_mining.**
    - franken_mining pins frankensim at `20463525d9` with posture `lift`, fallback "KILL-3: Permanent lift-only…" (`franken_mining/franken-stack.lock:22-29` @ fm@f3134cb2).
    - Its plan says "FrankenMining emits compatible bundles and never edits frankensim's corpus" (`COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1974`).
    - The Bond pack, resolver, guide and test arrived in frankensim commit `197a837fca` (2026-11-03), authored in the frankensim repository.
    - The whole `comminution` module did not exist at the mining pin (`git cat-file -e 20463525d:crates/fs-material/src/comminution.rs` fails; first added `6454d962fe` 2026-11-02).

13. **FACT — "format-compatible" in franken_mining is a name, not a format.** `fmine-materials` writes **JSON** whose `"schema"` field is the string `frankensim.matdb-manifest.v1` (`crates/fmine-materials/src/corpus.rs:21, 229-240` @ fm@f3134cb2). Upstream v1 is a **tab-separated** manifest whose first line must be exactly that header (`xtask/src/matdb_pack.rs:108`). **HYPOTHESIS:** the JSON would be refused by `xtask matdb-pack` as an unknown manifest header. **Test:** feed one exported corpus to the pinned compiler in a sandbox. FA should copy chemistry's posture instead: emit real TSV and check byte parity through the pinned compiler.

14. **FACT — drift is fast and has already falsified sibling facts.** HEAD is 10,907 commits after the mining pin (`git rev-list --count 20463525d..1db0c11699`). 4 of mining's 14 lifted sources have changed since the pin: `fs-math/src/det.rs` and `fs-sparse/src/{lib,direct,precond}.rs`. The mining plan's facts "no rock, ore, soil or tailings bundles" (`…FRANKENMINING.md:1910`) and "fs-lbm (no Bingham/Herschel–Bulkley)" (`:1942`) are now false:
    - granite was added `8458a5ae38` (2026-10-28);
    - the Bond, JK and Austin ore packs were added on 2026-11-03/04;
    - fs-lbm gained a regularized Herschel–Bulkley law `6cf66ee60e` (2026-11-02; `crates/fs-lbm/src/rheology.rs:97`);
    - `fs-material::slurry` has Herschel–Bulkley/Bingham pipe rheology (`slurry.rs:36`).

    Any FA statement about FrankenSim needs a pin and a quarterly re-check.

15. **FACT — a licence-clean, method-keyed, per-source aggregate dataset exists publicly: TxDOT's Concrete Rated Source Quality Catalog.** The 2026-06-30 edition, fetched 2026-11-28, lists per source and facility (producer code, material code) the rated values RSLA (Los Angeles abrasion), RSSM (soundness), RSMD (Micro-Deval), CA-RSAI and FA-RSAI (acid insoluble) and CoTE (coefficient of thermal expansion). Sources are sampled "at least twice a year", under Tex-499-A. The catalogue has about 204 producer-code rows (counted, approximate because rows wrap). Its legend mislabels FA-RSAI as "Coarse Aggregate" and does not print CoTE units: both are traps. This is the best first acquisition tranche (§5.4).

16. **FACT[U] — ASTM precision statements carry the inter-laboratory uncertainty FA needs, and they are copyrighted.** The C131 figures as relayed by secondary copies of older editions: single-operator CV 2.0 %, d2s 5.7 %, multilaboratory d2s 12.7 % (implying a multilab CV of about 4.5 %). D6928 calibration aggregate: mean 19.1 % loss, acceptance 17.5–20.7 %. **DESIGN:** encode these as their own method-precision claims with a declared statistic type, never as the per-value `uncertainty` of a result (§5.5).

17. **DESIGN — use FrankenSim as an oracle and pattern library first, a data destination second, and a Cargo dependency never in v1.** FrankenSim needs nightly `generic_const_exprs` (`crates/fs-qty/src/lib.rs:20`; toolchain `nightly-2026-07-06`). It has a path dependency on `../asupersync`, whose working tree is at 0.7.0, against mining's `=0.6.2` pin. Adopt the mining and chemistry postures:
    - **Lift** small leaf files with hash guards.
    - **Subprocess** the pinned `xtask matdb-pack` for format parity.
    - **Emit** TSV packs into a local sealed `aggdb`.
    - **Contribute** card data plus oracle tests upstream only through the owner.

18. **DESIGN — the gym's scoring needs FrankenSim's refusal discipline more than its solvers.** The patterns to import:
    - content-addressed claims;
    - refusal outside the validity box;
    - `SingleClaimOnly` (no averaging of conflicting claims);
    - "field monitoring alone cannot support Validated" (`docs/EVIDENCE_PORTFOLIO_DOCTRINE.md:73`);
    - the no-promotion rule D6 (`COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:244-251`).

    An agent that "passes" a simulated DOT test must receive an Estimated, method-keyed result, never a qualification.

---

## 1. Sources read

| Topic | Path (fs = `/Users/jemanuel/projects/frankensim`) |
|---|---|
| Constitution and plans | `fs/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` (878 lines; §2 Decalogue `:62-85`, §4 layers `:116-150`); `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` (3,043 lines; D6–D10 `:244-275`, §5.10 `:1771-1840`); `COMPREHENSIVE_ADDENDUM_TO_FRANKENSIM_PLAN.md` (912 lines, grep only); `COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md` (526 lines, grep only) |
| Operating rules | `fs/AGENTS.md` (`:211-300`, `:387-430`) |
| Maturity | `fs/capability-maturity.json`; `fs/docs/MATURITY_LEVELS.md` |
| Materials docs | `fs/docs/MATERIAL_DATA_EXPANSION_PLAN.md` (404 lines); `fs/docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md` (2,261 lines; grep only, no aggregate items found) |
| Seed corpus | `fs/data/matdb/seed-v1/README.md` (4,723 lines; sections `:1-30`, `:504-577`, `:1572-1591`); `MINING_BOND_WORK_INDEX.md`, `MINING_DROP_WEIGHT.md`, `MINING_AUSTIN_GRINDING.md`, `MINING_CONTINUOUS_GRINDING_CIRCUIT.md`, `MINING_LIMESTONE_SULFATE.md`, `MINING_MINERALS.md`, `MINING_PYRRHOTITE.md`, `MINING_GRINDING_MEDIA.md`, `MINERAL_PROCESSING.md` (headings and `:1152-1170`); packs: granite, calcite (crystran and NBS/USGS), dolomite, quartz-crystal, kaolinite, concrete-normalweight-cfast, concrete-nsc-mix-iv-nistir6475, concrete-ca25-wc045-moreno2019, quikrete-5000, brick-clay-cfast, cts-cement-all, joanna-hosco-sgs-bond-2011; `kitchen-v1/kinetics/caramelization-sucrose` (constitutive-v1 example) |
| Compiler | `fs/xtask/src/matdb_pack.rs` (8,951 lines; header `:1-140`, manifest `:1215-1330`, rows `:2120-2240`); `xtask/src/matdb_pack/constitutive.rs:1-13`; tests `xtask/tests/mining_bond_sources.rs`, `mining_austin_sources.rs`, `mining_drop_weight_sources.rs`, `material_catalog_expansion/solders_minerals.rs:491-545`, `concrete_materials_followthrough.rs`, `cementitious_thermal_completion.rs` |
| Runtime | `fs/crates/fs-matdb/src/{lib.rs,query.rs,hardness.rs}`; `fs-matdb-store/src/lib.rs`; `fs-evidence/src/color.rs`; `fs-material/src/{comminution.rs, comminution/*, separation.rs, slurry.rs, porous.rs, porous/*, plastic/porous.rs, brittle.rs, strength.rs}`; `fs-tribo/src/lib.rs`; `fs-lbm/src/rheology.rs`; `fs-porous/{src/lib.rs,CONTRACT.md}`; `fs-qty/src/lib.rs`; headers of fs-contact, fs-dcontact, fs-solid, fs-multiphase, fs-thermochem, fs-geom, fs-geocon, fs-mesh, fs-scenario, fs-surrogate, fs-assimilate, fs-asbuilt, fs-dimine, fs-lattice, fs-uq, fs-voi, fs-eproc, fs-opt, fs-plan, fs-rand, fs-ledger, fs-system, fs-regime, fs-robust |
| Mining | `franken_mining/franken-stack.lock`, `registries/lifts.toml`, `registries/lift_drift.toml`, `crates/fmine-materials/src/{corpus.rs,cards.rs}`, plan `:1910-1975, :3142` |
| Chemistry | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (§32 `:5770-5850`, `:676`, `:2609`, `:5904`) — working tree 2026-11-28 |
| Domain | `franken_aggregates/deep-research-results-chatgpt.md` (DR1) and `…-jeprompt.md` (DR2) |
| Web (2026-11-28) | TxDOT CRSQC PDF (fetched and text-extracted); search results for TxDOT BRSQC legend, LTPP AG tables, ASTM C131 and D6928 precision, NCHRP 405/539 |

---

## 2. (a) Architecture, maturity and evidence discipline

### 2.1 What FrankenSim is

**FACT.** A layered pure-Rust workspace with 195 tracked crate directories under `crates/` at HEAD (`git ls-tree -d 1db0c11699 crates/`). The layers run L0 SUBSTRATE (asupersync executor, determinism) → L1 BEDROCK (linear algebra, intervals, AD, RNG; `fs-matdb` lives here) → L2 MORPH (geometry charts) → L3 FLUX (physics: `fs-material`, `fs-solid`, `fs-lbm`, `fs-porous`, …) → L4 ASCENT (optimization, UQ, e-processes) → L5 LUMEN (rendering) → L6 HELM (IR, ledger, sessions, `fs-matdb-store`) (`COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:116-150`).

The Decalogue (`:62-85`) has ten principles; the load-bearing ones for FA are:
- P1: Franken-only dependencies;
- P2: determinism;
- P4: budgets first;
- P9: provenance-complete;
- P10: agent-first, with structured errors that carry suggested fixes.

**FACT.** The pieces an agent environment needs exist separately, but no environment API (reset/observe/reward) exists:
- `fs-system` exposes `step(&mut self, dt_max_s, cx)` (`crates/fs-system/src/system.rs:4650`);
- `fs-ledger` exposes `fork(name, parent)` (`crates/fs-ledger/src/travel.rs:410`);
- `fs-rand` provides Philox streams "keyed by LOGICAL work identity" (`crates/fs-rand/src/lib.rs:1-3`).

A grep for `reset(`, `observe(` and `reward` in fs-system, fs-session and fs-ledger returns nothing.

### 2.2 Real vs aspirational

| Claim area | What is real at HEAD (FACT) | What is aspirational (plan text) |
|---|---|---|
| Materials database | Strict offline compiler; 873 packs; typed query with refusal; content-addressed receipts; store with a seal | Validated colour admission ("future typed anchored-source receipt", `color.rs:728-735`); per-parameter covariance for model cards (chemistry ask UA-11) |
| Evidence colours | Verified/Validated/Estimated algebra at L2 (`capability-maturity.json`, `evidence.colour-algebra`) | Validated reachable from data; L4 external V&V corpus |
| Comminution | Bond, JK t10, Austin, PBM, circuits, inversion; real source packs; analytic oracles | Plant scale-up, crusher, screen, wear: explicitly unclaimed in module headers |
| Geomechanics | Elasticity, J2-family and Hill plasticity, Deshpande–Fleck porous plasticity, fixed-plane brittle crack bands, Rankine check | Mohr–Coulomb, Hoek–Brown, soil caps (mining lists them as upstream asks, `…FRANKENMINING.md:1941`) |
| Porous flow | 1D ALE multiphase porous solver (food-motivated); 1D wet-liquid conservative transport with van Genuchten–Mualem; intrinsic-permeability and Klinkenberg owners | §5.13 anisotropic Darcy/Brinkman, Richards, Biot poromechanics (extension plan) |
| Agent gym | Ledger forks, seeded RNG, component stepping | No reset/step/reward environment |
| Maturity | 17 × L2, 10 × L1 | Nothing ≥ L3; "not an oversight" (`capability-maturity.json:4`) |

### 2.3 Maturity levels and what they mean for FA

**FACT.** The levels are defined in `docs/MATURITY_LEVELS.md:27-90`:
- L1: implemented, compiling, honest contract.
- L2: an independent oracle, "*not only* a golden hash".
- L3: an e2e lane across a crate boundary with typed failures.
- L4: external validation corpus, coverage stated, model-form discrepancy carried.
- L5: written support policy.

The JSON (`frankensim-capability-maturity-v1`, staleness 90 days) has 27 entries, 17 at L2 and 10 at L1. The only L3 ever recorded (`thermal.conduction-solve`) was demoted to L2 on 2026-11-24 because its receipt was stale.

**FACT.** The capabilities FA would use most, matdb query and comminution, have **no registered maturity entry** (grep of `capability-maturity.json` for "matdb" finds only the `cli.cooling-cht` and `cli.electrothermal` rows, which merely list `fs-matdb` among their crates).

**DESIGN.** FA's own ledger should record each consumed FrankenSim capability with three fields: "registered level" (none, for comminution), "evidence observed by FA" (for example, the Austin test checks an analytic exp(−S₀t) crossing, which is L2-like), and "FA admission level". The admission level is capped at L2-equivalent and the colour at Estimated.

### 2.4 Evidence discipline that binds any consumer

- **FACT.** D6: "Correlation predictions are Validated or Estimated, never promoted by code verification alone" (`COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:244-251`). D9: "Verification is not validation" (`:263-268`). D10: "Real machines age and vary … wear are state, not footnotes" (`:269-272`).
- **FACT.** "A source citation alone does not automatically make a handbook value `Validated`; specimen/process match, uncertainty and validation context are required" (`…NEW_DOMAINS.md:1805-1807`).
- **FACT.** "Field monitoring alone cannot support `Validated`" (`docs/EVIDENCE_PORTFOLIO_DOCTRINE.md:73`). For aggregates, plant belt-scale data, QC gradations and DOT acceptance tests on delivered material are field monitoring.
- **FACT.** Claim-integrity gap shapes include laundering and domain escape (`docs/CLAIM_INTEGRITY.md:85, 101`).
- **FACT.** Operating rule 2, "Behaviour is computed, never put in": "No rate, amplitude, threshold, event time or loss chosen from the expected result. A value that was fitted to the answer is named as fitted" (`AGENTS.md:267-282`).

### 2.5 Operating rules that constrain upstream contributions

- **FACT.** Rule 1, "Compose, do not enumerate" (`AGENTS.md:238-266`):
  - new physics lands only as a Component, a connection or interface law, or "a description plus an oracle test";
  - no new `*_with_*` entry points;
  - the counts of `*Error`, `*Candidate`, traits and `*_with_*` functions in `fs-couple` and `fs-material` are ratcheted by `xtask check-enumeration` against `enumeration-ratchet.json` (fs-material: errors 303, candidates 125, traits 62, with_fns 424).
- **FACT.** The menu while Component contract is v0: "compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws" (`AGENTS.md:262-265`); the contract is still "Component contract v0" (`crates/fs-ports/CONTRACT.md:99`).
- **FACT.** Rule 3: Rust source that was never compiled does not land on `main`. A contributor who cannot compile sends a `git format-patch` marked UNCOMPILED to the coordinator. "A data file that a test reads is covered by that test" (`AGENTS.md:283-297`).
- **FACT.** ADPT-2026-07: foreign tools only as out-of-process quarantined adapters with "Estimate-only authority" (`AGENTS.md:407-427`).
- **FACT.** Toolchain `nightly-2026-07-06` (`rust-toolchain.toml`); `fs-qty` needs `#![feature(generic_const_exprs)]` (`crates/fs-qty/src/lib.rs:20`); `asupersync = { path = "../asupersync" }` (`Cargo.toml:201`).

---

## 3. (b) The exact matdb card and pack format, the compiler, and how siblings contribute

### 3.1 Pipeline

**FACT.**

```
data/matdb/<corpus>/<pack>/manifest.tsv + properties.tsv | interface.tsv | constitutive.tsv | species/nasa9/kinetics sources
  -> cargo run -p xtask -- matdb-pack --manifest <m> --out <x>.fsmatpk      (offline, strict)
  -> FSMATPK (material) | FSINTPK (interface) | FSMODPK (model/constitutive) | FSSPCPK (species) | FSMCDPK (material card)
  -> fs-matdb-store (FrankenSQLite index; licence non-empty gate; seal_corpus / require_sealed)
  -> fs-matdb typed query -> Evidence<PropertySample> + PropertyUsageReceipt
  -> resolver in fs-material (e.g. resolve_bond_ball_mill) -> physical consumer
```

- The compiler header says: "This tool boundary owns source-format and redistribution decisions. The runtime fs-matdb crate only admits the normalized artifact" (`xtask/src/matdb_pack.rs:1-15`).
- Binary packs are not committed: "the compiler must reproduce them from the pinned manifest and source record" (`seed-v1/README.md:3-5`).
- `MATDB_PACK_COMPILER_SEMANTICS_VERSION = 13` (`matdb_pack.rs:107`) is the semantic version a drift gate should watch.

### 3.2 Manifest grammar

**FACT.** The manifest is tab-separated, one record per line:

| Record | Form | Rule |
|---|---|---|
| header | `frankensim.matdb-manifest.v1` … `v9` | v1 base; v2 property/axis mapping; v3 typed axis kind; v4 hardness; v5 sparse `sample` rows; v6 tensor; v7 strain; v8 stress; v9 `surface2d` (`matdb_pack.rs:108-116`, header doc `:17-43`) |
| `pack_id` | free text | required |
| `redistribution` | `redistribution<TAB>permitted<TAB><terms>` | anything other than `permitted` refuses: "redistribution policy must be explicitly permitted" (`:1221-1233`) |
| `citation` | free text | required, single (`:1237-1243`) |
| `license` | free text | required, single (`:1246-1251`) |
| `source` | `source<TAB><id><TAB><relpath><TAB><profile>` | profile ∈ `material-tsv-v1`, `interface-tsv-v1`, `nasa9-v1`, `kinetics-v1`, `species-v1`, `constitutive-v1` (`:118-123`) |
| `property` (v2+) | `property<TAB><source-name><TAB><canonical-name><TAB><kind|dimensional>` | renames only |
| `axis` (v2+; kind required v3+) | `axis<TAB><source><TAB><canonical><TAB><kind>` | e.g. `absolute-temperature`, `dimensional` |

**FACT, census at HEAD (counted):** manifests v1 228, v3 637, v5 3, v6 1, v9 4. Sources: `matdb-source.v1` 842, v2 3, v3 4. Profiles in seed-v1: 0 `constitutive-v1`, 0 `kinetics-v1`, 35 `interface-tsv-v1`. kitchen-v1 has 116 `constitutive-v1` manifests.

### 3.3 Source rows (`material-tsv-v1`)

**FACT** (`matdb_pack.rs:17-24, 2120-2240`; examples are the granite and Bond packs):

```
frankensim.matdb-source.v1
observation <obs-id> <specimen/material description> <source locator: table/page/method> <caveats prose>
scalar      <claim-id> <obs-id[,obs-id]> <property> <value> <unit> constant
curve       <claim-id> <obs-ids> <property> <axis> <axis-unit> <unit> <x:y,...> <interpolation>
sample      (source v2) scalar + >= 2 complete coordinates -> exact point validity
surface2d   (source v3) two axes + triangles
uncertainty <claim-id> unstated - - - -
uncertainty <claim-id> absolute <number> <unit> <confidence> 1
uncertainty <claim-id> relative <number> <unit> <confidence> 1
validity    <claim-id> <axis> <lower> <upper> <unit>
frame       <claim-id> <source-frame> <target-frame>
joint       <obs-id> <block-id> <members> <covariance list> <correlation list|-> <unit|->
```

Compiler rules:
- "Every numeric token has a separate explicit unit field; confidence and correlation use the exact basis 1" (`:22-24`).
- Each claim has exactly one uncertainty record (`:2165-2180`) and each validity axis at most once (`:2193-2205`).
- Confidence must be strictly between zero and one (`:2985`).
- Identifiers are restricted to ASCII letters, digits, `.`, `-` and `_` (chemistry plan citing `matdb_pack.rs:1773-1792`; not re-verified, FACT[U]).

**FACT, `constitutive-v1`** (`xtask/src/matdb_pack/constitutive.rs:1-13`):

```
frankensim.constitutive-source.v1
model     <id> <law> <law_version> <state_version> zero|declared bounded|unconstrained
parameter <model-id> <name> <number> <unit>      (linear units only)
validity  <model-id> <axis> <lower> <upper> <unit>
```

"This parser carries arbitrary law identities without claiming to implement their laws; the runtime registry owns parameter physics."

Example: `kitchen-v1/kinetics/caramelization-sucrose/constitutive.tsv:1-9`, with A = 4.2e14 s⁻¹, Ea = 148000 J/mol, and validity in T and a_w. There are no per-parameter uncertainty rows. **This is the grammar an FA correlation card would use**: for example an LA-to-Micro-Deval regression, a Bond abrasion-index wear law, or a Whiten crusher classification function.

### 3.4 Specimen and test-condition fields

**FACT.** There is no structured specimen or test-protocol schema for most properties. Conditions travel in two places:
- the `observation` prose (specimen, locator, caveats);
- integer selector axes whose validity is the point `[0,0]` or `[1,1]`.

The granite pack is the clearest example (`granite-jining-chen-yin-2024/manifest.tsv:7-18`; `properties.tsv:2-48`):

```
axis    source_test_method_known    source-test-method-known    dimensional
...
scalar  compressive-strength    baseline,interpretation compressive_strength_method_unspecified 156270000   Pa  constant
uncertainty compressive-strength    unstated    -   -   -   -
validity    compressive-strength    source_test_method_known    0   0   1
```

A query must therefore *assert* "method unknown" to obtain the value. The property name itself (`compressive-strength-method-unspecified`) prevents it being read as a UCS: the test refuses `uniaxial-compressive-strength` (`solders_minerals.rs:528-543`).

**FACT.** There is one typed protocol: hardness. `HardnessTestContext { indenter, loading: Vec<HardnessLoadStep{force, dwell}>, protocol, observation }`, described as "a measurement selector, not a conversion between empirical hardness scales" (`crates/fs-matdb/src/hardness.rs:1-60`). A hardness query must name the complete test (`lib.rs:143`).

**FACT.** Method names appear only as prose. 114 seed packs mention "ASTM" somewhere; the most frequent are C518 (52 mentions) and C1784 (47). The Quikrete pack names ASTM C138 for fresh unit weight and C39 for cylinder strength in observation text (`quikrete-5000-concrete-1007-2022/properties.tsv:3-4`). The CTS pack keeps C348 and C78 separate because the PDF and the web page disagree (`cts-cement-all-ds024-2026/properties.tsv:4`).

### 3.5 Source identity and licence rules

**FACT.**
- Citation is free text and carries locator detail: table, page, URL, accessed date and sometimes a SHA-256. The calcite NBS profile pins the corrected CSV SHA-256 `cb8a8b8b…4b44` (`MINING_LIMESTONE_SULFATE.md:31-33`). Five Handbook of Mineralogy manifests pin downloaded-PDF hashes; four do not (`MINING_MINERALS.md:25-27`).
- The licence string is free text with no allowlist. The compiler checks presence (`matdb_pack.rs:1246-1251`) and the store checks non-emptiness (`fs-matdb-store/src/lib.rs:1007-1060`).
- The posture "Attributed numerical facts only; no source document, prose or table layout redistributed" is the dominant pattern (461 packs). It covers commercial datasheets, SEC technical reports (Bond) and journal tables.

**OPEN.** Whether that posture is acceptable for state-DOT catalogues and for numbers lifted from ASTM/AASHTO precision tables is a counsel question. The forestry R3 raised the same question for standards tables.

### 3.6 Uncertainty census and doctrine

**FACT.** 6,218 of 6,397 uncertainty rows (97.2 %) are `unstated`; this matches chemistry's census (`franken_chemistry/…:5799-5805`). Handbook populations are never turned into per-value bounds. The mining minerals guide: "No confidence level, distribution or prediction interval is supplied. All 33 claims therefore retain `UncertaintyModel::Unstated`" (`MINING_MINERALS.md:36-38`). Population statistics are stored as separate claims (for example the FOAMGLAS mean, sample standard deviation and characteristic value: `README.md:515`).

**FACT.** At runtime, `HalfWidth` and `RelativeHalfWidth` become a numerical *Estimate* interval, and `Unstated` becomes NoClaim (`query.rs:1478-1510`).

### 3.7 Runtime refusal semantics FA should mirror

**FACT** (from contracts and tests read):
- No implicit extrapolation.
- `SelectionPolicy::SingleClaimOnly` refuses conflicting claims rather than averaging them (used at `mining_bond_sources.rs:96`).
- A query omitting a *declared* axis fails containment: the empty `QueryPoint::new()` refuses (`solders_minerals.rs:515`).
- `verify_receipt` replays a query from its receipt (`query.rs:2013-2030`).

**FACT.** The provenance hash in `Evidence` is an 8-byte prefix of the receipt identity (`query.rs:1990-1992`). Chemistry flags its roughly 2³² birthday resistance as feasible for an adversarial agent (`franken_chemistry/…:1205, 1319`). **DESIGN:** FA keys on the full receipt hash.

### 3.8 How a sibling contributes: three precedents

| Precedent | Where data lives | Code path | Gate | Lesson for FA |
|---|---|---|---|---|
| **Mining data inside FrankenSim** (commit `197a837fca`, 2026-11-03; also `408f3216dc`, `dd92e999b4`) | `seed-v1/<pack>/` + `MINING_*.md` guide + README | new resolver in `fs-material::comminution`, example, CONTRACT lines, `xtask/tests/mining_*.rs` | FrankenSim's own landing lane | The *shape* to copy: pack + guide + resolver + example + compiler-to-physics test in one commit. Landed by FrankenSim work, not by the sibling |
| **franken_mining own corpus** | sealed private JSON corpus in `fmine-materials` (MNPI wall) | `LinearCorrelationCard` (UCS from Is50, Bond, Archard, …) capped at ModelledCalibrated/ModelledUncalibrated (`cards.rs:1-30, 189-194`) | `GATE-FSIM-DRIFT` quarterly; `xtask check-lifts`, `check-lift-drift` | Seal, confidentiality and no-promotion are good; the "v1-compatible" label is not a real format (finding 13) |
| **franken_chemistry emitter** (plan) | local sealed `data/chemdb`; nothing written under `frankensim/data/matdb` (NONGOAL-05 `:676`; NL-03 `:1298`) | emits FrankenSim's own TSV grammar, compiles through fs-matdb public constructors, "checks parity with the pinned xtask" (`:5775`) | upstream asks UA-26 (machine-readable licence), UA-28 (namespaced `fchem-v1/` directory) | **The posture FA should copy** |

### 3.9 Worked examples: the mining contributions

**(i) Bond ball-mill work index** (`joanna-hosco-sgs-bond-2011`; guide `MINING_BOND_WORK_INDEX.md:1-39`).
- Files: `manifest.tsv` (v3, Attributed-Numerical-Facts licence, SEC EDGAR URL, "section 13.1.3, Table 13.2, page 90"; properties `work_index`, `closing_screen`, `feed_f80`, `product_p80`; six selector axes: composite, temperature_known, pressure_known, preparation_known, operating_ore, historical).
- Rows: five observations (Comp 1–5) × four scalars = 20 claims, all `unstated`. For example `scalar comp1-wi comp1 work_index 12.6 kW*h/Mg constant`, then `validity … operating_ore 0 0 1` and `historical 1 1 1` (`properties.tsv:1-25`).
- Units: `kW*h/Mg` keeps the metric-tonne basis. `WorkIndexMassBasis` makes the short-ton basis a distinct key, `bond-ball-mill-work-index-short-ton` (`comminution/source.rs:28-35`).
- Resolver: `resolve_bond_ball_mill(pack, point, basis, SelectionPolicy, BondSizeDomain)` (`source.rs:143`). It requires a caller-declared size domain because "A laboratory test point does not define an operational size range" (guide `:32-35`), and refuses P80 < 70 µm (`comminution.rs:11, 183-199`).
- Oracle test (`xtask/tests/mining_bond_sources.rs:81-150`):
  - an independent transcription of Table 13.2 hard-coded in the test;
  - "Direct textbook expression is independent of the stabilized SI kernel", W = 10·Wi(1/√P − 1/√F), compared with the card;
  - throughput at 1 MW and 90 % utilization;
  - refusal of an out-of-domain product size, of the short-ton basis, of missing context and of fractional specimens (`:155-196`).

**(ii) JK drop-weight A and b** (`bueno-jkdwt-2021`; `MINING_DROP_WEIGHT.md:1-67`).
- Five ore calibrations and ten claims, CC-BY-4.0. The compiler converts A from % to a fraction and b from (kWh/t)⁻¹ to kg/J ("`1 kWh/metric-tonne = 3600 J/kg`"; written `Mg/kW/h` in the TSV so the dimensional parser does it).
- `resolve_jk_drop_weight` (`drop_weight.rs:264`); `response` and `energy_for_t10` (`:202-223`). The inversion refuses targets at or above A.
- Oracle: Bueno Table 8 calculated t10 within 0.2 percentage points for printed precision.
- Stated non-claims: "A and b cannot be recovered from their product alone"; "A single t10 statistic is not a full product-size distribution"; no ta, liner wear or media consumption.

**(iii) Austin breakage, population balance and grind-to-spec inversion** (`quartz-assiros-petrakis-2017-austin`; `MINING_AUSTIN_GRINDING.md:1-136`).
- Three ball-filling calibrations and 24 claims (KONA CC-BY-4.0).
- Laws: S_i = a_T(x_i/1 mm)^α/(1+(x_i/μ)^Λ), and B_ij = φ(x_{i−1}/x_j)^γ + (1−φ)(x_{i−1}/x_j)^β. The class grid travels in the source and cannot be substituted. The last class is a sink.
- Solver: dm/dt = −S m + B S m by uniformization, with "nominal real-arithmetic L1 error … at most twice the Poisson tail" (`kinetics.rs:3-16`).
- Inversion: `time_to_target` (`kinetics/target.rs:170`) returns a bracketed time, with "no accepted time" on ambiguity, budget exhaustion or cancellation (guide `:91-100`). `energy_at_constant_net_power` (`target.rs:374`) takes power as an explicit external input.
- Oracle: top-class survival exp(−S₀t), whose 50 % crossing is at ln 2/S₀ (guide `:103-106`); all-column mass closure; refusal of other fillings, mill sizes or wet grinding.
- Continuous mills and closed circuits: (1 − s·r_i + τS_i)p_i = f_i + τΣ b_ij S_j p_j, solved by triangular solve (`MINING_CONTINUOUS_GRINDING_CIRCUIT.md:20-24`; `population_balance.rs:1-24`). The worked numbers (10 kg/s fresh feed, 10 s residence → circulating mill feed 33.333 kg/s and hold-up 333.33 kg) are a known-answer test FA can reuse.

**(iv) Limestone/gypsum equilibrium** (`MINING_LIMESTONE_SULFATE.md:1-60`).
- `CommonCationSaltSystem` equilibrates calcite and gypsum against one finite Ca inventory.
- Matched NBS calcite: ΔfH° −1206.92 kJ/mol, ΔfG° −1128.79 kJ/mol, S° 92.9 J/(mol·K), Cp° 81.88 J/(mol·K), M 100.0894 g/mol; restricted to 298.15 K and 100000 Pa.
- It refuses to substitute the USGS calcite source by relabelling, and "supplies neither limestone purity nor ore texture, dissolution kinetics or a specimen qualification".

**FA relevance:** low for core aggregates. It matters for (a) acid-insoluble-residue stoichiometry (§5.6), (b) gypsum and sulfate in RCA, and (c) acid-rock drainage from pyritic or pyrrhotitic overburden (`MINING_PYRRHOTITE.md` exists; pyrrhotite in concrete aggregate is a known U.S. failure mode, FACT[U]).

**DESIGN — the FA contribution template**, copied from (i)–(iii):

`aggdb/<pack>/{manifest.tsv, properties.tsv}` + `AGGREGATES_<FAMILY>.md` guide + an independent-transcription test + a textbook-formula oracle + refusal tests + a physical consumer where one exists. The upstream form is identical but routed through the owner, and the Rust test must be compiled per rule 3.

---

## 4. (c) Which FrankenSim solvers are useful for aggregates, and at what maturity

Maturity column: "reg." is the registered capability level, "none" means unregistered; "obs." is my reading of the evidence. Nothing here is above L2-equivalent.

| Aggregates need | FrankenSim carrier (FACT) | Maturity (reg./obs.) | Usable for FA? | Gap (FACT) and FA action (DESIGN) |
|---|---|---|---|---|
| Crusher breakage (jaw/cone/HSI/VSI) | none; per-pass `SizeRedistributionCard` (`comminution/breakage.rs:1-22`, ≤128 classes) and `ClosedGrindingCircuit` triangular solve (`circuit.rs:1-20`) | none / L2-like | **Partially**: as algebra, if FA supplies crusher B and C cards | No Whiten/Andersen–Napier-Munn model, no CSS dependence, no t10→tn. FA builds crusher cards; HYPOTHESIS that the circuit solver carries Whiten (finding 8) |
| Bond crushing (impact) work index | Bond card is ball-mill keyed (`bond-ball-mill-work-index-*`, `source.rs:28-35`); P80 ≥ 70 µm | none / L2-like | **No** for crushing. A ball-mill Wi used for crushing is laundering | FA card `bond-crushing-work-index` (impact test); upstream ask for a crushing-keyed resolver (OPEN whether it is "card data + adapter") |
| Grinding (manufactured sand by rod or ball mill; fillers, ag-lime, GCC) | Bond, Austin, PBM, continuous mills, circuits, inversion | none / L2-like | **Yes**, within admitted source domains | Need aggregate-lithology calibrations (none exist) |
| VSI / HPGR impact breakage | JK drop-weight A, b, t10 (`drop_weight.rs`) | none / L2-like | **Partly**: t10 only | No tn family, no VSI rotor-speed energy law. FA correlation card |
| Population balance | `SelectionBreakageModel`, uniformization, `time_to_target` | none / L2-like (analytic oracles) | **Yes** for batch/continuous milling | Not a crusher model; rates constant |
| Screening (decks, efficiency, capacity) | none; the only classifier is `rosin-rammler-water-bypass-classifier` (`separation.rs:1-27`) | — | **No** (a cyclone card relabelled as a screen is laundering) | FA screen partition cards (Karra-type or Whiten efficiency) plus a capacity model (VSMA-style factors are copyrighted, OPEN) |
| Stream accounting (dry solids, water, components) | `ParticleStream`, `SeparatedStreams`, element-congruent transport (`separation/stream.rs`) | none / L2-like | **Yes**, as a pattern or lift | Lithology and deleterious fractions are not chemical elements; FA uses its own component ids |
| Granular flow, stockpiles, angle of repose, segregation, DEM | none (grep: no granular/DEM/repose/hopper/Janssen/stockpile in `crates/*/src`); `fs-contact` is certified rigid contact with candidate budgets | — | **No** | FA geometric stockpile cards; `fs-geocon::volume_certified` (`crates/fs-geocon/src/lib.rs:25`) as an oracle for survey volumes (HYPOTHESIS) |
| Slurry, washing, settling | `slurry.rs`: additive-volume flow accounting, "no … settling" (`:3-7`); Herschel–Bulkley/Bingham laminar pipe (`:36`); LBM regularized HB (`fs-lbm/src/rheology.rs:97`) | none / L2-like for rheology | **Partly**: slurry pumping and pipe pressure | No Stokes/hindered settling, thickener flux, log washer or screw classifier. FA cards |
| Groundwater and pit dewatering | `fs-porous` (1D slab/cylinder/sphere ALE, food-motivated, `CONTRACT.md:214-230`); `fs-material::porous::wet::liquid` (instantaneous VG–Mualem branch, "not … a Richards solver", `liquid.rs:10-11`) and its conservative 1D transient with body force (`liquid/transient.rs:1-20`); intrinsic-permeability/Klinkenberg owners (`permeability.rs`) | none / L2-like (1D) | **Marginal**: a 1D infiltration column (stockpile drainage, wash-pond seepage) | No aquifer, well, Theis/Thiem/Dupuit or 2D/3D. FA analytic cards; mining's `fmine-geotech::pore` and `fmine-tailings::seepage` are siblings to watch (`…FRANKENMINING.md:1939`) |
| Slope stability (pit walls, stockpile slopes) | elasticity, J2/Hill, Deshpande–Fleck ("not an asymmetric soil cap", `plastic/porous.rs:13`), fixed-plane crack band (`brittle.rs:1-30`), Rankine (`strength.rs:1-20`) | — | **No** | No Mohr–Coulomb/Hoek–Brown/limit equilibrium. FA uses limit-equilibrium cards (Bishop/Janbu), or mining's in-house ones (`…FRANKENMINING.md:1941`) |
| Blast vibration, airblast, flyrock | none ("peak particle velocity" in `fs-aeroac/src/observation.rs:57` is acoustic) | — | **No** | FA scaled-distance card PPV = K·(D/√W)^(−β) from USBM RI 8507 (U.S. government work, FACT[U]) |
| Liner and screen-media wear | `fs-tribo::ArchardLaw` with a "Caller-supplied dimensionless Archard coefficient with no calibration claim" (`fs-tribo/src/lib.rs:1978-1980`) | none | **As a pattern** | No abrasion-index wear law. FA Bond-Ai wear cards (§6) |
| Conveyor energy | none ("conveyor" appears only in kitchen code and an fs-mbd prescribed-speed comment) | — | **No** | FA ISO 5048 / DIN 22101-style card (CEMA is copyrighted, OPEN) |
| Haul-road rolling resistance | none (`fs-tribo::rolling_loss` is finite-patch rolling of spheres, `rolling_loss.rs:1-8`) | — | **No** | FA card: rolling-resistance percent by road condition (published haul-road design literature, OPEN licence) |
| Freeze–thaw and thermal | `fs-porous` ice-Ih freezing with +9 % expansion (food); CFAST concrete/brick thermal rows; calcite/quartz crystal k | none | **Weak** | No frost damage law. FA empirical durability cards keyed to C666/T103 and absorption |
| Aggregate drying (asphalt plants) | water/steam packs (IAPWS etc., forestry R3 §5.13 I; FACT[U] here) | — | **Yes** as data | FA energy-balance card: m·(cp·ΔT + w·h_fg) |
| Aggregate–binder interactions | NISTIR 6475 limestone-aggregate concrete specimen; CFAST concrete; Moreno-Maroto LWA concrete; no aggregate-type axis on any concrete card | — | **No model** | FA volumetric cards (asphalt absorbed binder from Gse/Gsb, VMA; concrete water demand vs FM/MSA) as correlations |
| Thermochemistry (calcination, acid insoluble, sulfates) | `fs-thermochem` NBS/USGS packs; calcite–gypsum `CommonCationSaltSystem`; calcite neutralization example (`MINERAL_PROCESSING.md:1152-1170`) | none / L2-like | **Yes**, as oracle | Supports a D3042 stoichiometry oracle (§5.6) |
| Spatial property variability | `fs-uq` KL random fields (`src/kl.rs`), PCE, QMC, MLMC | none | **Yes** (pattern) | No kriging or variogram (mining has `fmine-geostat`) |
| Sequential QC and drift detection | `fs-eproc` betting e-processes, confidence sequences, e-BH (`src/lib.rs:1-4`) | none | **Yes**, high value | Anytime-valid gradation and spec-drift monitors (DESIGN §8) |
| Which test to run next | `fs-voi` value of information, knowledge gradient | none | **Yes** | Lab-testing and drilling-program VOI |
| Belief update from lab data | `fs-assimilate` (linear-Gaussian, EnSRF) | none | **Yes** | Must accept only primary observations |
| Power-law mining of correlations | `fs-dimine`: log-linear least squares, Estimated colour, refuses extrapolation (`src/lib.rs:1-23`, 278 lines) | none | **Yes**, as the honest correlation fitter | FA correlation fits inherit the Estimated colour |
| Plant setting optimization | `fs-opt` problem IR; `fs-dfo` CMA-ES; `fs-bo` | none | **Yes** (pattern) | — |
| Stockpile scans | `fs-asbuilt` point-cloud registration (Kabsch, Umeyama, pose covariance) | none | **Yes** | Volume-from-surface not provided |
| `fs-lattice` | lattice/infill topology optimization (`src/lib.rs:1-14`) | — | **No** (false friend: not lattice statistics) | — |
| `fs-dcontact` | distributed unilateral contact for strings, snares and reeds | — | **No** | — |
| `fs-multiphase` | wall boiling, condensation, cooking vessels | — | **No** | — |
| `fs-surrogate`, `fs-plan` | certified surrogates; error and time ledgers | none | Pattern only | — |

---

## 5. (d) An AGGREGATES matdb expansion program

### 5.1 Principles

1. **DESIGN — complete by the calculation.** FrankenSim defines delivery as a named calculation running end to end. A pack is complete when it drives a consumer, with an independent reference and an unsupported-state refusal (`MATERIAL_DATA_EXPANSION_PLAN.md`, "What counts as delivery"). FA's consumers are spec-compliance checks, product-slate yield, blend design, wear cost, binder demand and haul payload.
2. **DESIGN — method-keyed property names.** Use names such as `la-abrasion-loss-astm-c131-grading-b-500rev` and `micro-deval-loss-aashto-t327` (chemistry uses the same rule: "method-keyed property names", `franken_chemistry/…:185`). Never a bare `abrasion_loss`. Variants such as grading, revolutions, sulfate salt and cycle count become selector axes.
3. **DESIGN — four distinct identities, never merged:** (a) mineral (calcite); (b) rock or lithology population (Edwards limestone); (c) **source/facility/bench** (TxDOT producer code 1424603); (d) **product** (#57 stone, concrete sand, manufactured sand) at a **sampling point** (stockpile, belt, delivered). The existing packs already separate (a) from bulk rock, for example kaolinite's "not bulk kaolin".
4. **DESIGN — population statistics are claims; precision is a method card.** A rated-source value (TxDOT "rated" value over two years) is a population statistic of a production stream, not a specimen result. Precision statements belong to the method (§5.5).
5. **DESIGN — the agency rating rule travels with the value.** For example "rated value determined from results during the previous 2 yr" (FACT[U], from the BRSQC search) and "sampling at least twice a year" (FACT, CRSQC p.1).
6. **DESIGN — selector axes for every unknown.** Every unknown condition gets an axis: `source_test_method_edition_known`, `source_grading_known`, `source_sample_point_known`, `source_lab_accredited_known`.

### 5.2 Lithology card families

Each family below states what to carry (DESIGN) and the false friends to refuse (DESIGN), followed by the existing FrankenSim anchors.

- **Limestone (incl. marble).** Carry: CaCO₃/insoluble content (D3042), SG/absorption, LA, MgSO₄/Na₂SO₄ soundness, Micro-Deval, acid insoluble, polish, Bond crushing Wi, Ai, A×b, UCS, ACR flag (dolomitic). False friends: the calcite crystal density (2710 kg/m³) is **not** limestone bulk SG, and the crystal k is not rock k. Anchors: calcite crystran/NBS/USGS; NISTIR 6475 limestone-aggregate concrete.
- **Dolomite / dolostone.** Carry: as limestone, plus MgO/CaO ratio and alkali–carbonate reactivity (ASTM C586 / C1105, FACT[U]). False friend: dolomite mineral 2.86 g/cm³ is not dolostone SG. Anchors: dolomite Handbook and USGS packs.
- **Granite / granodiorite / gneiss / schist.** Carry: SG, absorption, LA, soundness, Micro-Deval, Bond Wi, Ai (high), A×b, UCS and point load, foliation and anisotropy axis, mica content (fines behaviour). False friend: Jining granite "method-unspecified" values are not UCS. Anchor: granite-jining-chen-yin-2024.
- **Traprock (diabase, basalt, gabbro).** Carry: SG (high), LA (low), Micro-Deval, polish (high PSV), Bond Wi (high), Ai, A×b, UCS. Refuse generic "basalt" handbook values. No anchor exists.
- **Sandstone / quartzite.** Carry: absorption (often high), soundness, LA, Ai (quartzite very high), ASR (C1260/C1293), PSV. Refuse any rock value derived from quartz crystal data. Anchors: quartz crystal/JANAF/Shomate (thermochemistry only); Austin-fit quartz is *ground quartz*, not rock.
- **Natural sand and gravel.** Carry: gradation (C136), fines (C117), FM, SE (D2419), organic impurities (C40, FACT[U]), clay lumps (C142), lithology counts (C295 petrography), ASR, SG/absorption, uncompacted voids (C1252), % crushed faces (D5821). Do not treat gravel as one lithology: carry lithology fractions. No anchor exists.
- **Manufactured sand.** Carry: gradation, FM, microfines (<75 µm) with methylene-blue value (MBV; AASHTO T330 / EN 933-9, FACT[U]) to tell clay fines from dust, SE, C1252 angularity. Fines content alone does not establish deleteriousness. No anchor exists.
- **Iron and steel slags (BF air-cooled, BOF/EAF steel slag).** Carry: SG (steel slag high), absorption, LA, expansion/volume stability (free CaO/MgO; ASTM D4792, FACT[U]), leachate pH. Steel slag expansion must not be treated as frost or ASR expansion. No anchor exists.
- **Recycled concrete aggregate (RCA).** Carry: absorption (high), SG (low), LA, attached-mortar content, sulfate/chloride, ASR history, contaminants. FHWA: higher absorption and lower SG (DR1:212, FACT[U]). False friends: virgin parent-rock values, and the "concrete" cards (CFAST, NISTIR), which are concrete, not RCA. No anchor exists.
- **RAP (reclaimed asphalt pavement).** Carry: binder content (ignition oven T308 / extraction, FACT[U]), recovered-binder grade, aggregate gradation after extraction, Gsb of extracted aggregate. Asphalt-coated particle "gradation" is not aggregate gradation. No anchor exists.
- **Clay/shale contaminants and overburden.** Carry: PI (D4318), LL, MBV, swelling, pyritic S (ARD), pyrrhotite. Refuse kaolinite mineral values as clay-seam properties. Anchors: kaolinite Handbook/NBS; pyrrhotite NBS.

### 5.3 Test-method-keyed property table

Each property below gives its method; the unit as reported and the SI form for the TSV; typical spec thresholds (FACT[U] unless marked); candidate licence-clean data sources; and the oracle or known-answer test (KAT) the card family needs (DESIGN).

- **Gradation** (ASTM C136 / AASHTO T27).
  - Unit: % passing by mass per sieve (mm); store as a fraction (unit `1`) on a `sieve-opening` axis in m.
  - Thresholds: ASTM C33 size numbers (e.g. #57 limits per sieve), AASHTO M43, state bands.
  - Sources: TxDOT, MnDOT and other state gradation QC data (OPEN); LTPP TST_AG04 extracted gradation (FACT[U]).
  - Oracle/KAT: monotone non-increasing; a mass-closure oracle (retained sums = 100 %); FM computed from the standard sieves equals the reported FM; refuse interpolation between sieves unless a declared PSD law exists.
- **Material finer than 75 µm by washing** (C117 / T11).
  - Unit: % by mass → fraction.
  - Thresholds: C33 fine aggregate ≤ 3.0 % (abrasion-exposed concrete) or ≤ 5.0 % (other); higher for manufactured sand free of clay (≤ 5/7 %); coarse ≤ 1.0 %.
  - Sources: DOT catalogs and QC (OPEN).
  - Oracle/KAT: C117 ≥ dry-sieve fraction <75 µm (washing frees fines); refuse merging with dry-sieve values.
- **Fineness modulus** (C136 / C125).
  - Unit: dimensionless.
  - Thresholds: C33 fine 2.3–3.1.
  - Sources: derived.
  - Oracle/KAT: recompute from the C136 curve (exact arithmetic KAT).
- **Bulk SG (OD, SSD), apparent SG, absorption — coarse** (C127 / T85).
  - Unit: SG dimensionless; absorption % → fraction.
  - Thresholds: typical SG 2.4–2.9; absorption limits vary (e.g. ≤ 2–3 % for some uses).
  - Sources: LTPP TST_AG01 (extracted aggregate; FACT[U]); DOT catalogs (OPEN).
  - Oracle/KAT: identity checks: Gsb(SSD) = Gsb(OD)·(1+A); Gsb(OD) ≤ Gsb(SSD) ≤ Gsa; Gsa = A/(A−C) form consistency.
- **Same for fine aggregate** (C128 / T84). Unit and checks as above. Sources: LTPP TST_AG02 (FACT[U]).
- **LA abrasion — small coarse** (C131 / T96; Tex-410-A).
  - Unit: % loss (by mass) after 500 rev, grading A/B/C/D → fraction; axes: grading, revolutions.
  - Thresholds: C33 ≤ 50 % (most classes); DOT HMA surface typically ≤ 35–40 %.
  - Sources: **TxDOT CRSQC RSLA (FACT)**, BRSQC (FACT[U]).
  - Oracle/KAT: 100·(m₀−m₁)/m₀ arithmetic KAT; refuse C131-vs-C535 merging; precision card (§5.5).
- **LA abrasion — large coarse** (C535). Unit: % loss after 1000 rev, gradings 1–3. Thresholds: as specified. Sources: OPEN. Check: distinct key from C131.
- **Soundness** (C88 / T104; Tex-411-A Mg).
  - Unit: weighted % loss after n cycles; axes: salt ∈ {Na₂SO₄, MgSO₄} and cycles (typically 5).
  - Thresholds: C33 coarse ≤ 12 % Na / ≤ 18 % Mg; fine ≤ 10 % Na / ≤ 15 % Mg.
  - Sources: **TxDOT RSSM (FACT; Mg, per BRSQC legend FACT[U])**.
  - Oracle/KAT: Na and Mg are never interchangeable (refusal test); weighted-average-loss arithmetic KAT from size-fraction losses.
- **Micro-Deval** (AASHTO T327 / ASTM D6928; Tex-461-A).
  - Unit: % loss → fraction.
  - Thresholds: commonly ≤ 17–18 % for HMA surface; TxDOT uses RSMD to scale RSSM (Item 3065: estimated Mg = RSSM·MD/RSMD, project testing if RSSM > 15).
  - Sources: **TxDOT RSMD (FACT)**; Ontario MTO, OPEN.
  - Oracle/KAT: reference-aggregate check (calibration aggregate mean 19.1 %, acceptance 17.5–20.7 %, FACT[U]); TxDOT formula KAT.
- **ASR, mortar bar** (C1260 / T303).
  - Unit: % length change at 14 d (from 16 d after casting) → strain (unit `1`).
  - Thresholds: < 0.10 % innocuous; 0.10–0.20 % potentially reactive; > 0.20 % reactive (C1778 / AASHTO R80 classes).
  - Sources: DOT ASR lists (OPEN); FHWA ASR reference program (FACT[U]).
  - Oracle/KAT: refuse treating AMBT as CPT; strain-unit KAT; keep the time axis (14 d).
- **ASR, concrete prism** (C1293).
  - Unit: % expansion at 1 yr (2 yr with SCMs) → strain.
  - Thresholds: ≥ 0.04 % at 1 yr = reactive.
  - Sources: OPEN.
  - Oracle/KAT: a C1293 claim is never derived from C1260 (refusal); ordering check is not physics, so refuse it.
- **ACR, rock cylinder** (C586) and concrete prism (C1105). Unit: % expansion. Thresholds: per C1778 (FACT[U]). Sources: OPEN. Check: only for carbonate lithologies (axis).
- **Insoluble residue, carbonate aggregates** (D3042; TxDOT acid insoluble Tex-612-J).
  - Unit: % by mass insoluble in HCl → fraction.
  - Thresholds: used for skid and polish screening of carbonate surface aggregates (state limits, OPEN).
  - Sources: **TxDOT CA-RSAI / FA-RSAI (FACT)**.
  - Oracle/KAT: stoichiometry KAT: acid consumed per gram of dissolved CaCO₃ via the existing calcite molar mass (`MINING_LIMESTONE_SULFATE.md` table); a lithology-consistency HYPOTHESIS (crushed limestone code 018 → low RSAI; siliceous gravel 012 → high).
- **Polish** (AASHTO T279 British wheel → BPN; EN 1097-8 PSV; Tex-438-A polish value).
  - Unit: BPN or PSV (dimensionless ordinal-ish).
  - Thresholds: agency skid classes (TxDOT SAC A/B, FACT[U]).
  - Sources: TxDOT SAC (FACT, CRSQC legend); BRSQC (FACT[U]).
  - Oracle/KAT: PSV ≠ BPN ≠ Tex polish value without a published conversion (refusal); SAC is a classification, not a measurement.
- **Bulk density and voids** (C29 / T19).
  - Unit: kg/m³ (rodded, jigged, loose) → axis `consolidation-procedure`; voids → fraction.
  - Thresholds: typical 1,280–1,920 kg/m³.
  - Sources: OPEN.
  - Oracle/KAT: voids = (S·W − M)/(S·W) identity with C127 SG (KAT); loose ≤ rodded ordering check.
- **Flat and elongated** (D4791).
  - Unit: % by mass or count at ratio 2:1/3:1/5:1 → fraction; axes: ratio, basis.
  - Thresholds: Superpave ≤ 10 % at 5:1 (M323).
  - Sources: OPEN.
  - Oracle/KAT: monotone in ratio (F&E at 3:1 ≥ at 5:1).
- **Fractured faces** (D5821). Unit: % with ≥ 1 and ≥ 2 faces. Thresholds: Superpave by traffic level (e.g. 95/90). Sources: OPEN. Check: ≥2-face ≤ ≥1-face.
- **Uncompacted void content of fine aggregate** (C1252 / T304 Method A).
  - Unit: % → fraction.
  - Thresholds: Superpave FAA ≥ 40–45 % by traffic.
  - Sources: LTPP TST_AG05 (fine aggregate particle shape; FACT[U]).
  - Oracle/KAT: U = (V − W/Gsb)/V arithmetic KAT with C128.
- **Sand equivalent** (D2419 / T176).
  - Unit: % (sand reading / clay reading ×100).
  - Thresholds: Superpave ≥ 40–50 by traffic; bases ≥ 25–35 (state).
  - Sources: OPEN.
  - Oracle/KAT: bounded [0,100]; refuse identifying SE with MBV.
- **Plasticity index** (D4318 / T89, T90).
  - Unit: % water content (LL, PL), PI = LL − PL.
  - Thresholds: bases often PI ≤ 6 (some ≤ 4); LL ≤ 25.
  - Sources: OPEN; LTPP unbound tests (FACT[U]).
  - Oracle/KAT: PI = LL − PL KAT; "NP" is a distinct state, not 0.
- **Bond crushing (impact) work index** (Bond 1952 impact test).
  - Unit: kWh/t (metric vs short ton) → J/kg; axis basis.
  - Typical values: limestone about 10–14, granite about 14–17, traprock about 18–22 (Bond tables).
  - Sources: OPEN (USBM reports, open papers).
  - Oracle/KAT: Bond's law KAT (same as Bond ball-mill test oracle); refuse use with the ball-mill key.
- **Bond abrasion index Ai** (Bond 1963 paddle test).
  - Unit: g of paddle loss → dimensionless index (g).
  - Typical values: limestone about 0.02–0.1, granite about 0.3–0.5, quartzite about 0.7.
  - Sources: OPEN.
  - Oracle/KAT: wear-law KAT (§6) with dimension check (kg/kWh).
- **JK A×b, ta** (JKDWT / SMC).
  - Unit: A (%→fraction), b ((kWh/t)⁻¹ → kg/J).
  - Thresholds: hardness classes (A×b < 30 very hard … > 127 very soft).
  - Sources: open-access papers like Bueno 2021 (CC-BY).
  - Oracle/KAT: reuse the existing `resolve_jk_drop_weight` tests.
- **UCS** (ASTM D7012) and **point load** (D5731).
  - Unit: Pa; Is(50) in Pa.
  - Typical values: UCS ≈ k·Is(50), k about 20–25.
  - Sources: open rock-mechanics papers; mining has an uncalibrated card UCS = 22·Is50 ± 12 MPa for Is50 ∈ [1,10] MPa (`fmine-materials/src/cards.rs:213`).
  - Oracle/KAT: refuse "method-unspecified" strength as UCS (granite precedent); a k-factor card is Estimated.
- **Porosity / absorption proxies** (C127/C128 absorption; MIP; Iowa pore index).
  - Unit: fraction.
  - Sources: OPEN.
  - Oracle/KAT: open porosity ≤ total porosity; the Moreno "connected porosity" precedent is not total.
- **Freeze–thaw of aggregate / concrete** (AASHTO T103; ASTM C666 Procedure A/B; durability factor).
  - Unit: % loss or durability factor (%) at N cycles; axes: procedure, cycles.
  - Thresholds: state limits (OPEN).
  - Sources: OPEN.
  - Oracle/KAT: C666 A ≠ B (refusal); DF formula KAT (DF = P·N/M).
- **CoTE of aggregate / concrete** (Tex-428-A; AASHTO T336).
  - Unit: µε/°F or µε/°C → 1/K.
  - Sources: **TxDOT CoTE column (FACT; unit not printed in catalog)**.
  - Oracle/KAT: unit must be declared by the source or the claim refuses; HYPOTHESIS: values about 3.7–6.2 in the CRSQC are ×10⁻⁶/°F (test: Tex-428-A text).

Thresholds above are FACT[U]: they come from my knowledge of ASTM C33, AASHTO M323, C1778 and R80, not re-read this session. Two exceptions are verified this session: the TxDOT column definitions and the Item 3065 formula (the latter FACT[U], from a search snippet).

### 5.4 Data sources and licence posture

| Source | Content (status) | Licence posture (label) | Use |
|---|---|---|---|
| **TxDOT Concrete Rated Source Quality Catalog** (2026-06-30), `https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf` | Per source and facility: producer code, material code (e.g. 012 partly crushed siliceous gravel, 018 crushed limestone, 019 dolomite, 051 granite, 061 manufactured sand), RSLA, RSSM, RSMD, CA-RSAI, CoTE, FA-RSAI; about 204 rows; AQMP under Tex-499-A; ≥ 2 samplings per year (FACT, fetched) | State-agency publication with no copyright notice found in the extracted text (FACT: 0 "copyright" matches); numerical facts (OPEN: counsel; likely the `Attributed-Numerical-Facts-Only` posture) | **Tranche A1**: about 200 real, method-keyed, population-rated sources across lithology codes |
| TxDOT Bituminous RSQC | SAC, RSLA, RSSM (Mg, Tex-411-A), RSMD (Tex-461-A); ratings over the previous 2 years (FACT[U], search snippet; current URL returned 404) | as above | Tranche A1b; skid classification |
| FHWA LTPP InfoPave | TST_AG01/AG02 extracted-aggregate SG (AASHTO T85/T84 as modified, protocols P11/P12), AG04 gradation, AG05 fine-aggregate particle shape (FACT[U], via search of FHWA protocol pages) | U.S. Government work → `Work-of-the-US-Government-Public-Use-Permitted` (precedent: 110 packs) | Tranche A2: SG and gradation populations tied to pavement sections |
| USGS Mineral Commodity Summaries / Minerals Yearbook | Production by lithology: 70 % limestone/dolomite, 14 % granite, 6 % traprock, 6 % miscellaneous, 3 % sandstone/quartzite in 2025 (DR1:45; DR2:23) | U.S. Government | Weights for the synthetic-company lithology mix; no test properties |
| FHWA-RD-97-148 "User Guidelines for Waste and Byproduct Materials in Pavement Construction" | RCA, RAP and slag property ranges (FACT[U]) | U.S. Government | Tranche A3: secondary-material families |
| USBM RI 8507 (Siskind et al. 1980) | Blast-vibration damage criteria and scaled-distance data (FACT[U]) | U.S. Government | Blast card (§6) |
| NCHRP Reports 405 (1998), 539 (2005) (FACT[U] via search); 453, 557 (FACT[U], memory) | Aggregate test–performance relations; shape/texture/angularity | TRB copyright on reports (OPEN; facts only) | Correlation-card evidence; held-out validation sets |
| Other state DOT approved-source data (MnDOT, Iowa, Kansas, Virginia, Ohio …) | Varies (OPEN; not checked this session) | OPEN | Tranche A4 after a survey |
| Open-access journals (CC-BY: KONA, MDPI *Minerals*/*Materials*, Data in Brief) | Crusher and screen model fits, RCA properties, Austin/Whiten parameters (HYPOTHESIS: available; test: a targeted search with licence check per article) | CC-BY-4.0 (precedent: 46 + 13 packs) | Tranche A5: crusher/screen calibration cards |
| SEC EDGAR technical report summaries | Bond/JK testwork for metal mines (used upstream); aggregates TRS rarely contain test tables (OPEN) | Attributed numerical facts (Bond precedent) | Low priority |
| ASTM/AASHTO standards | Methods, thresholds, precision tables | **Copyrighted**: do not redistribute text or tables; method names and individual facts only (OPEN: counsel) | Method cards; precision cards |

### 5.5 Encoding uncertainty and inter-laboratory reproducibility

**FACT (gap).** The compiler's `absolute`/`relative` uncertainty is a half-width at a stated confidence for *the claim value* (`matdb_pack.rs:2131-2163`). ASTM precision statements are a different kind of number:
- 1s (standard deviation) or 1s% (CV) for single-operator repeatability (s_r) and multilaboratory reproducibility (s_R);
- d2s / d2s% acceptable-range limits for **two results** (≈ 2.83·s at 95 %).

**FACT[U] examples:**
- C131 (older editions, via secondary copies): single-operator 1s% = 2.0 % and d2s% = 5.7 %; multilaboratory d2s% = 12.7 % (so 1s% ≈ 4.5 %).
- D6928 calibration aggregate: mean 19.1 % with acceptance 17.5–20.7 %.

**DESIGN — the encoding:**
1. A **method-precision pack** per standard and edition, e.g. `astm-c131-c131m-20-precision`, with claims `repeatability-cv-single-operator` and `reproducibility-cv-multilab` (unit `1`). Its axes are `statistic_kind` (1s, 1s%, d2s, d2s%), `edition`, and `loss_range_lower/upper` (precision often varies with level). Uncertainty is `unstated` on the precision numbers themselves.
2. Each **test result** claim keeps its own `uncertainty unstated` unless the source reports one. The gym's *measurement model* (an FA layer, not matdb) samples a lab result as true value + lab bias(s_R² − s_r²) + repeat error(s_r²). This follows ASTM E691/E177 conventions (FACT[U]).
3. A *derived* per-result interval (for example ±1.96·s_R) may be emitted only as an FA-derived claim with observation text "derived from precision card X" and an `absolute … 0.95 1` record. It is Estimated and never presented as the lab's own uncertainty.
4. **Upstream ask (DESIGN):** a `statistic` field or a precision-statement profile (`method-precision-v1`), related to chemistry's UA-11 (per-parameter covariance) and UA-26 (machine-readable licence) (`franken_chemistry/…:5904`).

**DESIGN — agency rated values.** Keep the agency's statistic definition as observation text plus axes: `rating_window_years = 2`, `sampling_frequency_min_per_year = 2`, `rating_statistic_known = 0` unless Tex-499-A is read (OPEN). Never convert a rated value into a specimen value.

### 5.6 Oracle and known-answer tests per family

DESIGN. Every FA card family ships at least one test of each kind below, following the Bond and Austin precedents.

1. **Independent transcription.** Expected values are hard-coded in the test from the primary document, as in `mining_bond_sources.rs:83-91`.
2. **Textbook identity independent of the kernel:**
   - SG/absorption: Gsb(SSD) = Gsb(OD)(1+A).
   - C29 voids from C127 SG.
   - FM from C136.
   - C1252 voids from C128 Gsb.
   - Bond's law for crushing.
   - The D3042 stoichiometry: dissolving 1 g CaCO₃ consumes 2/100.0894 mol HCl, using the existing calcite molar mass. Insoluble residue = 1 − carbonate mass fraction for a pure two-phase sample.
   - Asphalt absorbed binder Pba = 100·Gb·(Gse − Gsb)/(Gsb·Gse) (FACT[U], Superpave volumetrics).
   - DF = P·N/M (C666).
   - TxDOT Item 3065 MgSO₄ estimate.
3. **Refusals:** method swaps (C131 ↔ C535, Na ↔ Mg, C1260 ↔ C1293, C666 A ↔ B, PSV ↔ BPN), unit-basis swaps (short ton vs metric tonne; µε/°F vs µε/°C), missing selectors, extrapolation beyond reported sieve sizes, and lithology relabelling (a limestone card queried as dolomite).
4. **Ordering and monotonicity:** percent passing non-increasing with decreasing sieve; F&E at 3:1 ≥ at 5:1; fractured faces ≥2 ≤ ≥1; loose ≤ rodded bulk density.
5. **Reference-material KATs:** the D6928 calibration aggregate (FACT[U]) and a gym "lab proficiency" check that the simulated lab reproduces stated s_r and s_R within e-process bounds (`fs-eproc`).
6. **Cross-source consistency HYPOTHESES** (flagged as tests, not cards). Example: across the TxDOT CRSQC, crushed limestone (code 018) has CA-RSAI ≤ 10 and siliceous gravel (012) has CA-RSAI ≥ 80. In the rows read: Alamo/Weir 018 → 3; Allen Keller/Molesworth 018 → 2; Alleyton 012 → 99/100. **Test:** across all rows; a violation flags transcription errors.

### 5.7 Phasing

DESIGN (TARGET numbers are proposals):

| Tranche | Content | Consumer that makes it "complete" | TARGET |
|---|---|---|---|
| A0 | Method cards (names, editions, units, axes) for the methods listed in §5.3, with **no copyrighted text** | a lint that every FA aggregate claim names a method card | about 25 method ids |
| A1 | TxDOT CRSQC 2026-06-30 transcription (and BRSQC when retrievable) | spec-check consumer: "source × product × spec → pass/refuse/indeterminate", with precision-aware indeterminate band | about 200 sources × 6 properties |
| A2 | LTPP extracted-aggregate SG and gradation | Superpave volumetric KAT (VMA, Pba) on LTPP sections | ≥ 1 full section end to end |
| A3 | RCA/RAP/slag families from FHWA-RD-97-148 | substitution consumer with explicit absorption and SG penalties | 3 families |
| A4 | Comminution calibrations for aggregate lithologies (crushing Wi, Ai, A×b, crusher/screen fits) from open literature | crusher+screen circuit through the existing triangular solver (HYPOTHESIS, finding 8) | 1 lithology end to end |
| A5 | Correlation cards (§6) fitted with `fs-dimine`-style Estimated power laws and held-out checks | gym cost and wear models | each card with held-out residuals |

---

## 6. (e) Gaps where FrankenSim cannot help: FA's own correlation cards

DESIGN. Each card is a `constitutive-v1`-shaped record in FA's `aggdb`: law id, version, parameters with units, validity box and source. It is evaluated by FA code and coloured Estimated, or "ModelledCalibrated" in mining's vocabulary only when a scored calibration exists. A card is never promoted by code verification (D6).

| Card (law id proposal) | Form (FACT[U] where it is a published relation) | Inputs → output | Validity axes | Why FrankenSim can't (FACT) |
|---|---|---|---|---|
| `agg-crusher-whiten-classification-v1` | C(d) = 0 (d<K1); 1 − ((K2−d)/(K2−K1))^K3 (K1≤d<K2); 1 (d≥K2); K1, K2 linear in CSS | CSS, feed PSD → product PSD (via breakage matrix) | crusher model, liner state, CSS range | no crusher model |
| `agg-crusher-breakage-t10-tn-v1` | t10 → tn family (JK "t-family" splines) | Ecs → B matrix | lithology, size | only t10 exists (`MINING_DROP_WEIGHT.md:63-66`) |
| `agg-screen-partition-v1` | e.g. Whiten efficiency curve, or a Karra-style capacity × efficiency | aperture, deck load, moisture → split | aperture, open area, moisture, load | only a cyclone partition (`separation.rs:27`) |
| `agg-screen-capacity-v1` | basic capacity × factors (VSMA/Karra) | area, aperture, % oversize, % half-size → t/h | deck, wet/dry | none; VSMA licence OPEN |
| `agg-bond-crushing-energy-v1` | W = 10·Wi_c(1/√P80 − 1/√F80) | Wi_c, F80, P80 → kWh/t | P80 ≫ 70 µm, crusher type | Bond card is ball-mill keyed and refuses its use for crushing |
| `agg-liner-wear-bond-ai-v1` | Bond (1963): crusher liner wear [lb/kWh] = (Ai + 0.22)/11 (FACT[U]) | Ai, energy → kg liner/kWh | dry crushing, steel type | Archard is caller-coefficient only (`fs-tribo/src/lib.rs:1978`) |
| `agg-screen-media-wear-v1` | empirical hours-to-replacement vs Ai, tonnage, media type | Ai, t, media → life | media (wire/PU/rubber) | none |
| `agg-blast-ppv-scaled-distance-v1` | PPV = K·(D/√W)^(−β), site-fitted (USBM RI 8507, FACT[U]) | D, charge/delay → PPV with prediction band | site, geology | none (`fs-aeroac` PPV is acoustic) |
| `agg-blast-fragmentation-kuzram-v1` | Kuz–Ram x50 and uniformity (FACT[U]) | burden, spacing, rock factor → F80 to primary crusher | rock factor range | none |
| `agg-slope-limit-equilibrium-v1` | Bishop simplified / infinite slope FS | c, φ, γ, geometry, pore pressure → FS | soil/rock class | no Mohr–Coulomb or limit-equilibrium analysis (`plastic/porous.rs:13`; `…FRANKENMINING.md:1941`) |
| `agg-dewatering-thiem-theis-v1` | Thiem/Theis/Dupuit drawdown, pit-inflow approximations | T, S, Q, r → drawdown, inflow | confined/unconfined | no groundwater (`liquid.rs:10-11`) |
| `agg-stockpile-geometry-v1` | cone/windrow volume from angle of repose θ: V = πh³/(3 tan²θ) | θ, h or base → volume, footprint | material, moisture | no granular model |
| `agg-segregation-index-v1` | empirical segregation vs drop height and PSD span | handling → gradation drift | product | none |
| `agg-settling-hindered-v1` | Stokes + Richardson–Zaki; pond residence | d, ρ, φ, Q → capture | particle Re | "no … settling" (`slurry.rs:3-7`) |
| `agg-wash-log-screw-classifier-v1` | removal efficiency of < 75 µm and clay vs water and energy | feed fines, MBV → product fines | equipment | none |
| `agg-conveyor-power-iso5048-v1` | P = (f·L·g·(m_load + m_belt…) + H·g·m_load)·v / η (FACT[U]) | L, H, t/h, v → kW | belt class | none |
| `agg-haul-rolling-resistance-v1` | RR % by surface condition; fuel = f(GVW, grade + RR) | road state → effective grade, fuel | surface | none |
| `agg-dryer-energy-v1` | Q = m·(cp·ΔT) + m_w·h_fg + losses | moisture, ΔT → fuel | burner/drum | water data exists; no dryer law |
| `agg-asphalt-binder-absorption-v1` | Pba from Gse/Gsb; VMA from Gmb, Gsb, Ps | volumetrics → binder demand | mix type | none |
| `agg-concrete-water-demand-v1` | water vs MSA, FM, shape (ACI 211-style; ACI copyright OPEN) | gradation/shape → water, cement | slump range | no aggregate axis on concrete cards |
| `agg-durability-proxies-v1` | correlations, e.g. Micro-Deval ↔ Mg soundness (TxDOT Item 3065 form), absorption ↔ freeze–thaw | MD, absorption → expected soundness/F-T class | state, lithology | none; fit with `fs-dimine` (Estimated) |
| `agg-ucs-from-point-load-v1` | UCS = k·Is(50) | Is50 → UCS | lithology | mining card exists only in `fmine` (lift pattern) |

---

## 7. (f) Keeping the FrankenSim posture honest

### 7.1 Postures

Mining names five postures (`…FRANKENMINING.md` §27): Consume, Subprocess, Lift, Oracle and Pattern. The table gives FA's choice for each FrankenSim part.

| FrankenSim part | FA posture (DESIGN) | Reason (FACT) |
|---|---|---|
| `xtask matdb-pack` compiler | **Subprocess**, at a pinned rev, in CI, for byte parity of FA-emitted TSV | the compiler owns format and licence decisions (`matdb_pack.rs:1-15`); a Cargo dependency needs nightly and a path asupersync |
| matdb TSV grammar | **Pattern + real format** (emit genuine TSV) | mining's JSON "v1" is not the TSV v1 (finding 13) |
| `fs-evidence` colour algebra (`color.rs`, `claim_class.rs`, `useful_bound.rs`) | **Lift** (mining already lifts these; unchanged since `20463525d`) | small, stable leaf files |
| `fs-rand` Philox | **Lift** (unchanged since mining's pin) | deterministic per-entity streams for the gym |
| comminution kernels (Bond, PBM uniformization, circuits) | **Oracle**: run the pinned example binaries in a sandbox as reference outputs for FA's own implementations; **Lift** only small pure functions if needed | very new code (added 2026-11-02…04); `fs-material` is 633k lines and ratchet-governed |
| `fs-eproc`, `fs-voi`, `fs-dimine`, `fs-robust` | **Analogue** (original FA code to the same idea; mining does this for fs-eproc, fs-robust, fs-tropical, fs-voi) | small crates; an algorithm is not a licence to copy |
| seed-v1 packs (granite, calcite, NBS thermochemistry, water) | **Consume by `UpstreamPackRef`** (pinned rev + compiled hash), never copy (chemistry §32 decision, `franken_chemistry/…:5774`) | copies drift |
| new aggregates packs | **Local sealed `aggdb`**, upstream-eligible flag computed; contribution only via owner | FrankenSim upstream menu; rule 3 |

### 7.2 Drift gates (DESIGN)

1. `GATE-AGG-FSIM-PIN`: one pinned frankensim rev in `franken-stack.lock`, carrying the posture and fallback for each row (mining format).
2. `GATE-AGG-FSIM-DRIFT` (quarterly, plus on demand), with three checks:
   - (a) for each lifted or oracle file, compare blob ids pinned vs `main`. A dry run at HEAD gives mining 4 changed out of 14 (FACT).
   - (b) compare `MATDB_PACK_COMPILER_SEMANTICS_VERSION` (13 at HEAD) and the accepted manifest headers (v1–v9).
   - (c) re-run the **fact checks** this report depends on: zero aggregate test methods in matdb; Validated has no admission path; uncertainty census; maturity table.

   Mining's stale "no Bingham" and "no rock bundles" facts show why (c) matters.
3. `GATE-AGG-PARITY`: every FA TSV pack compiles under the pinned xtask (subprocess). FA's own reader must produce identical claim ids and values (chemistry C021/C022 precedent).
4. `GATE-AGG-LICENSE`: a machine-readable tier on every FA pack (T-OPEN for US federal or CC-BY, T-FACTS for attributed facts, T-QUARANTINE for unclear rights). Packs in the quarantine tier never export (chemistry tiers, `franken_chemistry/…:215, 2609`).
5. `GATE-AGG-NO-PROMOTION`: no FA output that depends on a FrankenSim matdb answer may carry a colour above Estimated. This holds until FrankenSim ships the "typed anchored-source receipt" (`color.rs:728-735`) **and** FA records an L4-style external validation.
6. `GATE-AGG-FALSE-FRIEND`: a lint against known false-friend keys (`surface_soundness`, acoustic `peak particle velocity`, `fs-lattice`, the cyclone classifier as a screen, the ball-mill Wi as crushing, mineral density as bulk SG).
7. `GATE-AGG-UNSTATED-RATCHET`: the count of FA claims with `unstated` uncertainty is recorded and may only fall when precision cards land.

### 7.3 Upstream contribution protocol (DESIGN)

- **Scope:** only "card data" and "oracle tests for existing leaf laws" (`AGENTS.md:262-265`). No new `*Error`, `*Candidate`, trait or `*_with_*` in `fs-material`.
- **Route:** through the owner, as a pack + guide + compiled test patch. Patches that cannot be compiled are sent as `format-patch` marked UNCOMPILED (rule 3). Never written by FA agents directly into `frankensim/data/matdb` (chemistry NONGOAL-05).
- **First five candidates:**
  1. TxDOT CRSQC subset (data only; queries and refusals as the consumer, like the granite catalog test);
  2. one limestone and one traprock rock card with method-keyed SG/absorption/LA (if an open source with test methods is found);
  3. a D3042 stoichiometry oracle test on existing calcite packs;
  4. an open-access Bond *crushing* Wi dataset, paired with an upstream *ask* for a crushing-keyed resolver;
  5. the Whiten-on-circuit HYPOTHESIS test as an oracle test of the existing triangular solver.
- **Upstream asks** (all OPEN): a `method-precision-v1` profile or statistic field; a typed aggregate test context modelled on `HardnessTestContext`; a machine-readable licence id (chemistry UA-26); a namespaced directory (`agg-v1/`, cf. chemistry UA-28); per-parameter uncertainty for `constitutive-v1` (cf. UA-11); a screen partition law id.

### 7.4 Typed test context: why not yet

**FACT.** Adding a typed aggregate test context means changing `fs-matdb`, a product-boundary crate governed by `schema-policy.json` (forestry R3 §8; not re-verified, FACT[U]). It would also add a manifest version, as hardness did with v4 (`matdb_pack.rs:111`).

**DESIGN.** Use method-keyed names plus selector axes now (zero schema change); propose the typed context as an ask once the FA corpus exists.

---

## 8. Implications for FrankenAggregates: concrete DESIGN proposals

1. **D-1 `aggdb` corpus.** A local, sealed corpus in genuine FrankenSim TSV grammar: `data/aggdb/{methods,sources,lithologies,secondary,comminution,correlations}/<pack>/`. Corpus seal and full 32-byte receipt hashes. An upstream-eligibility flag per pack.
2. **D-2 four-identity model.** Mineral ≠ lithology ≠ source/facility/bench ≠ product@sampling-point. Every claim names exactly one of these (§5.1). Producer code and material code (TxDOT style) are first-class axes.
3. **D-3 method cards (A0) before data.** About 25 method ids with editions, units and required axes, and no standard text.
4. **D-4 precision-aware spec checks.** A spec decision is a three-valued output: pass / fail / indeterminate within the reproducibility band. For example, an LA result of 39 % against a 40 % limit with s_R ≈ 4.5 % of value → indeterminate (FACT[U] precision). The gym scores agents on correct handling of indeterminate, not on a binary.
5. **D-5 simulated lab as a measurement model.** The gym's lab draws results from a calibrated generator (true value per bench + lab bias + repeat error from precision cards). Its outputs are typed `SimulatedObservation` and can never enter `fs-assimilate`-style updates as primary observations. This is the kitchen "No-Simulation-Overwriting-Observation" pattern (forestry R3 §8, FACT[U] here).
6. **D-6 crusher/screen circuit = existing algebra + FA cards.** Implement FA's own triangular circuit solver as an *analogue* of `ClosedGrindingCircuit`. Use FrankenSim's pinned example outputs as oracles. Run the Whiten mapping test (finding 8) first.
7. **D-7 Bond-family discipline.** Separate keys for ball-mill Wi, crushing Wi, rod-mill Wi and Ai, each with a mass basis. Using one key for another is a refusal.
8. **D-8 correlation cards (§6)** carry validity boxes, a fitted-vs-published flag and held-out residuals. They are fitted with an `fs-dimine`-like Estimated power-law fitter that refuses extrapolation.
9. **D-9 anytime-valid QC.** Gradation and spec monitoring use e-processes (an `fs-eproc` analogue), so that agents may peek continuously without inflating false-alarm rates. Combine with VOI (an `fs-voi` analogue) for deciding when to re-test a bench or source.
10. **D-10 spatial property fields.** Bench and face properties are KL random fields (`fs-uq` pattern) conditioned on drilling and lab data. Geostatistics come from franken_mining's `fmine-geostat` pattern, not FrankenSim.
11. **D-11 no Cargo dependency on frankensim in v1.** Revisit only after a re-convergence gate: stable toolchain or a nightly accepted by FA, an asupersync version match, and a clean workspace check at the pin (mining's `GATE-FSIM-RECONV`, forestry R3 §6.1, FACT[U]).
12. **D-12 franken_accounting linkage.** Wear-part consumption (liners, screen media) computed from correlation cards is an *estimate* that posts to accounting only as a forecast or accrual. Actual consumption comes from FA's operational ledger. A model output never becomes a book-of-record quantity.
13. **D-13 TxDOT tranche first.** Transcribe CRSQC 2026-06-30 by hand-verified extraction:
    - two independent transcriptions;
    - the lithology-consistency HYPOTHESIS test;
    - CoTE unit OPEN until Tex-428-A is read;
    - the FA-RSAI legend typo recorded as a source erratum.
14. **D-14 per-agent honesty.** In the gym, a "DOT-qualified source" state can be granted only by the simulated agency process (sampling frequency, rating window), never by an agent writing a test result.

---

## 9. Risks, traps and OPEN questions

**Traps (FACT unless noted)**
- **T-1 false friends:**
  - `surface_soundness` (particleboard, MPa) is not C88;
  - "peak particle velocity" in `fs-aeroac` is acoustic;
  - `fs-lattice` is infill optimization;
  - the Rosin–Rammler classifier is a cyclone card;
  - "conveyor" is kitchen code;
  - `rolling_loss` is sphere contact;
  - the Austin quartz is *ground* quartz at 0.15–0.85 mm, not rock;
  - the granite "compressive strength" is method-unspecified;
  - calcite and dolomite densities are mineral, not rock;
  - the CFAST concrete is a model input, not a specimen.
- **T-2 basis traps:** metric vs short ton (`WorkIndexMassBasis`); µε/°F vs µε/°C (TxDOT CoTE unit unprinted); Na vs Mg sulfate; LA grading and revolutions; % by mass vs % by count (D4791); dry-sieve vs washed fines.
- **T-3 statistic traps:** an agency "rated value" (two-year window) is not a specimen result; a d2s is not a confidence half-width; an ASTM precision number varies with result level and edition.
- **T-4 source erratum:** the CRSQC legend defines "FA - RSAI = Coarse Aggregate Rated Source Acid Insoluble" (p.4). Rows marked `*` require project testing.
- **T-5 drift:** sibling FACTs go stale within weeks (finding 14). This report's own FACTs are pinned to `1db0c11699`.
- **T-6 licence:** licence text is free-form and unchecked beyond non-emptiness. Standards' copyright and state-agency rights are counsel questions.
- **T-7 colour inflation:** a citation-bearing handbook value looks authoritative but is Estimated with infinite dispersion when uncertainty is unstated.
- **T-8 adversarial-agent hash risk:** the 8-byte provenance prefix (FACT: `query.rs:1990-1992`; chemistry rates a forgery at about 2³² work, `franken_chemistry/…:1319`).
- **T-9 maturity confusion:** comminution has strong tests but **no registered maturity**. Calling it "verified" in user prose is barred until registered (L2) and validated (L4).

**OPEN**
- O-1 Will the owner accept aggregates packs upstream, and in which directory (`seed-v1/` vs a namespaced `agg-v1/`)? Chemistry's analogous ask is UA-28.
- O-2 Is a crushing-keyed Bond resolver "card data + adapter" (accepted now) or new capability (deferred)?
- O-3 Counsel: TxDOT catalogue reuse; ASTM/AASHTO precision and threshold facts; TRB reports.
- O-4 CoTE unit in the CRSQC and the exact Tex-499-A rating statistic (mean? percentile? n?).
- O-5 The current URL of the TxDOT BRSQC (the 2026 link 404'd on 2026-11-28).
- O-6 Which open datasets give Bond crushing Wi, Ai and A×b for U.S. aggregate lithologies (USBM/OSTI/NTRS reports? CC-BY papers?).
- O-7 Whether FrankenSim will add Mohr–Coulomb/Hoek–Brown (a mining upstream ask) before FA needs slope stability, or whether FA should consume mining's in-house limit equilibrium.
- O-8 Does `fs-geocon::volume_certified` accept a chart built from a stockpile scan at survey scale (the 256³-cell cap is FACT[U] from forestry R3)?
- O-9 Whether `constitutive-v1` law ids for FA correlations should be registered upstream (runtime registry) or stay FA-only. They need a runtime evaluator to be meaningful upstream.

---

## 10. Evidence rows

| tmp-id | statement | anchor | label |
|---|---|---|---|
| E01 | seed-v1 has 923 tracked entries at HEAD | `git ls-tree --name-only 1db0c11699 data/matdb/seed-v1/ \| wc -l` = 923 | FACT |
| E02 | 873 of them are pack directories, each with a manifest.tsv | `git ls-tree -d … \| wc -l` = 873; `grep -c manifest.tsv$` = 873 @ fs@1db0c116 | FACT |
| E03 | The other 50 entries are 49 .md guides plus `instrument-axis-convention.tsv` | `git ls-tree` non-tree entries @ fs@1db0c116 | FACT |
| E04 | seed-v1 holds 6,397 claims: 5,611 scalar, 746 curve, 37 sample, 3 surface2d | awk row-kind count over `seed-v1/*/*.tsv` @ fs@1db0c116 | FACT |
| E05 | 6,218 of 6,397 uncertainty rows (97.2 %) are `unstated`; 172 absolute; 5 relative | awk count of `uncertainty` field 3 @ fs@1db0c116 | FACT |
| E06 | 3,854 of 6,397 claims carry at least one `*known*` validity axis fixed at [0,0] | awk count @ fs@1db0c116 | FACT |
| E07 | Manifest headers: v1 228, v3 637, v5 3, v6 1, v9 4 | first-line count of `seed-v1/*/manifest.tsv` @ fs@1db0c116 | FACT |
| E08 | seed-v1 has 0 constitutive-v1 and 0 kinetics-v1 packs; kitchen-v1 has 116 constitutive-v1 manifests | grep of manifests @ fs@1db0c116 | FACT |
| E09 | No ASTM/AASHTO aggregate test method (C131, C535, C88, C127, C128, C136, C117, C29, C1260, C1293, C1252, D4791, D2419, D6928, D3042, D5821, T96, T327) appears anywhere in data/matdb | `grep -rhoE` over `data/matdb` @ fs@1db0c116 (no matches) | FACT |
| E10 | The only "soundness" in matdb is particleboard `surface_soundness` in MPa | `seed-v1/egger-p5-particleboard-18mm-2026/properties.tsv` @ fs@1db0c116 | FACT |
| E11 | The expansion plan lists asphalt, sand, gravel, clay/soil, granite and limestone as "No dedicated bulk bundles", priority B–C, high effort | `docs/MATERIAL_DATA_EXPANSION_PLAN.md:316` @ fs@1db0c116 | FACT |
| E12 | The granite pack requires `source_test_method_known=0` for its strength claim | `seed-v1/granite-jining-chen-yin-2024/properties.tsv:47` @ fs@1db0c116 | FACT |
| E13 | Granite compressive strength is stored as 156270000 Pa under property `compressive_strength_method_unspecified` | `granite-…/properties.tsv:40`; `manifest.tsv:11` @ fs@1db0c116 | FACT |
| E14 | The granite test refuses `uniaxial-compressive-strength` and `young-modulus-static` queries | `xtask/tests/material_catalog_expansion/solders_minerals.rs:528-543` @ fs@1db0c116 | FACT |
| E15 | Dolomite mineral measured density 2.86 g/cm³ "does not identify a dolostone, limestone aggregate…" | `seed-v1/dolomite-handbook-mineralogy-reference/properties.tsv:2-4` @ fs@1db0c116 | FACT |
| E16 | Calcite crystal pack: "No limestone, marble, cement, aggregate porosity or crystal failure law is inferred" | `seed-v1/calcite-caco3-crystran-reference/properties.tsv:2` @ fs@1db0c116 | FACT |
| E17 | NISTIR 6475 Mixture IV used coarse limestone aggregate 854 kg/m³, w/c 0.57, and reports 51.9 MPa for ST-IV-25-1 | `seed-v1/concrete-nsc-mix-iv-nistir6475/properties.tsv:2-3` @ fs@1db0c116 | FACT |
| E18 | The CFAST normal-weight concrete row is "a CFAST textbook/model input, not a measured specimen" (1.75 W/m/K, 1000 J/kg/K, 2200 kg/m³) | `seed-v1/concrete-normalweight-cfast-sp1041/properties.tsv:3` @ fs@1db0c116 | FACT |
| E19 | Quikrete 5000 fresh density 2242.5 kg/m³ is an ASTM C138 fresh value; 28-d strength 34.4 MPa per C39 | `seed-v1/quikrete-5000-concrete-1007-2022/properties.tsv:3-4` @ fs@1db0c116 | FACT |
| E20 | The compiler accepts manifest headers v1–v9 | `xtask/src/matdb_pack.rs:108-116` @ fs@1db0c116 | FACT |
| E21 | A redistribution record other than `permitted` is refused | `xtask/src/matdb_pack.rs:1221-1227` @ fs@1db0c116 | FACT |
| E22 | Uncertainty kinds are only `unstated`, `absolute`, `relative` | `xtask/src/matdb_pack.rs:2131-2163` @ fs@1db0c116 | FACT |
| E23 | Confidence must be strictly between zero and one | `xtask/src/matdb_pack.rs:2985` @ fs@1db0c116 | FACT |
| E24 | Compiler semantics version is 13 | `xtask/src/matdb_pack.rs:107` @ fs@1db0c116 | FACT |
| E25 | The store refuses only empty licence or redistribution text (no allowlist) | `crates/fs-matdb-store/src/lib.rs:1007-1060` @ fs@1db0c116 | FACT |
| E26 | 461 packs use the `Attributed-Numerical-Facts-Only-No-Source-Document-License` string | awk tally of `license` records @ fs@1db0c116 | FACT |
| E27 | 110 packs use `Work-of-the-US-Government-Public-Use-Permitted` | same tally @ fs@1db0c116 | FACT |
| E28 | `material_answer` always sets a non-empty model card list | `crates/fs-matdb/src/query.rs:1971-1986` @ fs@1db0c116 | FACT |
| E29 | `color_of` gives Estimated for any carded ModelEvidence; Validated awaits "a future typed anchored-source receipt" | `crates/fs-evidence/src/color.rs:728-735` @ fs@1db0c116 | FACT |
| E30 | `Unstated` uncertainty maps to `NumericalCertificate::no_claim()` | `crates/fs-matdb/src/query.rs:1478-1486` @ fs@1db0c116 | FACT |
| E31 | A hardness query must name the complete test, not only its scale | `crates/fs-matdb/src/lib.rs:143` @ fs@1db0c116 | FACT |
| E32 | `constitutive-v1` rows are model / parameter / validity, and "the runtime registry owns parameter physics" | `xtask/src/matdb_pack/constitutive.rs:1-13` @ fs@1db0c116 | FACT |
| E33 | capability-maturity.json has 27 capabilities: 17 at L2, 10 at L1 | parsed `capability-maturity.json` @ fs@1db0c116 | FACT |
| E34 | The maturity note says nothing is L4 or L5 because no external V&V corpus exists | `capability-maturity.json:4` @ fs@1db0c116 | FACT |
| E35 | `thermal.conduction-solve` was demoted L3→L2 on 2026-11-24 | `capability-maturity.json` promotion_events @ fs@1db0c116 | FACT |
| E36 | L4 is the first level at which "validated" may appear in user prose | `docs/MATURITY_LEVELS.md:74` @ fs@1db0c116 | FACT |
| E37 | Neither matdb nor comminution has its own capability-maturity entry | grep of `capability-maturity.json` @ fs@1db0c116 | FACT |
| E38 | Upstream accepted work until Component v1: compile repairs, Components, adapters, kernel slices, card data, oracle tests | `AGENTS.md:262-265` @ fs@1db0c116 | FACT |
| E39 | The Component contract is still v0 | `crates/fs-ports/CONTRACT.md:99` @ fs@1db0c116 | FACT |
| E40 | Enumeration ratchet caps fs-material errors at 303 and traits at 62 | `enumeration-ratchet.json` @ fs@1db0c116 | FACT |
| E41 | Uncompiled Rust source may not land on main; it goes as an UNCOMPILED patch | `AGENTS.md:283-297` @ fs@1db0c116 | FACT |
| E42 | The toolchain is nightly-2026-07-06 and fs-qty uses `generic_const_exprs` | `rust-toolchain.toml`; `crates/fs-qty/src/lib.rs:20` @ fs@1db0c116 | FACT |
| E43 | FrankenSim depends on asupersync by path `../asupersync`, whose working tree is version 0.7.0 | `Cargo.toml:201` @ fs@1db0c116; `asupersync/Cargo.toml` working tree 2026-11-28 | FACT |
| E44 | The Bond card refuses P80 below 70 µm | `crates/fs-material/src/comminution.rs:11,68,199` @ fs@1db0c116 | FACT |
| E45 | The Bond work-index key is ball-mill specific (`bond-ball-mill-work-index-metric-tonne` / `-short-ton`) | `crates/fs-material/src/comminution/source.rs:28-35` @ fs@1db0c116 | FACT |
| E46 | `resolve_bond_ball_mill` takes an explicit `BondSizeDomain` | `comminution/source.rs:143`; `MINING_BOND_WORK_INDEX.md:32-35` @ fs@1db0c116 | FACT |
| E47 | The Joanna pack has 20 claims over 5 observations, e.g. Comp 1 Wi 12.6 kW*h/Mg | `seed-v1/joanna-hosco-sgs-bond-2011/properties.tsv:7`; `xtask/tests/mining_bond_sources.rs:49-50` @ fs@1db0c116 | FACT |
| E48 | The Bond test checks the card against an independent textbook expression 10·Wi(1/√P − 1/√F) | `xtask/tests/mining_bond_sources.rs:130-135` @ fs@1db0c116 | FACT |
| E49 | The JK drop-weight b is converted from (kWh/t)⁻¹ to kg/J via 3600 J/kg per kWh/t | `seed-v1/MINING_DROP_WEIGHT.md:25-28` @ fs@1db0c116 | FACT |
| E50 | `resolve_jk_drop_weight` exists and `energy_for_t10` refuses targets ≥ A | `comminution/drop_weight.rs:223,264`; `MINING_DROP_WEIGHT.md:58-61` @ fs@1db0c116 | FACT |
| E51 | The Austin pack supplies 3 calibrations and 24 claims over six sieve classes 0.850–0.150 mm | `seed-v1/MINING_AUSTIN_GRINDING.md:3-6,25-28` @ fs@1db0c116 | FACT |
| E52 | The PBM uses Poisson uniformization with L1 error ≤ twice the Poisson tail | `crates/fs-material/src/comminution/kinetics.rs:10-16` @ fs@1db0c116 | FACT |
| E53 | `time_to_target` inverts the PBM for a cumulative target and returns no time on ambiguity or exhausted budget | `comminution/kinetics/target.rs:170`; `MINING_AUSTIN_GRINDING.md:91-100` @ fs@1db0c116 | FACT |
| E54 | The closed circuit solves x = f + s·diag(r)·B·x triangularly, with no fixed-point iteration | `crates/fs-material/src/comminution/circuit.rs:1-12` @ fs@1db0c116 | FACT |
| E55 | Continuous-circuit example: full return at 10 kg/s fresh feed gives 33.333333333 kg/s mill feed and 333.333333333 kg hold-up | `seed-v1/MINING_CONTINUOUS_GRINDING_CIRCUIT.md:50-53` @ fs@1db0c116 | FACT |
| E56 | The only classifier law id is `rosin-rammler-water-bypass-classifier` (a cyclone partition) | `crates/fs-material/src/separation.rs:1-27` @ fs@1db0c116 | FACT |
| E57 | The per-pass breakage card admits at most 128 size classes | `crates/fs-material/src/comminution/breakage.rs:22` @ fs@1db0c116 | FACT |
| E58 | No crusher, screen-efficiency, crushing work index or abrasion-index code exists in crates | grep `crusher\|crushing work index\|abrasion index` over `crates/*/src` @ fs@1db0c116 (only "crushing" in brittle/foam senses) | FACT |
| E59 | No granular/DEM/repose/hopper/Janssen/stockpile code exists; "granular" and "Janssen" hits are unrelated | grep over `crates/*/src` @ fs@1db0c116 | FACT |
| E60 | `fs-aeroac` "peak particle velocity" is an acoustic observable | `crates/fs-aeroac/src/observation.rs:57` @ fs@1db0c116 | FACT |
| E61 | Deshpande–Fleck porous plasticity "is not an asymmetric soil cap" | `crates/fs-material/src/plastic/porous.rs:13` @ fs@1db0c116 | FACT |
| E62 | The wet-liquid branch is "not … a Richards solver"; saturation is prescribed | `crates/fs-material/src/porous/wet/liquid.rs:10-11` @ fs@1db0c116 | FACT |
| E63 | fs-porous is 1D [S] (3D [F] opt-in), with HACCP no-claims | `crates/fs-porous/CONTRACT.md:214-230` @ fs@1db0c116 | FACT |
| E64 | The slurry module has "no … settling" | `crates/fs-material/src/slurry.rs:3-7` @ fs@1db0c116 | FACT |
| E65 | fs-material slurry has Herschel–Bulkley/Bingham laminar pipe rheology | `crates/fs-material/src/slurry.rs:36` @ fs@1db0c116 | FACT |
| E66 | fs-lbm has regularized Herschel–Bulkley rheology, added 2026-11-02 | `crates/fs-lbm/src/rheology.rs:97`; commit `6cf66ee60e` | FACT |
| E67 | fs-tribo Archard law takes a caller-supplied coefficient with no calibration claim | `crates/fs-tribo/src/lib.rs:1978-1980` @ fs@1db0c116 | FACT |
| E68 | fs-dimine fits power laws by log-linear least squares, Estimated colour, refusing extrapolation | `crates/fs-dimine/src/lib.rs:1-23` @ fs@1db0c116 | FACT |
| E69 | fs-lattice is lattice/infill optimization (L4), not lattice statistics | `crates/fs-lattice/src/lib.rs:1-14` @ fs@1db0c116 | FACT |
| E70 | fs-system exposes `step(dt_max_s, cx)`; fs-ledger exposes `fork` | `crates/fs-system/src/system.rs:4650`; `crates/fs-ledger/src/travel.rs:410` @ fs@1db0c116 | FACT |
| E71 | fs-geocon offers `volume_certified`, a rigorous volume enclosure | `crates/fs-geocon/src/lib.rs:25` @ fs@1db0c116 | FACT |
| E72 | D6: correlation predictions are never promoted by code verification alone | `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:244-251` @ fs@1db0c116 | FACT |
| E73 | "A source citation alone does not automatically make a handbook value Validated" | `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1805-1807` @ fs@1db0c116 | FACT |
| E74 | Field monitoring alone cannot support Validated | `docs/EVIDENCE_PORTFOLIO_DOCTRINE.md:73` @ fs@1db0c116 | FACT |
| E75 | The comminution module did not exist at mining's pin; it was first added 2026-11-02 | `git cat-file -e 20463525d:crates/fs-material/src/comminution.rs` fails; commit `6454d962fe` | FACT |
| E76 | The Bond source pack, resolver and test landed in frankensim commit `197a837fca` on 2026-11-03 | `git show 197a837fca` | FACT |
| E77 | The granite pack was added 2026-10-28 in `8458a5ae38` | `git log --diff-filter=A` @ fs@1db0c116 | FACT |
| E78 | HEAD is 10,907 commits after mining's frankensim pin | `git rev-list --count 20463525d..1db0c11699` | FACT |
| E79 | Mining pins frankensim at `20463525d9` with posture `lift` and fallback KILL-3 | `franken_mining/franken-stack.lock:22-29` @ fm@f3134cb2 | FACT |
| E80 | Mining's lifts.toml has 14 `[[lift]]` and 5 `[[analogue]]` rows | `franken_mining/registries/lifts.toml` @ fm@f3134cb2 | FACT |
| E81 | 4 of the 14 lifted sources changed between the pin and HEAD (det.rs; fs-sparse lib/direct/precond) | blob-id comparison `git rev-parse 20463525d:<p>` vs `1db0c11699:<p>` | FACT |
| E82 | The mining plan states the matdb seed has no rock, ore, soil or tailings bundles | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1910` @ fm@f3134cb2 | FACT |
| E83 | The mining plan states fs-lbm has no Bingham/Herschel–Bulkley | `…FRANKENMINING.md:1942` @ fm@f3134cb2 | FACT |
| E84 | fmine-materials renders JSON with `"schema":"frankensim.matdb-manifest.v1"` | `franken_mining/crates/fmine-materials/src/corpus.rs:21,229-240` @ fm@f3134cb2 | FACT |
| E85 | Mining's UCS card is 22·Is50 ± 12 MPa for Is50 ∈ [1,10] MPa, uncalibrated | `franken_mining/crates/fmine-materials/src/cards.rs:213` @ fm@f3134cb2 | FACT |
| E86 | The chemistry plan forbids writing under `frankensim/data/matdb` (NONGOAL-05) | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:676` (working tree 2026-11-28) | FACT |
| E87 | The chemistry plan emits FrankenSim TSV and checks parity with the pinned xtask | `franken_chemistry/…:5775` (working tree 2026-11-28) | FACT |
| E88 | The chemistry plan asks upstream for a machine-readable licence id (UA-26) | `franken_chemistry/…:5904` (working tree 2026-11-28) | FACT |
| E89 | The TxDOT CRSQC is dated June 30, 2026, and is run under Tex-499-A (AQMP) | TxDOT CRSQC p.1 (fetched 2026-11-28) | FACT |
| E90 | CRSQC sources are sampled at least twice a year and the catalogue is published bi-annually | TxDOT CRSQC p.1 | FACT |
| E91 | CRSQC columns are RSLA, RSSM, RSMD, CA-RSAI, CoTE, FA-RSAI | TxDOT CRSQC p.4-5 legend and Table 1 | FACT |
| E92 | The CRSQC legend defines FA-RSAI as "Coarse Aggregate Rated Source Acid Insoluble" (an apparent erratum) | TxDOT CRSQC p.4 | FACT |
| E93 | CRSQC example row: Alamo Concrete, Weir, 1424603, material 018/061, RSLA 34, RSSM 19*, RSMD 24, CA-RSAI 3, CoTE 4.4 | TxDOT CRSQC Table 1 p.5 | FACT |
| E94 | The CRSQC contains about 204 producer-code rows | count of lines with 7-digit codes in extracted text (approximate) | FACT |
| E95 | TxDOT BRSQC legend: SAC, RSLA, RSSM, RSMD; Tex-410-A LA, Tex-411-A Mg soundness | web search snippet of TxDOT BRSQC (2025 edition) | FACT[U] |
| E96 | TxDOT Item 3065 estimates MgSO₄ loss as RSSM × MD/RSMD, with project testing if RSSM > 15 | web search snippet of TxDOT SS3065 | FACT[U] |
| E97 | C131 (older editions): single-operator CV 2.0 % (d2s 5.7 %), multilab d2s 12.7 % | secondary copies of ASTM C131-03/-06 via search | FACT[U] |
| E98 | D6928 calibration aggregate: mean 19.1 % loss, acceptance 17.5–20.7 % | ASTM D6928-03 copy via search | FACT[U] |
| E99 | USGS 2025 crushed stone is about 70 % limestone/dolomite, 14 % granite, 6 % traprock, 3 % sandstone/quartzite | DR1:45; DR2:23 | FACT[U] |
| E100 | FHWA notes RCA has higher absorption and lower specific gravity than conventional aggregate | DR1:212 | FACT[U] |
