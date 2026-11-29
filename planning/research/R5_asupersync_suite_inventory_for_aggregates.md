# R5: asupersync and the Franken suite, an inventory for FrankenAggregates

**Date.** 2026-11-28.

**Scope.** This is a read-only survey of asupersync and the sibling repos FrankenAggregates could consume, lift, run as a subprocess, use as an oracle, copy as a pattern, or avoid. Nothing outside `franken_aggregates/planning/research/` was modified. No build or test ran in any sibling repo.

**Method.**
- Manifests, lockfiles, source, READMEs and plans were read at the pinned commits. For franken_accounting, whose working tree had moved on, files were read with `git show 455fd0fd:<path>`.
- Every commit was recorded with `git -C <repo> log -1`.
- crates.io was queried at `https://crates.io/api/v1/crates/<name>` and `/<name>/<ver>/dependencies` on 2026-11-28, with a generic research user agent.
- Three read-only reader agents inventoried franken_networkx, frankenscipy and four domain siblings. I re-checked their load-bearing claims against the source. Claims I did not re-check are labelled `FACT[U]`.

**Starting point.** `franken_forestry/planning/research/R5_asupersync_and_franken_suite_inventory.md` (2026-11-27). Where this report contradicts it, this report was checked at the commits listed below.

## Labels

| Label | Meaning |
|---|---|
| **FACT** | I verified it myself in source, a manifest, a lockfile, git output or a crates.io API response. The anchor is given. |
| **FACT[U]** | Stated by the upstream repo's own README or plan, or reported by a reader agent with an anchor, and not independently re-verified by me. |
| **DESIGN** | A proposal for FrankenAggregates. |
| **HYPOTHESIS** | A claim to be tested; the test is named. |
| **TARGET** | A goal value. |
| **OPEN** | An unresolved question. |

**Anchor format.** `repo/path:line @ commit`. Non-git repos are cited as "working tree 2026-11-28". crates.io facts are cited as `crates.io:<crate>[/<ver>]`, queried on 2026-11-28.

## 0. Commits read

**Pinned commit = observed HEAD** (FACT, `git log -1`): asupersync 22b64e628 (2026-11-27; `git describe` gives `v0.7.0-231-g22b64e628`, so HEAD is 231 commits past the tag that crates.io 0.7.0 was cut from); frankensim 1db0c11699; franken_mining f3134cb2; franken_networkx 16d42659c; frankenscipy f16c708bc; frankensqlite 17176dfe4; frankentui 0cfce8dd; fastmcp_rust 83e91863 (2026-11-22); franken_drone_geometry_reconstruction db45703 (2026-10-26).

**Exception** (FACT): franken_accounting HEAD is **a9b50b3e**, one commit past the 455fd0fd pin. All FA facts below were read at 455fd0fd.

**Other repos** (FACT, `git -C <repo> log -1 --format='%h %cs'`):

| Repo | HEAD | Repo | HEAD |
|---|---|---|---|
| frankengraphdb | 2be9e1312 (2026-11-25) | franken_ocr | 8af3e325 (2026-11-08) |
| frankensearch | 59e8cb14 (2026-11-28) | franken_nlp | 583cb0ac (2026-11-27) |
| franken_numpy | 9e586244 (2026-11-27) | franken_markdown | 3f490dbd (2026-11-27) |
| frankenpandas | 472ee911e (2026-11-27) | franken_distributor | 02222df (2026-11-28; dirty tree, another agent active) |
| frankenjax | fa93fb77 (2026-10-26; 0 commits since 2026-11-01) | franken_trends | c767d8a (2026-11-26) |
| frankensympy | 37bcbb61 (2026-11-27) | mcp_agent_mail / _rust | 0c5ee1f (2026-11-22) / a6f3a33f (2026-11-27) |
| frankentorch | ca6b730a (2026-11-27) | beads_rust / beads_viewer / ntm | 0dcfa2bd / 6c679b2b / ee76f24b |
| sec_full_text_search_api | a329272 (2026-03-21) | smartedgar_mcp | f09f716e (2026-11-01) |

**Not git repos** (working tree 2026-11-28): franken_railroads, franken_forestry, franken_chemistry, franken_oil_refining, franken_pipelines and franken_concrete. None has a `Cargo.toml` (FACT).

---

## 1. Executive summary

These are the eighteen findings that matter most for decisions.

1. **The crates.io suite and the source-tree suite sit on different asupersync minors.**
   - Every published suite crate that needs a runtime requires asupersync 0.6.x:
     - fsqlite 0.5.1 and fsqlite-core 0.5.1 require `^0.6.2`, and fsqlite-core's dependency is non-optional;
     - fastmcp-rust 0.14.0 requires `=0.6.2`;
     - frankensearch 0.8.0 requires `^0.6.2`.
     (FACT, `crates.io:fsqlite/0.5.1`, `fsqlite-core/0.5.1`, `fastmcp-rust/0.14.0`, `frankensearch/0.8.0` dependencies.)
   - The repos at HEAD resolve 0.7.0: frankensqlite moved on 2026-11-27 in commit `2fd94f0f7`, and frankentui, frankenscipy, franken_networkx, franken_numpy, frankenpandas and frankentorch resolve 0.7.0 too (FACT, §2.2 table).
   - A FrankenAggregates graph that takes asupersync `=0.7.0` plus crates.io fsqlite therefore links two runtimes. No `[patch]` can fold `^0.6.2` onto 0.7.0 (FACT[U], `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:6992`, working tree 2026-11-28).

2. **Mining's "consume, never fork" is still close to "consume nothing" for the runtime.**
   - `franken-stack.lock` lists 15 foundations (FACT, `franken_mining/franken-stack.lock:11-155 @ f3134cb2`).
   - Only fsqlite `=0.5.1` is a direct dependency of an `fmine-*` crate (FACT, `franken_mining/crates/fmine-projection/Cargo.toml:22 @ f3134cb2`).
   - asupersync 0.6.2 is linked only transitively, through fsqlite: no `fmine-*` source file outside xtask contains `asupersync::` (FACT, grep at f3134cb2).
   - The daemon `fmined` runs on `std::os::unix::net::UnixListener` with no asupersync (FACT, `franken_mining/crates/fmine-service/src/socket.rs:7 @ f3134cb2`).
   - What did work in practice is the lift posture: 14 frankensim files were lifted under provenance (FACT, `franken_mining/registries/lifts.toml @ f3134cb2`).

3. **Mining's plan and its lock disagree.**
   - Plan §26.6 and §27.5 say asupersync "0.5.0" (FACT, `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:5947, 6346 @ f3134cb2`).
   - The lock and `Cargo.toml` say `=0.6.2` at git `a5d23e8dd` with a `[patch.crates-io]` (FACT, `franken-stack.lock:15-16`, `Cargo.toml:77, 86-87 @ f3134cb2`).
   - Plan §27.4 says fsqlite v0.4.12; the lock says `=0.5.1`.
   - Treat the lock as the truth and the plan as stale.

4. **franken_networkx's best asset for aggregates is a small, self-contained exact solver, and the crates.io copy lacks its overflow fix.**
   - `network_simplex_int(node_demands, src, tgt, cap, wt)` takes i64 arrays: a min-cost flow / transportation solver returning Optimal, Infeasible, Unbounded, InvalidInput or Overflow (FACT, `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs:799, 38-62 @ 16d42659c`).
   - The file is 1,138 lines, has 15 tests and needs no imports outside std (FACT).
   - The overflow-safe rewrite `23519093f` landed on 2026-11-22. crates.io fnx-algorithms 0.4.1 was published on 2026-11-21, and the v0.4.1 tag holds an 877-line version with 6 tests (FACT, `git show v0.4.1:…`, `crates.io:fnx-algorithms`).
   - Lift it from HEAD; do not consume 0.4.1 for it.

5. **franken_networkx's Rust kernels silently default bad weights to 1.0.** A missing, negative or non-finite edge weight becomes 1.0 in Dijkstra and in Edmonds-Karp capacities (FACT, `fnx-algorithms/src/lib.rs:1928-1933, 11937-11958 @ 16d42659c`). An "impassable" lane would cost one dollar. Every caller must validate first, or FrankenAggregates must own its shortest-path code.

6. **franken_networkx has catchment kernels but gaps in other algorithms.**
   - `multi_source_dijkstra_nearest_source` exists (FACT, `fnx-algorithms/src/lib.rs:1884`).
   - The Rust `min_cost_flow` (f64) is untested and plausibly buggy (FACT[U], reader, `lib.rs:46574-46714`).
   - `voronoi_cells` ignores weights (FACT[U], reader).
   - Yen's `shortest_simple_paths` has no `k` and a hard cap of 1,000 paths (FACT, `lib.rs:33865`).
   - Steiner, TSP and `minimum_weight_full_matching` exist in Python only (FACT[U], reader).

7. **frankenscipy 0.5.1 has real LP, MILP and assignment solvers, but no sparse LP and no QP.**
   - `linprog` takes dense `&[Vec<f64>]` matrices and runs a primal revised simplex or a Mehrotra IPM. It has no presolve (FACT, `frankenscipy/crates/fsci-opt/src/linprog.rs:208-216, 38-39, 85-95 @ f16c708bc`).
   - `milp` is branch-and-bound on the first fractional variable with a default of 2,048 nodes and no cuts (FACT, `fsci-opt/src/lib.rs:1688, 1800, 1945-1966`).
   - The largest LP compared against SciPy has 50 variables (FACT, `fsci-conformance/tests/diff_opt_linprog_highs.rs:447`).
   - Dense `linear_sum_assignment` exists (FACT, `lib.rs:876`). There is no QP solver (FACT[U], reader grep).
   - Mining's own `fmine-lp` has a sparse-CSR PDLP solver: 3,656 lines, 37 tests (FACT, `franken_mining/crates/fmine-lp/Cargo.toml` description).

8. **frankenscipy's statistics are richer than mining's plan says; its spatial tools are Euclidean only.**
   - `fit_mle_censored` exists, and was already in the v0.5.1 tag (FACT, `fsci-stats/src/mle.rs:2889`). Mining plan §27.3's "no censored MLE" is stale.
   - The KDTree is Euclidean only (FACT, `fsci-spatial/src/lib.rs:3108, 3458-3464`), with no haversine anywhere in `fsci-spatial/src` (FACT, grep).
   - `MAX_RBF_POINTS = 4096` (FACT, `fsci-interpolate/src/lib.rs:6500`).
   - fsci-linalg and fsci-spatial need nightly `portable_simd` (FACT, `lib.rs:1`).
   - fsci-linalg and fsci-sparse depend on rayon (FACT, `crates.io:fsci-linalg/0.5.1`, `fsci-sparse/0.5.1`). Results could therefore depend on thread count; mining records this as OPEN-SUITE-5.

9. **franken_accounting is the book of record, but it is on asupersync 0.5.0, its gate is RED, and it has no costing engines. Use it as a subprocess only.**
   - FA pins asupersync `=0.5.0` at `78b64636e` plus fastmcp `=0.12.0`, held together by a `[patch.crates-io]` (FACT, `franken_accounting/Cargo.toml:64, 85, 140-141 @ 455fd0fd`).
   - 0.5.0 carries the child-region capability escalation that 0.6.0 fixed (FACT, `asupersync/CHANGELOG.md:776-783 @ 22b64e628`).
   - FA's README says "Verified at 46e48c36102d (2026-11-23): RED" (FACT, `franken_accounting/README.md:16 @ 455fd0fd`).
   - FA has account roles for `inventory` and `fixed_asset` (FACT, `crates/fa-registry/src/account_roles.rs:192`). It has no depletion, asset-retirement or units-of-production code in fa-verbs, fa-registry or fa (FACT, `git grep`).
   - Its integration seam is `fa:external-subledger-detail:v1` (FACT, `crates/fa-journal/src/external_subledger.rs:41`).

10. **asupersync 0.7.0 is fit for orchestration, cancellation and protocol testing, not for simulation compute.**
    - The README calls it "Experimental, pre-1.0" with "no known independent production user" (FACT[U], `asupersync/README.md:549, 3235-3240`).
    - Spawn+join costs 4.4–10.7 µs, 12–23× tokio (FACT[U], `README.md:1232`).
    - 12 of the 24 lab oracles are fed (FACT[U], `README.md:358-366`).
    - Most IO entry points take no `Cx` (FACT[U], `README.md:55`).
    - Simulation determinism must come from keyed RNG streams and fixed-order reductions in FrankenAggregates' own kernels.

11. **The asupersync feature surface on crates.io differs from HEAD.**
    - At the v0.7.0 tag, `service-protocols = []` and `sqlite = ["dep:rusqlite", "dep:sqlparser"]` (FACT, `git show v0.7.0:Cargo.toml:178, 336`).
    - At HEAD, `service-protocols = ["full-runtime"]` and `sqlite` adds `full-runtime` (FACT, `asupersync/Cargo.toml:227, 385 @ 22b64e628`).
    - Choose features from the tag you pin, never from HEAD.
    - `sqlite` pulls rusqlite, which is C SQLite. Never enable it: fsqlite is the suite's SQL engine.

12. **`franken-kernel`, `franken-evidence` and `franken-decision` 0.7.0 are on crates.io, and none of them needs the runtime.**
    - franken-evidence's normal dependencies are serde and serde_json (FACT, `crates.io:franken-evidence/0.7.0`).
    - franken-kernel's is serde (FACT).
    - franken-decision adds only franken-kernel and franken-evidence (FACT).
    - This closes forestry R5's open item §7.6. They can be consumed in a decision-audit crate without linking asupersync.

13. **There is no stockpile or pit volumetrics code anywhere in the suite.**
    - FDGR's boundary statement excludes "sparse/dense reconstruction" and metric pose (FACT, `franken_drone_geometry_reconstruction/README.md:7 @ db45703`).
    - Its last code change was on 2026-09-04 (FACT[U], reader).
    - `fsci-spatial` has an N-D `Delaunay` (FACT, `lib.rs:4680`) that can build TINs.
    - FrankenAggregates must build survey and volume code itself.

14. **franken_railroads has a detailed plan and no code. It cannot be consumed now.**
    - The plan says "PLAN. No franken_railroads code exists" (FACT, `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:13`, working tree 2026-11-28).
    - Its `Tariff`/`TariffItem` with `RateBasis::PerTon` and `DemurrageRule` are the right interface shapes for aggregates unit trains (FACT, `:9198-9220`).
    - It has zero occurrences of "gondola" or "covered hopper" (FACT, grep).
    - Car types are an opaque `CarTypeId` (FACT[U], reader, `:5954-5955`).

15. **Forestry's wood-basket and woodflow models are the closest delivered-price patterns, and they are plan only.**
    - Basket network: §19 (FACT[U], `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:3712-3947`).
    - Haul radius rule E230: §17 (FACT[U], `:3185`).
    - `MinCostWelfare` clearing, deliberately uncalibrated (FACT[U], `:3849-3872`).
    - No forestry code exists (FACT: no `.rs` files, no `Cargo.toml`).

16. **The sibling plans converge on one topology: a 0.7.0 main closure with an "MCP island".**
    - Forestry, railroads and pipelines plan a main closure on asupersync `=0.7.0` (FACT, forestry `:7107`; railroads `:17`; pipelines `:11805`).
    - Chemistry and oil refining put the MCP server in its own workspace because fastmcp pins `=0.6.2` (FACT, `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:234`; `franken_oil_refining/…:9391`).
    - FrankenAggregates should adopt the same topology.

17. **Every suite crate carries an OpenAI/Anthropic rider, and it may bear on an AI-agent gym. This needs an owner and counsel decision before the gym evaluates Anthropic or OpenAI agents.**
    - "Use" includes incorporation into an "evaluation harness … for machine learning", and no rights flow to Anthropic, OpenAI "or any person … acting … for the benefit of" them (FACT, `asupersync/LICENSE:18-39 @ 22b64e628`).
    - Mining's `deny.toml` marks this "pending RISK-17 owner/counsel decision" (FACT, `franken_mining/deny.toml:28 @ f3134cb2`).
    - frankenscipy declares `license = "MIT"` while its LICENSE file carries the rider (FACT, `frankenscipy/Cargo.toml:29`, `LICENSE:1`).

18. **Naming: all seven candidates are free on crates.io (FACT, 2026-11-28); the recommended prefix is `fquarry`.**
    - Every `fa*` candidate shares the `fa` glob and completion space with franken_accounting's `fa`, `fad` and `fa-*`, which FrankenAggregates will invoke as a subprocess (FACT, `franken_accounting/crates/fa-cli/Cargo.toml:18-19 @ 455fd0fd`); `fag…` also reads as a slur. `fstone` lands in the crowded `fs*` space.
    - **DESIGN:** prefix `fquarry`; binaries `fquarry`, `fquarryd`, `fquarry-mcp`, `fquarry-tui`, `fquarry-verify` (all free, FACT); refusal codes `FQUARRY-REF-nnn`.

---

## 2. Detailed findings

### 2.1 asupersync

#### 2.1.1 Identity, versions, publication

- **Package (FACT).** `asupersync` 0.7.0, edition 2024, licence `LicenseRef-MIT-OpenAI-Anthropic-Rider` (`asupersync/Cargo.toml:23-26 @ 22b64e628`).
- **Toolchain (FACT).** `channel = "nightly-2026-08-31"` (`asupersync/rust-toolchain.toml:7`). The README says default features build on stable Rust 1.95+ (FACT[U], `README.md:2587`).
- **Workspace members (FACT).** asupersync, asupersync-macros, -browser-core, -tokio-compat, -zstd, conformance, franken_kernel, franken_evidence, franken_decision, frankenlab and drop_unwrap_finder (`Cargo.toml:2-13`).
- **crates.io (FACT, `crates.io:asupersync`).**

  | Version | Published |
  |---|---|
  | 0.7.0 | 2026-11-21 |
  | 0.6.2 | 2026-11-03 |
  | 0.6.1 | 2026-11-01 |
  | 0.6.0 | 2026-11-01 |
  | 0.5.0 | 2026-09-12 |

  None is yanked, and 36 versions exist in total. franken-kernel, franken-evidence, franken-decision, frankenlab and asupersync-macros are all at 0.7.0, published 2026-11-21 (FACT).
- **HEAD vs the crates.io release (FACT).**
  - HEAD is `v0.7.0-231-g22b64e628`, and `git diff --stat v0.7.0 HEAD` reports 572 files changed with 80,437 insertions.
  - The `[Unreleased]` changelog section adds `JoinSet::join_next_cancellable`, a configured DNS resolver for HTTP/2, and many PostgreSQL/MySQL/SQLite transaction fixes (`CHANGELOG.md:111-245`).
  - **Feature semantics moved after the release.** The `v0.7.0` tag has `service-protocols = []` (tag `Cargo.toml:178`) and `sqlite = ["dep:rusqlite", "dep:sqlparser"]` (tag `:336`). HEAD has `service-protocols = ["full-runtime"]` (`Cargo.toml:227`) and `sqlite = ["full-runtime", "dep:rusqlite", "dep:sqlparser"]` (`:385`).
- **Semver precedent (FACT).** The v0.7.0 entry says a rustdoc-JSON diff against v0.6.2 found "zero removed public items". The minor was bumped only because nine public types lost `UnwindSafe`/`RefUnwindSafe` (`CHANGELOG.md:246-272`).
- **Security-relevant break in 0.6.0 (FACT).** A restricted `Cx<cap::None>` could open a child region and get back `Cx<cap::All>` "with every gated API, such as `spawn` and `blocking_pool_handle`". 0.6.0 made this fail to compile (`CHANGELOG.md:776-783`, under the `[v0.6.0]` header at `:468`).
  - Consequence: **0.5.0 is unsafe for capability confinement.** 0.6.2 and 0.7.0 both carry the fix.
- **Tracker (FACT, `.beads/issues.jsonl`, mtime 2026-11-27 01:52).** 722 open, 206 in progress and 31 blocked issues; 90 of the open or in-progress issues are P0. These counts are identical to forestry R5's, so the JSONL may lag the database.

#### 2.1.2 Default features and profiles (FACT unless marked)

- **Defaults.** `default = ["proc-macros", "nightly-outcome-try", "runtime-core", "native-runtime", "process", "service-protocols"]` (`Cargo.toml:143`).
  - At HEAD, `service-protocols` implies `full-runtime`. That pulls full-crypto, -serialization, -platform, -governance (franken-kernel/evidence/decision) and -concurrency (`Cargo.toml:175-222`).
- **`slim-runtime-profile`.** `["runtime-core", "native-runtime"]` (HEAD `:248`; tag `:199`). Its documentation says it "omits HTTP/WebSocket/gRPC unless `service-protocols` is selected, and child-process support unless `process` is selected". It adds: "Existing selections retain their surface unless another consumer in the same Cargo graph opts into this profile" (`:240-247`).
  - Cargo unifies features across the graph, so a single sibling that enables defaults restores the full surface.
- **Database clients.**
  - `sqlite = [... "dep:rusqlite" ...]` (`:385`).
  - The database module doc says SQLite is an "async wrapper using blocking pool" and PostgreSQL and MySQL are "wire protocol" clients (`src/database/mod.rs:6-10`).
  - asupersync's SQLite is therefore C SQLite through rusqlite, which mining's L-5 bans (`franken_mining/deny.toml`, `rusqlite` deny row).
- **Kafka.** `kafka = ["full-runtime", "dep:rdkafka"]` (`Cargo.toml:403`). This is a C dependency; avoid it.

#### 2.1.3 Core model and API surfaces FrankenAggregates would touch (FACT anchors)

| Surface | Anchor @ 22b64e628 | Note |
|---|---|---|
| `pub struct Cx<Caps = cap::All>` | `src/cx/cx.rs:470` | Runtime authority |
| `CapSet<SPAWN,TIME,RANDOM,IO,REMOTE>`; `cap::All`, `cap::None` | `src/cx/cap.rs:85, 99, 102` | Compile-time narrowing |
| `HasSpawn`/`HasTime`/`HasRandom`/`HasIo`/`HasRemote` | `src/cx/cap.rs:217-245` | Sealed marker traits |
| `Cx::restrict::<NewCaps>()` | `src/cx/cx.rs:1621` | Narrowing |
| `Cx::checkpoint()` | `src/cx/cx.rs:3023` | Cooperative cancellation point |
| `Cx::now()` / `Cx::random_u64()` | `src/cx/cx.rs:3369, 3938` | Gated time and entropy. **Never** use for simulation RNG. |
| `Cx::scope_with_budget` | `src/cx/cx.rs:5087` | Budgeted child scope |
| `Cx::spawn` | `src/cx/cx.rs:5507` | |
| `Budget` | `src/types/budget.rs:177` | `deadline`, `poll_quota`, `cost_quota`, `priority`; `meet` tightens (FACT[U], forestry R5 §2.2) |
| `Outcome<T,E>` | `src/types/outcome.rs:221` | Ok/Err/Cancelled/Panicked |
| `JoinSet`; `map_reduce_outcomes` | `src/combinator/join_set.rs:108`; `map_reduce.rs:293` | Replicate fan-out |
| Combinator modules | `src/combinator/` | bulkhead, circuit_breaker, hedge, quorum, rate_limit, retry, pipeline, race, select, timeout |
| Two-phase mpsc `Sender::reserve(&cx)` | `src/channel/mpsc.rs:691`; `channel()` `:618` | Send permits are obligations |
| oneshot / broadcast / watch | `src/channel/oneshot.rs:413`, `broadcast.rs:263`, `watch.rs:412` | |
| `sleep(now, duration)` / `timeout(now, duration, fut)` | `src/time/sleep.rs:1260`, `src/time/timeout_future.rs:366` | The caller passes `now` explicitly |
| Sync primitives | `src/sync/` | mutex, rwlock (`rwlock.rs:215`), semaphore, notify, barrier, once_cell, pool |
| `UtcTimestamp` | `src/time/utc.rs:200` | Years 0000–9999, no leap seconds, "separate from `Time`" (`utc.rs:3-6`) |
| Obligation modules | `src/obligation/` | leak_check, ledger, saga, eprocess, graded |

#### 2.1.4 LabRuntime (FACT anchors)

- **`LabConfig`** (`src/lab/config.rs:123`). Fields:
  - `seed` (`:125`) and `entropy_seed` (`:130`);
  - `worker_count` (`:135`);
  - `panic_on_obligation_leak` (`:137`);
  - `futurelock_max_idle_steps` (`:143`);
  - `max_steps` (`:147`);
  - `chaos: Option<ChaosConfig>` (`:152`);
  - `replay_recording` (`:157`);
  - `auto_advance_time` (`:167`);
  - `enable_cancellation_oracle` (`:172`).
- **`LabRuntime`** (`src/lab/runtime.rs:2416`). Methods include `advance_time` (`:3392`), `advance_time_to` (`:3413`), `run_until_quiescent` (`:3695`) and `run_until_quiescent_with_report` (`:3771`).
- **Determinism tooling.**
  - `assert_deterministic_for_seeds` (`src/lab/oracle/determinism.rs:779`).
  - The `#[lab_test]` proc macro (`asupersync-macros/src/lib.rs:493`).
  - Lab modules: chaos, dual_run, exact_dpor, explorer, ldfi, replay_minimization, schedule_minimizer, snapshot_restore and others (`src/lab/`).
- **Limits (FACT[U], README).**
  - "every `LabRuntime` report checks 12 of the 24 built-in oracles … Nothing in the runtime feeds the other 12 yet … reports list them as passed" (`README.md:358-366`, bead `asupersync-52hxjz`).
  - Lean checks six abstract-model invariants, with "no production-Rust refinement proof" (`README.md:3048`).

#### 2.1.5 Networking, persistence and the rest (FACT[U] unless marked)

- **Modules present (FACT, `src/lib.rs:186-334`).** http, net, grpc, web, server, tls, messaging, remote, distributed, raptorq, atp, fs, process, signal, database, observability and trace.
- **Persistence.** asupersync has **no application journal or event store**.
  - `record` holds internal runtime records only: "These are internal implementation details and not part of the public API" (FACT, `src/record/mod.rs:1-6`).
  - Durable state must come from FrankenAggregates' journal, fsqlite or FA.
- **Tokio.** The default production graph is tokio-free (README "What Asupersync Doesn't Do", `README.md:3054-3058`).
  - Mining's lockfile nonetheless lists `tokio 1.54.1`, via `wasm-bindgen-futures` on wasm32 (FACT, `franken_mining/Cargo.lock:2491-2497, 2598-2606 @ f3134cb2`).
  - Mining's xtask explains that this edge is real only "on emscripten under the unstable `wasm_bindgen_unstable_tokio` cfg", so closures must be checked one target at a time, never with `--target all` (FACT, `franken_mining/crates/xtask/src/int_as.rs:228-237`).

#### 2.1.6 Performance (FACT[U], `README.md:1232-1239`)

Ratios against tokio with 4 workers: spawn+join from a task 4.4–10.7 µs vs 0.30–0.74 µs (12–23×); mpsc round trip 4.5–7.0×; `fiber::scope` fan-out child 0.7–1.1×. HTTP/1.1 serving reaches "about half of hyper's requests per second" (`README.md:1259`).

#### 2.1.7 What asupersync does not provide

These matter for aggregates. Each item is FACT, from the module list and the README section at `README.md:3054-3058`.

1. Numerics, optimisation, graph algorithms.
2. A domain simulation clock. `Time` is runtime time; `UtcTimestamp` is civil time without leap seconds.
3. Money or decimal types.
4. CRS, geodesy or GIS.
5. An application event store or journal.
6. An MCP server (that is fastmcp_rust) or a TUI (that is ftui).
7. Pre-emptive cancellation. The README says "Cooperative cancellation only".
8. Capability checks on most IO entry points (`README.md:55`).
9. Lab reproduction of production adaptive choices (FACT[U], forestry R5 §2.3).
10. A deterministic production scheduler.

#### 2.1.8 Maturity verdict

- Activity: 25,777 commits in total and 571 since 2026-11-01 (FACT, `git rev-list` / `git log`).
- Tests: extensive conformance and metamorphic suites are present as modules (FACT, `src/lib.rs:338-462`).
- The README positions it as experimental (FACT[U], `README.md:549, 3237`).
- **Verdict.** Adopt it for orchestration and protocol-level correctness. Do not build simulation stepping, Monte Carlo determinism or scoring on its scheduler.

### 2.2 The suite-wide asupersync version split

**Resolved versions in each repo's `Cargo.lock` at the commits in §0 (FACT).**

| Resolved asupersync | Repos |
|---|---|
| none | franken_drone_geometry_reconstruction, franken_distributor, franken_trends |
| 0.3.10 | franken_nlp |
| 0.5.0 | franken_accounting (git `78b64636e`), frankenjax, franken_ocr, mcp_agent_mail_rust |
| 0.6.0 | frankengraphdb (git `3d0151aec`), frankensympy (stale lock: its manifest says path `../asupersync`, `frankensympy/Cargo.toml:99`) |
| 0.6.2 | franken_mining (git `a5d23e8dd` via patch), fastmcp_rust, frankensearch, franken_markdown |
| 0.7.0 | asupersync, frankensqlite, frankentui, franken_networkx, frankenscipy, franken_numpy, frankenpandas, frankentorch |
| several | frankensim {0.6.2, 0.7.0} (`frankensim/Cargo.lock:117-118, 169-170`); beads_rust {0.5.0, 0.6.2} |

**What published crates require (FACT, `crates.io:<crate>/<ver>/dependencies`).** This is the binding constraint for a crates.io-only graph.

| Published crate | asupersync requirement | Optional? |
|---|---|---|
| fsqlite 0.5.1 | `^0.6.2` | optional in the facade, but **non-optional in fsqlite-core 0.5.1** |
| fastmcp-rust 0.14.0 | `=0.6.2` | no |
| frankensearch 0.8.0 | `^0.6.2` | no |
| franken-markdown 0.9.0 | `^0.6.2` | yes (`batch` feature, `franken_markdown/Cargo.toml:119`) |
| franken-ocr 0.10.0 | `^0.5.0` (plus fsqlite `^0.4.0`) | yes |
| ftui-runtime 0.11.1 | `^0.7.0` | yes (`asupersync-executor`) |
| frankenlab 0.7.0 | `^0.7.0` | no |
| fnx-runtime 0.4.1 | `>=0.3.4, <0.7` | yes. HEAD's manifest says `<0.8` (FACT[U], reader, `fnx-runtime/Cargo.toml:10-20`) |
| fsci-opt / stats / sparse / spatial / linalg / interpolate 0.5.1 | none | — |
| fnx-algorithms 0.4.1, fp-frame 0.7.1, fnp-ndarray 0.6.0 | none | — |
| franken-kernel / -evidence / -decision 0.7.0 | none | — |

- **frankensqlite at HEAD (FACT).**
  - It declares `asupersync = { version = "0.7.0", default-features = false }` (`frankensqlite/Cargo.toml:216 @ 17176dfe4`), set by commit `2fd94f0f7` "deps: align asupersync with the 0.7.0 suite runtime" on 2026-11-27.
  - The v0.5.1 tag has `version = "0.6.2"` at the same line (`git show v0.5.1:Cargo.toml:216`).
  - The manifest comment says "Cx appears in public APIs … a release built from this pin is breaking for callers" (`Cargo.toml:211-215`).
- **INFERENCE → HYPOTHESIS H-FSQL-NEXT.** The next fsqlite release will be a breaking minor (0.6.0) on asupersync `^0.7`. Test: query `crates.io:fsqlite` at M0 kickoff and read its `/dependencies`.

### 2.3 How mining's postures worked out in practice

**Mining's posture vocabulary (FACT).** Mining plan §27 gives five postures (`…FRANKENMINING.md:6175-6183 @ f3134cb2`):

- Consume: exact pin, default features off;
- Subprocess;
- Lift: provenance header, registry row and golden test;
- Oracle: dev/lab only;
- Pattern.

It adds: "No executive deliverable may be blocked by an unconverged sibling" (`:6187-6188`).

**Row by row (FACT, `franken-stack.lock`, `Cargo.lock` and `crates/*/Cargo.toml @ f3134cb2`).**

| Row | Posture / pin in the lock | Linked in `Cargo.lock`? | Real call site in fmine source? |
|---|---|---|---|
| FD-AS-00 asupersync | consume `=0.6.2`, git `a5d23e8dd` (`lock:11-19`) | yes, 0.6.2 git (`Cargo.lock:98-101`), **only through fsqlite** | **no** `asupersync::` in any fmine crate outside xtask |
| FD-FSIM-00 frankensim | lift, git `20463525d` (`:21-29`) | no (lift) | yes: 14 lifted files (`registries/lifts.toml`) |
| FD-FA-00 FA | subprocess, git `41363acb` (`:31-39`) | no (correct) | no bridge crate; only a synthetic FA-shaped generator (`crates/fmine-gen/src/fa_book.rs:1-7`) |
| FD-FSCI-00 frankenscipy | consume `=0.4.0` (`:41-48`) | **no** fsci-* in the lock | no. The pin also trails crates.io 0.5.1. |
| FD-FP-00, FD-FNP-00, FD-FJ-00 | consume / oracle_and_io / consume | no | no |
| FD-FSYM-00 | oracle | no | — |
| FD-FSQL-00 fsqlite | consume `=0.5.1` (`:90-97`) | **yes** (`Cargo.lock:1150-1154`) | yes: `fsqlite::blocking::Connection` (`fmine-projection/src/drill.rs:69`) |
| FD-FGDB-00, FD-FSEARCH-00, FD-FNX-00 | consume | no | no |
| FD-FMCP-00 fastmcp | consume `=0.13.0` | no | no |
| FD-FTUI-00 ftui | consume `=0.9.0` | no | no |
| FD-FMD-00 | consume, pin "OPEN" (`:147-155`) | no | no |

**What this shows.**

- **Directly linked:** 1 of the 15 rows (fsqlite). **Lifted:** 1 row (frankensim). **Linked transitively:** asupersync and franken-kernel/evidence/decision 0.6.0 (`Cargo.lock`, `asupersync 0.6.2 -> franken-*`).
- **Supporting machinery that did get built.** These are useful to copy:
  - `xtask check-int-as-001a`, which checks one package id per closure, bans foreign runtimes and requires the patch (`crates/xtask/src/int_as.rs:1-12`);
  - `deny.toml`, which bans tokio, hyper, rusqlite, petgraph, arrow, ort, openssl and others (`deny.toml:262-294`), has `multiple-versions = "deny"` with 15 reasoned skips, and allow-lists chrono and time only through named wrappers;
  - `[licenses.clarify]` rows for every fsqlite crate.
- **The runtime proper went the other way.**
  - `fmine-runtime`'s description is "Explicit wall-clock capability and owned bounded subprocess adapters", with only fmine-core and fmine-ledger as dependencies (`crates/fmine-runtime/Cargo.toml`).
  - `fmined` uses std sockets.
  - The plan's region tree (§26.6, `:5951-5968`) is not implemented on asupersync.
- **Forestry's reading matches.** Forestry L3 says: "'Consume, never fork' became 'consume nothing': asupersync absent from the build graph for most of the project (mining now pins 0.6.2, E005)" (FACT, `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:553`, working tree 2026-11-28). Forestry's own remedy in the same row is asupersync `=0.7.0` "admitted in WP-02 … behind a real protocol; runtime claims tested in M0". Mining's state at f3134cb2 is "transitively present, directly unused".
- **The lesson.** An admission gate that checks pins and package ids, but not a real call site, lets the posture decay into a pin with no use. §3.1 proposes a fix.

### 2.4 frankensqlite (fsqlite)

- **Identity (FACT).**
  - 11,639 commits, 1,414 since 2026-11-01. Crates `fsqlite-*` at 0.5.1 (`Cargo.toml:135-142`); toolchain nightly-2026-08-31 (`rust-toolchain.toml:2`).
  - crates.io: fsqlite 0.5.1 (2026-11-21) and 0.5.0 (2026-11-13), none yanked.
  - The licence is the rider via `license-file`; crates.io reports "non-standard" (`Cargo.toml:37-41`).
- **Status (FACT[U], `README.md:192-216`).**
  - The engine is hybrid; the compatibility/pager path is live.
  - CTE, view and some JOIN/GROUP BY/window shapes go through compatibility fallback.
  - The CLI is "a small shell".
  - Native/ECS is "design plus partial implementation".
  - FTS5, JSON1, R-tree/geopoly, ICU and misc are live; FTS3/4 are not.
  - The write-merge ladder is "design plus dormant implementation": same-page conflicts abort and retry with `SQLITE_BUSY_SNAPSHOT`.
- **MVCC concurrent writers (FACT[U]).**
  - "Many by design (page-level MVCC with SSI); full concurrent-writer certification remains gated on the correctness gates below" (`README.md:62`).
  - Plain `BEGIN` is promoted to `BEGIN CONCURRENT` (`README.md:884`).
- **Public API (FACT).**
  - `fsqlite::blocking` module (`crates/fsqlite/src/lib.rs:97`).
  - The default features include `linux-asupersync-uring`, json, fts5, rtree, icu and misc. `native` brings `dep:asupersync` (`crates/fsqlite/Cargo.toml:47-48`).
  - `async-api` implies `native` (`:65`).
- **Tracker (FACT, `.beads/issues.jsonl`).** 457 open and 157 in progress; 87 open or in-progress issues are P0.
- **Known downstream defect (FACT[U]).** "four GC suite failures remain red on one tracked upstream FrankenSQLite cascade-ordering root cause" (`frankensim/README.md:1618`).
- **Aggregates use.** A rebuildable projection for scale tickets, orders, quotes, plant and customer tables and R-tree haul envelopes. Never the authority.

### 2.5 franken_networkx, the critical analysis for delivered-cost catchments and network optimisation

**Identity.**

- 12 crates, all 0.4.1 (FACT[U], reader, `Cargo.toml:3-22`; FACT for `Cargo.toml:20 version = "0.4.1"`).
- fnx-algorithms has no pyo3 dependency. It depends on fnx-classes, fnx-cgse, fnx-runtime, mwmatching, mt19937, rayon, indexmap, rustc-hash, rand_core and serde (FACT, `crates.io:fnx-algorithms/0.4.1`).
- It contains no `#![feature]`, so it builds on stable (FACT, grep).
- 9,588 commits, 315 since 2026-11-01 (FACT).
- PyPI 0.4.1 with wheels (FACT[U], `README.md:2393`).

**Data model (FACT).**

- `Graph`/`DiGraph` key nodes by string (`crates/fnx-classes/src/lib.rs:802`).
- Attributes are `AttrMap { entries: Vec<(&'static String, CgseValue)> … }` (`crates/fnx-runtime/src/lib.rs:213-220`).
- There is no typed-weight graph.

**Algorithm inventory for aggregates.**

| Need | Rust function | Anchor @ 16d42659c | Types | Tests | Verdict |
|---|---|---|---|---|---|
| Transportation / min-cost flow | `network_simplex_int` | `crates/fnx-algorithms/src/network_simplex_int.rs:799` (FACT) | i64 arrays, `CAP_INF = i64::MAX` (`:41`), status enum (`:45-61`) | 15 unit tests (FACT), incl. known optimum, determinism and an exhaustive-enumeration oracle (FACT[U], reader `:912, 925, 1024, 1097`); Python parity vs `nx.network_simplex` (FACT[U], `tests/python/test_min_cost_flow_parity.py`) | **LIFT from HEAD** (std-only, 1,138 lines) |
| Min-cost flow (f64) | `min_cost_flow` | `lib.rs:46574` (FACT) | f64; missing capacity becomes `f64::MAX`, missing weight 0 | **none in Rust**; not on the public Python path (FACT[U], reader) | **AVOID** (bugs PLAUSIBLE: two-way edges, first-pair feasibility, n² cap) |
| `capacity_scaling`, `max_flow_min_cost`, `cost_of_flow` | Python only | `python/franken_networkx/_capacity_scaling.py:295` (FACT[U]) | — | Python | not available to Rust |
| Max-flow / min-cut | `max_flow_edmonds_karp[_directed]`, `minimum_cut_edmonds_karp*` | `lib.rs:9789-9835` (FACT[U]) | f64; **a missing capacity becomes 1.0** (`lib.rs:11937-11958`, FACT) | ~96 flow/cut tests from `lib.rs:69958`, fuzz target (FACT[U]) | consume or oracle, with explicit capacities |
| Preflow-push | `preflow_push` | `src/preflow_push.rs:503` (FACT[U]) | index arrays, `PyNum` | 4 Rust tests, none on the solver itself (FACT[U]) | oracle only |
| dinitz, boykov_kolmogorov, shortest_augmenting_path | Python only | `python/franken_networkx/flow.py` (FACT[U]) | — | — | n/a |
| Single-source Dijkstra | `shortest_path_weighted[_directed]`, `single_source_dijkstra_full` | `lib.rs:1492, 1766, 37373` (FACT[U]) | f64, **bad weights become 1.0** (`lib.rs:1928-1933`, FACT) | from `lib.rs:84001` (FACT[U]) | oracle; own CSR Dijkstra in production |
| Multi-source Dijkstra (catchments) | `multi_source_dijkstra[_directed]`, **`multi_source_dijkstra_nearest_source`** | `lib.rs:1960, 2100, 1884` (FACT for 1884) | undirected `Graph` only for `_nearest_source`; every source starts at 0 | `lib.rs:69019-69336` (FACT[U]) | pattern / oracle; per-plant FOB offsets need a super-source |
| Voronoi cells | `voronoi_cells` | `lib.rs:46241` (FACT[U]) | unweighted BFS | Python wrapper rebuilt on Dijkstra (FACT[U], `_impl/s26_adjacency_data.py:1208-1245`) | **AVOID the Rust kernel** |
| Bellman-Ford / negative cycle | `bellman_ford_shortest_paths*`, `find_negative_cycle` | `lib.rs:2590-2761, 37013` (FACT[U]) | signed f64 | 23 tests (FACT[U]) | oracle |
| Johnson / Floyd-Warshall | `johnson_path_directed`; `floyd_warshall*` | `lib.rs:38960; 39362, 39425` (FACT[U]) | dense, `HashMap<String,…>` | few | avoid for large graphs |
| A* | `astar_path[_length]` | `lib.rs:33532, 33696` (FACT[U]) | `&dyn Fn(&str)->f64` heuristic | 12 tests (FACT[U]) | optional |
| k-shortest | `shortest_simple_paths` (Yen) | `lib.rs:33725`; **`let max_paths = 1000;` at `:33865`** (FACT) | undirected only, no `k` | 3 tests (FACT[U]) | avoid beyond small k |
| MST | Kruskal / Prim | `lib.rs:14101, 14232` (FACT[U]) | f64 | yes | optional |
| Assignment | `max_weight_matching` / `min_weight_matching` (blossom) | `lib.rs:9663, 9725` (FACT[U]) | f64 | yes | consume or oracle. `minimum_weight_full_matching` calls SciPy in Python (FACT[U]). |
| Steiner / TSP / VRP | Python only | `_impl/s17_is_simple_path.py:668-1625` (FACT[U]) | — | Python | n/a; truck routing must be built |
| LP / transportation via LP | none | grep for linprog/highs: no hit (FACT[U]) | — | — | use network simplex |
| I/O | `EdgeListEngine` (GraphML, GEXF, GML, JSON, edgelist) | `crates/fnx-readwrite/src/lib.rs:148` (FACT[U]) | — | 180 tests (FACT[U]) | no GeoJSON or shapefile |

**Parity claims (FACT[U]).**

- "4,129/4,129" measures "import/binding-kind/signature parity only. It does not mean native Rust ownership, performance parity, or exhaustive behavioral conformance" (`docs/coverage.md:13`).
- The delegation ledger counts 150 `nx-fallback` and 1,112 `py-wrapper` names against 114 `rust-native` and 346 `rust-reexport` (`docs/delegation_ledger.md:15-21`).
- Limitations section: `README.md:2386-2396` (FACT).

**Beads (FACT).** 8 open and 3 in progress.

### 2.6 frankenscipy, the critical analysis for LP/MILP/QP, sparse algebra, statistics, interpolation and KD-trees

**Identity.**

- Workspace version **0.5.2** after `f267480d8` "bump workspace to v0.5.2" on 2026-11-27 (FACT, `Cargo.toml:28`).
- The latest tag is v0.5.1 (`3056a0dbf`, 2026-11-22). crates.io has fsci-* 0.5.1, published 2026-11-23 (FACT).
- 19 crates (FACT[U], reader).
- Toolchain nightly-2026-08-31 (FACT, `rust-toolchain.toml:12`).
- asupersync `0.7.0`, defaults off, used only by fsci-conformance for RaptorQ (FACT[U], reader; FACT that the published fsci-opt, stats, sparse and spatial carry no asupersync).
- Census: "1,498 declared / 1,531 real / 904 compared of 1,538 applicable" (FACT[U], `README.md:53`).
- Beads: 40 open and 5 in progress, none P0 (FACT).

**Inventory.**

| Area | What exists (anchor @ f16c708bc) | Limits that bite aggregates |
|---|---|---|
| LP | `linprog(c, a_ub: &[Vec<f64>], b_ub, a_eq: &[Vec<f64>], b_eq, bounds, opts)` (`crates/fsci-opt/src/linprog.rs:208-216`, FACT). Methods: `Highs` (default) / `HighsDs` = primal bounded revised simplex; `HighsIpm` = Mehrotra plus crossover (`:85-95`, FACT). HiGHS-shaped marginals and sensitivity (FACT[U] `:130`). | **Dense only**. "there is no presolve" (`:38-39`, FACT). Refactorisation every 50 updates (`:47`, FACT). `IPM_DEFAULT_ITERATIONS = 200` (`:56`, FACT). Largest differential case `random_dense_30x50`: 50 variables (`fsci-conformance/tests/diff_opt_linprog_highs.rs:447`, FACT); transport cases exist (`:166`, FACT). |
| MILP | `milp(MilpProblem, MilpOptions)` (`fsci-opt/src/lib.rs:1688`, FACT). Integrality covers Continuous, Integer, Binary, SemiContinuous and SemiInteger (FACT[U] `:1384`). Best-bound B&B (FACT[U]). | `max_nodes.unwrap_or(2_048)` (`:1800`, FACT). Branches on the first fractional index, tolerance 1e-9 (`:1945-1966`, FACT). Cold-start LP per node, no cuts, no heuristics (FACT[U]). Oracle cases have 1–3 variables (FACT[U]). |
| QP | **none** (FACT[U], reader grep) | Use SLSQP (`minimize.rs:4953`), trust-constr (`:5272`), `lsq_linear` or `nnls` for small problems (FACT[U]) |
| Nonlinear | `minimize` with 14 methods (`fsci-opt/src/minimize.rs:140`; `types.rs:10-31`, FACT[U]). least_squares (Trf, Dogbox, Lm), curve_fit, root finding, DE, basinhopping, dual_annealing, shgo (FACT[U]) | trust-constr is dense-Jacobian only (FACT[U] `README.md:432`) |
| Assignment | `linear_sum_assignment` (dense JV) (`fsci-opt/src/lib.rs:876`, FACT); sparse `min_weight_full_bipartite_matching(&CsrMatrix)` (`fsci-sparse/src/linalg.rs:44953`, FACT) | Dense LSA diff-tested only on 2×2 to 4×4 (FACT[U]) |
| csgraph | `maximum_flow` (Dinic or Edmonds-Karp) (`linalg.rs:44541`, FACT); dijkstra, bellman_ford, johnson, yen, MST (FACT[U]) | **Integer capacities in SciPy's int32 arithmetic** (`:44525-44540`, FACT) |
| Sparse | CSR, CSC, COO, BSR, LIL, DOK, DIA; spsolve, splu, spilu (ILUTP); CG, PCG, GMRES, LGMRES, BiCGSTAB, QMR, MINRES, LSQR, LSMR; eigsh, eigs, svds, lobpcg (FACT[U], reader) | No general sparse Cholesky (FACT[U] `linalg.rs:44-46`); `SPSOLVE_DENSE_MAX_N = 32_768` (FACT[U]) |
| Stats | Lognormal, Gamma, Weibull, Beta, Triangular, Poisson, NegBinomial and others (FACT[U]). `fit_mle_censored` (`fsci-stats/src/mle.rs:2889`, FACT; present at v0.5.1, FACT). `linregress`; `multiple_regression` via normal equations, with no p-values (FACT[U] `lib.rs:65753`). `GaussianKde` (FACT[U]). | Normal-equation OLS is ill-conditioned for collinear demand regressions (INFERENCE); RNG is ChaCha12, not NumPy PCG64 (FACT[U] `DISCREPANCIES.md:13-23`) |
| Interpolate | interp1d (Linear, Nearest, CubicSpline), PCHIP, Akima, splines, griddata, RegularGridInterpolator (FACT[U]) | **`MAX_RBF_POINTS = 4096`** (`fsci-interpolate/src/lib.rs:6500`, FACT); compare coverage 25% (FACT[U] `PARITY-COVERAGE.md:25`) |
| Spatial | `KDTree` (`fsci-spatial/src/lib.rs:3108`, FACT): query, query_k, query_ball_point (`:3458`, FACT); `Delaunay` N-D (`:4680`, FACT), ConvexHull, Voronoi (FACT[U]) | **Euclidean only**; no haversine in `fsci-spatial/src` (FACT, grep); one point per leaf (FACT[U]) |
| Linalg | dense solve, LU, QR, SVD, Cholesky, LDL, eig (FACT[U]); `nalgebra 0.35`; no BLAS/LAPACK FFI (FACT[U]) | `#![feature(portable_simd)]` (`fsci-linalg/src/lib.rs:1`, FACT); rayon (FACT) |

**CI (FACT[U], reader).** CI installs SciPy 1.17.1 and sets `FSCI_REQUIRE_SCIPY_ORACLE=1`. "Diff tests skip silently when that variable is unset" (`.github/workflows/ci.yml:56, 309`).

### 2.7 frankensim substrate crates and the materials database

- **Identity (FACT).**
  - 20,967 commits, 8,274 since 2026-11-01; 196 crate directories.
  - Toolchain `nightly-2026-07-06` (`rust-toolchain.toml:15`).
  - `[patch.crates-io] asupersync = { path = "../asupersync" }` (`Cargo.toml:200-201`).
  - The lock resolves 0.6.2 (registry, via fsqlite 0.5.1) and 0.7.0 (path) together (`Cargo.lock:117-119, 169-170`).
  - "crates.io distribution | Not published"; "Stable public API | Not promised yet" (`README.md:1609-1611`).
  - Capability registry: 27 capabilities, 10 at L1 and 17 at L2, none higher; `ledger.design-ledger` at L1 (FACT, `capability-maturity.json`).

| Crate | Size / tests (FACT) | Dependencies (FACT) | Relevance | Posture |
|---|---|---|---|---|
| `fs-rand` | 7,356 LOC / 125 `#[test]` | fs-math | `StreamKey` (`crates/fs-rand/src/lib.rs:135`), `Sobol` (`qmc.rs:65`): Philox keyed by logical identity | **LIFT** (mining already lifted `philox.rs` @ `20463525d` into `fmine-core/src/rand.rs`) |
| `fs-qty` | 8,950 LOC / 96 | fs-blake3 | `#![feature(generic_const_exprs)]` (`fs-qty/src/lib.rs:20`) | **Avoid / pattern.** Mining refused it: "Not lifted (nightly)" (`…FRANKENMINING.md:6216`) |
| `fs-evidence` | 37,120 LOC / 326 | fs-blake3, fs-obs, fs-qty | Claim and uncertainty algebra | LIFT a closure of modules (mining lifted color, claim_class and useful_bound) |
| `fs-ledger` | 39,440 LOC / 318 | fs-exec, fs-regime, **path** `../../../frankensqlite/crates/fsqlite` | Design ledger at L1 with red GC tests (FACT[U]) | **Avoid** (not a book of record; path dependency) |
| `fs-exec` | 33,870 LOC / 270 | asupersync | Two-lane executor | Avoid (the third `Cx` type; forestry U-9) |
| `fs-blake3` | 7,304 LOC / 70 | — | Content hash | LIFT (mining did) |
| `fs-matdb` | 14,678 LOC / 160 | fs-qty, fs-evidence, fs-blake3, fs-ivl | Immutable property claims with validity domains (`fs-matdb/src/lib.rs:1-24`) | **Data contribution plus format pattern** (see below) |
| `fs-matdb-store` | — | fsqlite | "FrankenSQLite-backed queryable index over compiled fs-matdb material packs" (`Cargo.toml:8`) | Pattern |

**The materials database and aggregates (FACT).**

- `data/matdb/seed-v1/` holds 874 entries, mostly pack directories.
- Rock and aggregate-adjacent packs are few: one granite (`granite-jining-chen-yin-2024`, density 2600 kg/m³, P-wave speed 3054.85 m/s per its `properties.tsv`); calcite, dolomite and quartz mineral references; concrete and mortar packs (`concrete-ca25-wc045-moreno2019`, `concrete-normalweight-cfast-sp1041` and others).
- `PropertyKey` is a free-form name plus `Dims` (`crates/fs-matdb/src/lib.rs:575-603`), so new aggregate properties are admissible without a code change.
- A grep of `crates/fs-matdb/src` for abrasion, absorption, specific_gravity, bulk_density and gradation finds nothing.
- Mining's precedent is a data-and-format posture: `fmine-materials` is "sealed geomaterial corpora in frankensim.matdb-manifest.v1 format" (FACT, `franken_mining/crates/fmine-materials/Cargo.toml` description).

### 2.8 franken_accounting, the book of record (read at 455fd0fd)

- **Workspace (FACT, `Cargo.toml:14-49 @ 455fd0fd`).** 29 `fa*` crates plus tools.
- **Binaries (FACT).** `fa` (`crates/fa-cli/Cargo.toml:18-19`), `fad` (`crates/fad/Cargo.toml:17-18`), `fa-mcp` (`crates/fa-mcp/Cargo.toml:17-18`), `fa-verify` (`crates/fa-verify/Cargo.toml:11-12`), plus `fa-bench`, `fa-gen` and `fa-fuzz-smoke`.
- **Refusal codes (FACT).** `FA-REF-nnn`, e.g. `"code":"FA-REF-007"` (`crates/fa-verbs/src/lib.rs:1798`).
- **Stack (FACT).**
  - asupersync `=0.5.0`, git `78b64636e` (`Cargo.toml:64`).
  - fgdb git `1f854205` (`:69-78`).
  - fastmcp-rust `=0.12.0`, git `1fd4b6c4` (`:85`).
  - `[patch.crates-io] asupersync` to the same revision (`:140-141`).
  - `franken-stack.lock` (`:10-60`) records `franken_networkx` at `9d710b1c` ("0.2.0 at that rev", `:43-44`).
  - 326 source files reference `asupersync::`, so FA is the suite's deepest real consumer, and it is on the escalation-affected minor.
- **Status (FACT).** "Verified at 46e48c36102d (2026-11-23): RED" (`README.md:16`). The README carries "A note on tense": present tense above `## TL;DR`, the 1.0 target below it (`README.md:29`; TL;DR at `:2418`).
- **Seams for aggregates (FACT).**
  - `fa:external-subledger-detail:v1` (`crates/fa-journal/src/external_subledger.rs:41`; verified in `crates/fa-verify/src/report/registry/external_feed.rs:73`).
  - Typed `PostIntent` → `book.plan(...)` → `canonical_bytes()` (`README.md:1743-1752`).
  - `AsyncBook<V>` "owns no runtime" (`README.md:2018`).
  - Native AR/AP subledgers (`README.md:510-545`).
- **Gaps (FACT, `git grep` over fa-verbs, fa-registry, fa/src).** No depletion, asset-retirement, units-of-production or inventory-valuation engine. Account roles do include `inventory` and `fixed_asset` (`crates/fa-registry/src/account_roles.rs:192`).
- **Tests (FACT).** 7,489 `#[test]` attributes under `crates/` (`git grep -c`).
- **Mining's posture (FACT).** "subprocess, never a crate … **no FA crate appears anywhere in the FrankenMining graph** (L-4)" (`…FRANKENMINING.md:6247-6257 @ f3134cb2`).

### 2.9 Agent surfaces and stores: frankentui, fastmcp_rust, frankensearch, frankengraphdb

| Repo | Version / pin (FACT) | asupersync (FACT) | Maturity evidence | Aggregates posture |
|---|---|---|---|---|
| frankentui (ftui) | 0.11.1 (`Cargo.toml:28`); crates.io ftui 0.11.1 (2026-11-26) | optional `asupersync-executor` with `asupersync = "0.7.0"` (`crates/ftui-runtime/Cargo.toml:57, 82`) | "Stable API ❌ Not yet"; "17 of 20 crates" on crates.io (FACT[U], `README.md:1583, 1587`); 51 commits since 2026-11-01; 39 open beads, 12 P0 (FACT) | consume `=0.11.1` in `fquarry-tui` at M2; executor feature only on the 0.7.0 closure |
| fastmcp_rust | 0.14.0 (`Cargo.toml:18`) | `asupersync = { version = "=0.6.2" }` (`:44`); toolchain nightly-2026-08-25 (`rust-toolchain.toml:2`) | "MCP 2026-07-28 support is under implementation and remains unverified"; root `PROTOCOL_VERSION` `2024-11-05` (FACT[U] `README.md:22-25`; FACT `crates/fastmcp-protocol/src/types.rs:20`). Server conformance 112 SUCCESS / 0 FAILURE of 115 checks at `65d2247d`; client 46 FAILURE of 155 (FACT[U], `README.md:40-41, 92-94`). 736 open beads, 55 P0 (FACT) | **MCP island**: separate workspace `fquarry-mcp` from M1. Fallback: the CLI robot envelope. |
| frankensearch | facade 0.8.0 (crates.io, 2026-11-21) | `asupersync = { version = "0.6.2", … }` (`Cargo.toml:72`); fastembed optional (`crates/frankensearch-embed/Cargo.toml:14, 34`) | 976 commits since 2026-11-01 (FACT) | avoid until on `^0.7`; fallback fsqlite FTS5 |
| frankengraphdb (fgdb) | 0.0.1, `publish = false` (`crates/fgdb/Cargo.toml:3, 6`) | git `3d0151aec` `=0.6.0` (`:12`) | README "note on tense": present tense describes the planned design (FACT[U] `README.md:25`); mining KILL-2 (`…FRANKENMINING.md:6331-6334`) | **avoid** |

### 2.10 Numerics and document repos

| Repo | Version / HEAD (FACT) | asupersync (FACT) | Status evidence | Posture for aggregates |
|---|---|---|---|---|
| franken_numpy | 0.6.0 (`Cargo.toml:28`); crates.io fnp-ndarray 0.6.0 | `=0.7.0`, defaults off (`Cargo.toml:50`) | "499/499 against the CI oracle" (FACT[U] `README.md:7`); 127 commits since 2026-11-01 | oracle; optional `fnp-io` for `.npy` interchange |
| frankenpandas | 0.7.1 (`Cargo.toml:30`); crates.io fp-frame 0.7.1 | optional 0.7.0 | fp-frame 0.7.1 depends on chrono and chrono-tz (FACT, `crates.io:fp-frame/0.7.1`); no decimal dtype (FACT[U], mining §27.3) | tooling and oracle only; never money |
| frankenjax | 0.1.0 (`Cargo.toml:26`) | 0.5.0 (lock) | **0 commits since 2026-11-01** (FACT); crates.io `fj-core` belongs to fornjot (FACT, `crates.io:fj-core` repo hannobraun/fornjot) | avoid |
| frankensympy | 0.1.0 | path `../asupersync` (`Cargo.toml:99`); lock 0.6.0 (stale) | "implementation in progress, pre-certification" (FACT[U] `README.md:6`); toolchain nightly-2026-08-20 (FACT) | build-time oracle at most |
| frankentorch | 0.1.0 | 0.7.0 | "workspace scaffolded with 12 Rust crates"; CPU kernels (FACT[U] `README.md:34-37`) | avoid |
| franken_ocr | 0.10.0; crates.io franken-ocr 0.10.0 | 0.5.0 (lock); published `^0.5.0` optional plus fsqlite `^0.4.0` (FACT) | CPU-only, small model family (FACT[U] `README.md:21`); toolchain nightly-2026-08-25 (FACT) | subprocess `focr` at ingest, later (scanned permits, scale tickets) |
| franken_nlp | 0.1.0 | 0.3.10 (lock) | single model, Nanbeige4.2-3B (FACT[U] `README.md:11, 15`) | avoid |
| franken_markdown | 0.9.0; crates.io 0.9.0 | optional `^0.6.2` via `batch` (`Cargo.toml:119`) | 440 commits since 2026-11-01 (FACT) | library without `batch`, or subprocess `fmd`, at M2 |

### 2.11 Domain siblings

**franken_drone_geometry_reconstruction (fdgr) @ db45703.**

- Boundary statement (FACT, `README.md:7`): "does **not** yet claim live DJI acquisition, owned FFmpeg execution, native feature or motion-candidate generation, joint pose-landmark bundle adjustment, metric camera pose, sparse/dense reconstruction, …".
- Volumetrics: none. A grep of `crates/` for stockpile and volumetric finds nothing (FACT). DEM, DSM, mesh, GCP and cut/fill also find nothing (FACT[U], reader).
- Size: 30 `fdgr-*` crates at 0.0.1, no third-party dependencies, no asupersync (FACT[U], reader).
- The plan targets homes and properties (FACT[U], `README.md:9`). Its §19 scale states RelativeOnly/Estimated/Witnessed/Surveyed (FACT[U], plan `:842-847`) are the right vocabulary for "estimated vs surveyed stockpile tons".
- Posture: **pattern only**.

**franken_railroads (frr), working tree 2026-11-28.**

- "PLAN. No franken_railroads code exists" (FACT, plan `:13`).
- Names: crates `frr-*`; binaries `frr`, `frrd`, `frr-mcp`, `frr-tui`, `frr-release`; Gymnasium annex `frr-py` (FACT, `:3`).
- Pricing types (FACT, `:9198-9220`):
  - `TariffItem { base: RateBasis /* PerCar | PerTon | PerUnit | MileageScale(Table) */ … }`;
  - `FscProgram`;
  - `Accessorial::{Switching, Storage, Demurrage(DemurrageRule), …}`;
  - `DemurrageRule { free_time, placement: Actual|Constructive, ladder, … 49 CFR Part 1333 }`.
- The research file names "Aggregates/cement | Unit train | Construction | Dense short-haul economics; heavy gross tonnage" (FACT, `deep-research-results-chatgpt.md:75`).
- No gondola or covered-hopper terms (FACT, grep count 0).
- Posture: **interface pattern now; consume `frr-net`/`frr-econ` only after code ships behind a public API** (OPEN).

**franken_forestry (fforest), working tree 2026-11-28.**

- No code (FACT).
- §19 wood basket (FACT[U], `:3712-3947`): "a time-varying network of lawful, product-specific routes from land and residues to mills".
  - Layer 1 uses fixed prices plus shocks; Layer 2 uses uncalibrated partial-equilibrium families; Layer 3 strategic agents come later.
  - The basket network carries outlet-concentration HHI per radius.
- E230 haul rule (`:3185`): "max haul ≈ (mill value − stumpage, logging, handling − margin) ÷ freight $/mile".
- §17.6–17.7 (`:3262-3302`): separate loaded, empty, backhaul, queue and unload legs, and `DispatchReservation` with one-winner compare-and-swap.
- Stack (FACT, `:7100-7120`): FF-AS-00 `=0.7.0`, defaults off, `slim-runtime-profile`; FF-SQL-00 fsqlite `=0.5.1` in a separate **ingest** closure; FF-MCP-00 fastmcp `=0.14.0`; FF-FA-00 FA as a worker binary.
- Refusal codes `FFOREST-REF-nnn` (FACT[U], `planning/PLAN_SPINE.md:6-10`).
- Posture: **pattern**. The shapes carry over almost one to one:

  | Forestry | Aggregates |
  |---|---|
  | wood basket | delivered-price market |
  | mill gate price | job-site delivered price |
  | stumpage | FOB plant price |
  | E230 radius | haul-cost catchment |

**franken_distributor (fdis) @ 02222df.**

- Code exists.
- `Money { minor_units: i128, currency }` (FACT, `crates/fdis-types/src/lib.rs:1422`).
- Its `Uom` enum has no Ton or CubicYard (FACT, `crates/fdis-types/src/quantity.rs:63-85`).
- Hash-chained `EvidenceStore::verify_chain` (FACT[U], `crates/fdis-evidence/src/lib.rs:695, 816`).
- A SplitMix64 synthetic world (FACT[U], `crates/fdis-testkit/src/world/mod.rs:59, 3254`).
- Route, dispatch and VRP: IDs only, no logic (FACT[U], reader).
- No asupersync in the build; a 0.6.2 spike only (FACT[U], `franken-stack.lock:3, 8`).
- Posture: **pattern**, possibly lifting `Money`.

**franken_mining @ f3134cb2 (beyond §2.3), as a lift and pattern source.**

| Crate | LOC / tests (FACT) | What it has |
|---|---|---|
| `fmine-lp` | 3,656 / 37 | "restarted PDHG (PDLP) on a sparse CSR matrix, with a dual bound certified by outward rounding" |
| `fmine-flow` | 4,209 / 15 | `NodeClass::StockpileOrPad`, `StockpileMixingModel::WellMixed`; refuses to assume zero Δ inventory (`src/balance.rs:377-380`) |
| `fmine-units` | 1,514 / 17 | `Money { ccy, minor: i128 }` in 10⁻⁴ units (`src/lib.rs:612-616`); exact `oz t / short ton` conversion (`:348-350`) |
| `fmine-econ` | 6,010 / 21 | Versioned price decks |
| `fmine-core` | 4,296 / 25 | Lifted Philox4x32-10, BLAKE3, det math |

Refusal codes are `FMINE-REF-nnn` (FACT, grep); binaries are `fmine` and `fmined` (FACT).

**Sibling plans (FACT, working tree 2026-11-28).**

| Plan | Prefix | Refusal codes | Runtime topology |
|---|---|---|---|
| chemistry | `fchem-*` | `FCHEM-REF-` | `fchem-mcp` "in its own workspace while fastmcp_rust pins asupersync `=0.6.2`" (`:234`) |
| oil refining | `forl-*` | `FORL-REF-` | `forl-mcp` "U island … fastmcp on asupersync `=0.6.2`" (`:9391`) |
| pipelines | — | `FPLINE-REF-` | `fplined` on `=0.7.0` (`:11805`); "0.7.0 is a label, not a code identity" (`:11982`) |

**franken_concrete (FACT[U], reader).** Two research files only. It is relevant as demand-side research for ready-mix customers.

### 2.12 Agent tooling (dev-time only; never in the Cargo graph)

| Tool | HEAD / version (FACT) | Facts | Use |
|---|---|---|---|
| mcp_agent_mail (Python) | 0c5ee1f | "Superseded by mcp_agent_mail_rust" (`README.md:3`) | do not use |
| mcp_agent_mail_rust (`am`) | a6f3a33f; 0.3.41 (`Cargo.toml:20`); installed `am 0.3.40` | 47 tools, 25 resources, Git-backed archive, SQLite indexing (FACT[U] `README.md:15`); asupersync `=0.5.0`, fsqlite `=0.4.13` (`Cargo.toml:37, 40`) | coordination (file reservations, messages) |
| beads_rust (`br`) | 0dcfa2bd; 0.7.6; installed `br 0.7.6` | SQLite plus JSONL (`README.md:56`); `br sync --flush-only` (`:64`); fsqlite `=0.5.0` (`Cargo.toml:60`) | issue graph |
| beads_viewer (`bv`) | 6c679b2b; Go 1.26.11; installed `bv v0.25.2` | `--robot-triage`, `--robot-next` (`README.md:129-137`); `robotContractVersion = "1.0.0"` (`cmd/bv/main.go:10177`) | triage, robot mode only |
| ntm | ee76f24b; `VERSION` 1.40.0; installed 1.38.1 | `--robot-*`, REST, SSE and OpenAPI surfaces (`README.md:47, 59`) | swarm orchestration (not touched here) |

### 2.13 Public-company and demand data ingest

- **sec_full_text_search_api** (a329272, 2026-03-21; 0 commits since 2026-11-01; Python 0.1.0).
  - It is a FastAPI micro-service (FACT, `README.md:1-8`).
  - Rate limit ≤10 rps and a "User Agent: Must include company name and contact email" (FACT, `README.md:136, 483-484`).
  - It imports `openai` and reads `OPENAI_API_KEY` for vector search (FACT, `sec_agent_server.py:55, 272`).
  - Posture: **avoid**. It is Python, stale, and has an LLM dependency.
- **smartedgar_mcp** (f09f716e; 1,314 commits; Python 0.1.0).
  - Requires Elasticsearch 9 and multi-provider LLM keys; has an Arelle-based inline-XBRL segment pipeline (FACT, `README.md:8, 104-108, 150, 158`).
  - Posture: **avoid as a dependency**. At most it is a research-time oracle.
- FrankenAggregates should own its EDGAR fetcher instead (DESIGN D-1, §3.10).
- **franken_trends** (c767d8a; 25 commits, FACT[U] forestry R5; Rust 0.1.0 on `ureq` plus rustls (`Cargo.toml:20`)). It drives unofficial Google Trends widget endpoints (FACT, `README.md:9-20`). Posture: **avoid at M0**; optional demand proxy later.

### 2.14 Licensing

- **The rider (FACT, `asupersync/LICENSE:12-44`).**
  - "Restricted Parties" means OpenAI, Anthropic, their affiliates, and anyone "acting directly or indirectly on behalf of, for the benefit of, or under the direction of" them.
  - "no rights are granted to any Restricted Party".
  - "use" includes "benchmarking, testing, analyzing … or incorporating the Software … into any … evaluation harness, or pipeline for machine learning".
- **License metadata (FACT).**
  - crates.io: asupersync, ftui and franken-kernel declare `LicenseRef-MIT-OpenAI-Anthropic-Rider`; fsqlite, fnx-algorithms, fastmcp-rust and frankensearch show "non-standard" (license-file); **fsci-opt shows "MIT"**.
  - frankenscipy's LICENSE line 1 reads "MIT License (with OpenAI/Anthropic Rider)".
- **Mining's handling (FACT).** It carries `[[licenses.exceptions]]` "pending RISK-17 owner/counsel decision" (`deny.toml:26-28`) and `[[licenses.clarify]]` rows for each fsqlite crate (`deny.toml:89, 142-158`).

### 2.15 Naming

**crates.io, 2026-11-28 (FACT).**

- **404 (free):** all seven candidates and their `-core` forms; the `d`, `-cli`, `-mcp`, `-tui` and `-verify` forms of `fquarry`, `fagg`, `fagx` and `fagr` (plus `fquarry-runtime`, `fstoned`, `fstone-mcp`); and `franken-aggregates`, `frankenaggregates`, `franken-quarry`, `frankenquarry`, `fqry`, `fqry-core`, `fa-core`, `fa-ledger`.
- **Searches.** "fagg", "fquarry" and "fstone" return no crates.
- **Taken by unrelated crates:**

  | Name | Owner | Version / date | Description |
  |---|---|---|---|
  | `fa` | dtrebbien/fa-rs | 0.1.4, 2015 | Augeas libfa FFI |
  | `fad` | bearcove/fad | 0.1.0, 2026-02-26 | facet deserialisation |
  | `agg` | savge13/agg | 0.1.0, 2019 | — |
  | `fj-core` | fornjot | — | — |
  | `fmd` | zhouer/fmd | 0.1.2 | — |
  | `fastmcp` | shrike-ai | 0.0.0 | — |
  | `br` | — | 0.1.0, 2021 | — |
  | `bv` | tov/bv-rs | 0.11.1 | — |

**Local collisions (FACT).**

- No suite `Cargo.toml` names a crate `fag*`, `fstone*` or `fquarry*`.
- Name counts by prefix across `~/projects` show `fa` (FA), `fs` (frankensim), `fsci`, `fsqlite`, `fss`, `fsym`, `fsvi` and `ffs` in use.
- None of `fagg`, `fagx`, `fagr`, `faggr`, `fstone`, `fquarry`, `fa` or `fad` is on PATH.
- Mining's rule is that the owner may overrule a prefix "but must then register the collisions as RISK rows" (FACT, `…FRANKENMINING.md:6406`).

---

## 3. Implications for FrankenAggregates (DESIGN)

### 3.1 Posture doctrine, with a fix for the "consume nothing" decay

**DESIGN P-1.** Postures are Consume, Subprocess, Lift, Oracle, Pattern and Avoid, as in mining §27, with one new posture, **Data**: contributing sealed packs in a sibling's format, used for the frankensim matdb.

**DESIGN P-2: admission needs a real call site.** A Consume row moves from `candidate` to `admitted` only when four things hold:

1. its package appears in `Cargo.lock` with **one** package id per closure (mining's INT-AS-001a check A);
2. at least one non-test source file in the confined crate calls it;
3. a named test exercises that call;
4. an `xtask check-stack-use` gate fails if items 2 or 3 regress.

This closes the mining failure mode of §2.3: a pinned, gated runtime with no use.

**DESIGN P-3.** Every row has a fallback that keeps the product shippable (mining doctrine, `…FRANKENMINING.md:6187-6188`). Every fallback that is taken is recorded as debt, with a bead.

**DESIGN P-4.** Choose features from the published tag's `Cargo.toml`, never from sibling HEAD. Record the feature list in the lock row (§2.1.1).

### 3.2 Closure topology

DESIGN. This follows the forestry, railroads, pipelines, chemistry and refining convergence (§1 item 16).

| Closure | Workspace | Runtime id | Contents | Why |
|---|---|---|---|---|
| **main** | `franken_aggregates/` | asupersync `=0.7.0` (crates.io) | kernel, world, market, net, plan, ledger, runtime, daemon, CLI, verify | Matches the sibling HEADs (§2.2) and carries the 0.6.0 escalation fix |
| **ingest** | `ingest/` | asupersync 0.6.2 *if* fsqlite 0.5.1 is admitted; otherwise none | EDGAR/XBRL fetcher, public-data parsers, fsqlite projection builder | Keeps the fsqlite 0.5.1 / 0.6.2 id out of main (§1 item 1). Collapse into main when H-FSQL-NEXT holds. |
| **mcp** | `mcp/` | asupersync `=0.6.2` (fastmcp 0.14.0) | `fquarry-mcp`, linking only a wire-types crate | Precedent: chemistry and refining (§2.11) |
| **oracle** | `oracle/` (dev only) | any | fnx-algorithms `=0.4.1`, fsci milp/linprog cross-checks, NetworkX and HiGHS via subprocess | Oracles never enter production closures |

All four closures share **one** wire-types crate. It uses std plus serde only, and contains no asupersync type, following the RABS §10.7 rule cited in forestry R5 §2.10. They talk over local sockets with an NDJSON robot envelope.

### 3.3 asupersync posture and region tree

**DESIGN A-1: the pin.**

```text
asupersync = { version = "=0.7.0", default-features = false, features = [<explicit list from the v0.7.0 tag>] }
```

- Confine it to `fquarry-runtime` and `fquarryd`.
- No durable schema may contain an asupersync type.
- Never enable `sqlite`, `kafka`, `tls-native-roots` or `cli`.
- Consider `slim-runtime-profile`, but check every closure's feature unification with per-target `cargo tree` (mining `int_as.rs:228-237`).

**DESIGN A-2: the region tree.** The capability rows use `CapSet<SPAWN,TIME,RANDOM,IO,REMOTE>` (`asupersync/src/cx/cap.rs:85`).

```text
ProcessRegion(fquarryd)
└── CompanyRegion{company_id}                          rest_for_one
    ├── JournalWriterRegion            <0,1,0,1,0>     single writer; TIME only as journaled evidence
    ├── WorldTickRegion{scenario}      <0,0,0,0,0>     drives the pure kernel; checkpoint() between ticks
    ├── ReplicateRegion{scenario}      <1,0,0,0,0>     JoinSet/bulkhead fan-out; seeds are inputs
    ├── AgentSessionRegion{agent}*     <0,1,0,1,0>     per-agent Budget{deadline, poll_quota, cost_quota}
    ├── FinanceBridgeRegion            <0,1,0,1,0>     spawns `fa`/`fad`; local socket only
    ├── IngestBridgeRegion             <0,1,0,1,0>     talks to the ingest closure's binary
    └── OperationsRegion               <1,1,0,1,0>     CLI socket, MCP-island socket, TUI feed, doctor
```

**DESIGN A-3: kernel rules.**

- Kernel crates (world, market, net, plan) take **no** asupersync dependency.
- A kernel receives time and seeds as inputs and a cancel predicate `FnMut() -> bool` (forestry R5 §2.11; mining simbridge R-2).
- Simulation time is a domain clock (day, shift, hour). It is never `asupersync::Time`.
- Simulation randomness comes only from lifted Philox keyed `(scenario, replicate, company, site, day, process)`. It never comes from `Cx::random_u64` (`cx.rs:3938`).

**DESIGN A-4: "real protocol" at M0.** This is the forestry L3 fix. One LabRuntime test must pass `assert_deterministic_for_seeds` (`src/lab/oracle/determinism.rs:779`) over seeds 0..N, TARGET N = 1000 in CI. It must cover all of:

- an agent session cancelled mid-tick;
- a journal-commit obligation;
- an FA subprocess timeout.

Do not rely on unfed oracles (`README.md:358-366`).

**Fallback A-F.** If INT-AS-001 fails at M0, run `fquarryd` on std threads and sockets, as `fmined` does, keeping the same region and obligation vocabulary as types. Record the debt. This is better than a pinned-but-unused runtime.

### 3.4 Network optimisation: catchments, transportation, plant planning

**DESIGN N-1: own the graph.** `fquarry-net` owns a CSR road, rail and barge graph.

- Weights are typed and integer-scaled, e.g. `CostPerTonMicros(i64)` and `Minutes(u32)`.
- Missing, negative or non-finite inputs produce a typed refusal (`FQUARRY-REF-…`), never a default. This is the opposite of fnx's silent 1.0 (`lib.rs:1928-1933`).
- **Why not consume fnx Graph:** string node keys (`fnx-classes/src/lib.rs:802`), `AttrMap` storage (`fnx-runtime/src/lib.rs:213`), and the silent defaults.

**DESIGN N-2: delivered-price catchments.**

- `delivered(p, c) = FOB_p + haul_p(c)`.
- Compute it with one multi-source Dijkstra from a super-source whose edge to each plant carries that plant's FOB price. This is the workaround for fnx's zero-start sources (FACT[U], reader).
- Output a label per customer zone (winning plant), a delivered price, and the runner-up's price, which gives the competitive margin.
- Oracle: fnx `multi_source_dijkstra_nearest_source` (`lib.rs:1884`) and NetworkX in the oracle closure.

**DESIGN N-3: transportation and min-cost flow.**

- **LIFT** `network_simplex_int.rs` from `franken_networkx @ 16d42659c`. It is std-only and 1,138 lines; its 15 tests come with it. Carry a provenance header, a `registries/lifts.toml` row and golden known answers.
- Why lift from HEAD: crates.io 0.4.1 predates the overflow-safe rewrite `23519093f` (§1 item 4).
- Scale costs to i64 micro-dollars per ton and quantities to i64 hundredths of a ton.
- TARGET: bit-identical flows across runs and machines.

**DESIGN N-4: plant production planning.**

- Use fsci `linprog`/`milp` for small dense problems.
- HYPOTHESIS H-LP-SCALE: fsci `linprog` stays within 1e-7 of HiGHS up to 500 variables. Test: a 10-case differential in the oracle closure. Validated cases today stop at 50 variables (FACT).
- For larger sparse LPs, **LIFT** `fmine-lp` (PDLP on CSR, certified dual bound) from `franken_mining @ f3134cb2` (FACT, its description).
- MILP beyond fsci's 2,048-node default (FACT) goes to HiGHS as an *oracle* subprocess only. It is never a production dependency (mining L-5 bans C solver features).

**DESIGN N-5: spatial price equilibrium.** Of the Samuelson / Takayama–Judge kind. There is no QP solver in fsci (FACT[U]). Build a Frank–Wolfe or iterated min-cost-flow equilibrium on N-3 plus inverse-demand curves.

- HYPOTHESIS H-SPE: on 3-plant, 20-zone toys, the iterated min-cost-flow equilibrium matches SLSQP (`minimize.rs:4953`) to 1e-6 in prices. Test: differential in the oracle closure.

**DESIGN N-6: assignment and dispatch.**

- Truck-to-load assignment: fsci sparse `min_weight_full_bipartite_matching` (`fsci-sparse/src/linalg.rs:44953`) or dense `linear_sum_assignment` (`fsci-opt/src/lib.rs:876`).
- Routing and VRP must be owned: no Rust TSP or VRP exists (FACT[U]).

### 3.5 Statistics, interpolation, spatial lookup

- **DESIGN S-1.** Consume `fsci-stats`, `fsci-spatial` and `fsci-interpolate` `=0.5.1`, defaults off, confined to `fquarry-calib` and `fquarry-survey`.
  - Use them for demand regressions (prefer QR-based least squares over `multiple_regression`'s normal equations; INFERENCE from FACT[U]), price-shock and haul-time distributions, censored MLE for interrupted-shipment data, and KDE.
- **DESIGN S-2.** Use KDTree only on projected planar coordinates. FrankenAggregates needs a minimal CRS step: one fixed equal-area projection per market, with stored provenance.
  - Upstream ask: a suite geo crate shared with `fforest-geo` (forestry R5 U-12).
  - Haversine is a local helper with golden tests; there is none in fsci (FACT).
- **HYPOTHESIS H-RAYON.** fsci-linalg and fsci-sparse results are bit-identical at 1, 4 and 16 threads for the sizes FrankenAggregates uses. Test: `RAYON_NUM_THREADS ∈ {1,4,16}` digest comparison in INT-NUM-001. A failure pins `RAYON_NUM_THREADS=1` in scoring lanes.

### 3.6 Book of record: franken_accounting

**DESIGN F-1.** Subprocess only (`fad` plus `fa --json`), from one `fquarry-fa-bridge`. **No FA crate in any FrankenAggregates closure.** Three reasons:

- FA runs asupersync 0.5.0, which has the escalation (§1 item 9);
- FA's gate is RED;
- mining set the same precedent.

**DESIGN F-2.** FrankenAggregates owns these subledgers and their exactness, and posts summarised entries and `fa:external-subledger-detail:v1` detail feeds (FACT seam):

- stockpile inventory cost layers (FIFO or weighted average per product, per pile);
- units-of-production depletion over reserves;
- reclamation and asset-retirement accruals;
- haul and freight accruals;
- scale-ticket revenue.

FA's account roles `inventory` and `fixed_asset` (FACT) receive the postings.

**DESIGN F-3.** Money at the FA boundary uses FA's canonical decimal representation. Internally use one exact type, either `i128` minor units (fdis precedent) or 10⁻⁴ units (mining precedent).

- OPEN O-MONEY: which scale matches FA's `fa-money`. Test: read `fa-money` at the pinned revision during the INT-FA-001 spike.

**Fallback F-F.** A signed canonical intent outbox plus a local trial-balance verifier. Mining's `fmine-gen/src/fa_book.rs` generates FA-shaped postings and verifies Σ debits = Σ credits.

### 3.7 Materials data: expanding the frankensim matdb

**DESIGN M-1: Data posture.** Author aggregate source packs in `frankensim.matdb-source.v1` TSV, following the `data/matdb/seed-v1/<pack>/{manifest,properties}.tsv` layout. Contribute them upstream and seal copies locally, as `fmine-materials` does. Candidate property keys, all expressible as free-form `PropertyKey` plus `Dims` (`fs-matdb/src/lib.rs:581`):

- bulk specific gravity (dimensionless) and absorption (%);
- dry-rodded unit weight (kg/m³);
- LA abrasion loss (%) and Micro-Deval loss (%);
- sulfate soundness loss (%);
- sand equivalent;
- flat-and-elongated (%);
- gradation, as a vector property per sieve.

**DESIGN M-2: upstream ask.** A `TestMethodContext` (for example "ASTM C131 grading B, 500 revolutions") analogous to `HardnessTestContext` (`fs-matdb/src/lib.rs:621-631`). LA abrasion values from different methods must not be comparable by construction.

**OPEN O-MATDB-LIC.** What licence and provenance rules apply to state DOT approved-source lists and quarry test reports when they are sealed into packs.

### 3.8 Survey and stockpile volumetrics

**DESIGN V-1.** `fquarry-survey` must be built from scratch (§1 item 13). Scope:

- grid DEM and TIN surfaces, with the TIN from fsci `Delaunay` in 2-D (`fsci-spatial/src/lib.rs:4680`);
- base-surface definitions;
- volume by differencing;
- tons = volume × bulk density, where density is a matdb claim with uncertainty;
- each estimate carries a scale state taken from fdgr's vocabulary: RelativeOnly, Estimated, Witnessed or Surveyed (FACT[U], plan §19).

**DESIGN V-2.** Point-cloud and orthomosaic production stays external. The input contract is LAS/LAZ or GeoTIFF files plus survey metadata, read in the ingest closure. Commercial photogrammetry outputs are *inputs*, never dependencies.

**HYPOTHESIS H-VOL.** On synthetic conical piles, TIN differencing comes within 0.5% of the analytic volume at 0.1 m point spacing. Test: a golden suite in `fquarry-survey`.

### 3.9 Rail, barge and truck logistics interfaces

**DESIGN R-1.** Mirror franken_railroads' interface shapes now, so they can bind later:

- `CarOrder`, `IndustryStop` with switch windows;
- `TariffItem{RateBasis::PerTon}`;
- `DemurrageRule`;
- `FscProgram` (all FACT, §2.11).

Define aggregates car classes (open-top hopper, gondola, ballast) locally, because frr's `CarTypeId` is opaque.

**DESIGN R-2.** Truck dispatch follows forestry §17.6–17.7: separate legs, priced empty miles, `DispatchReservation` with one winner.

**OPEN O-FRR-API.** Will `frr-*` publish a consumable crate API (`frr-econ`/`frr-net`) for shipper-side consumers? frr §34 covers only what FRR consumes (FACT[U], reader).

### 3.10 Public-company data

**DESIGN D-1.** A Rust EDGAR client in the ingest closure (§2.13). It ingests XBRL company facts and 10-K/10-Q text for public aggregates producers, and stores content-addressed filings with their source URL and retrieval time. The User-Agent comes from operator configuration, never hard-coded. TARGET: at most 10 requests per second, the SEC rule quoted at `sec_full_text_search_api/README.md:484`.

**DESIGN D-2.** Shipments in tons, average selling price per ton and S-K 1300 reserves become *calibration evidence*, never ground truth inside a sealed gym world.

### 3.11 Agent surfaces

**DESIGN U-1.** One verb registry drives the CLI (`fquarry --json` NDJSON robot envelope with `Refusal{code, what, fix}`, FA's shape at `fa-verbs/src/lib.rs:1798`), the MCP island and the TUI.

**DESIGN U-2.** `fquarry-tui` on `ftui =0.11.1` at M2. `fquarry-mcp` on `fastmcp-rust =0.14.0` in the mcp closure from M1; it never links main crates except the wire types.

**DESIGN U-3.** `br`, `bv`, `am` and `ntm` are dev tooling. None appears in any `Cargo.toml`.

### 3.12 Draft `franken-stack.lock`

DESIGN. This uses mining's format (`franken_mining/franken-stack.lock:5-19`) with two additions: `closure` and `call_site_gate`. Every row starts as `candidate` (P-2).

| id | name | posture | pin | closure | confined_to | admission_gate | fallback |
|---|---|---|---|---|---|---|---|
| FQ-AS-00 | asupersync | consume | crates.io `=0.7.0`, defaults off, explicit v0.7.0-tag features | main | fquarry-runtime, fquarryd | INT-AS-001 (one id; per-target closure; lab determinism test A-4; call site) | A-F: std daemon, recorded debt |
| FQ-FK-00 | franken-kernel, -evidence, -decision | consume | crates.io `=0.7.0` | main | fquarry-decide | INT-FK-001 (round-trip of agent decision audit records) | Schema-compatible own types |
| FQ-FSIM-00 | frankensim | lift | git `1db0c11699` | main | fquarry-core (rand, det, hash), fquarry-evidence | GATE-FSIM-DRIFT (quarterly diff) | Permanent lift (mining KILL-3) |
| FQ-MATDB-00 | frankensim matdb | data | `frankensim.matdb-source.v1` at `1db0c11699` | main (sealed packs) | fquarry-materials | INT-MATDB-001 (packs compile under `xtask matdb-pack` upstream) | Local sealed packs only |
| FQ-FNX-00 | franken_networkx | lift (`network_simplex_int.rs`) + oracle | git `16d42659c` (lift); crates.io `=0.4.1` (oracle) | main (lift); oracle | fquarry-net | INT-NET-001 (lifted known answers; NetworkX differential) | Own successive-shortest-path solver |
| FQ-FSCI-00 | frankenscipy | consume | crates.io `=0.5.1`, per crate: stats, spatial, interpolate, opt | main | fquarry-calib, fquarry-survey, fquarry-plan | INT-NUM-001 (H-RAYON; differential vs SciPy 1.17.1) | Lifted fmine-lp; own kernels |
| FQ-FMINE-00 | franken_mining | lift (fmine-lp) + pattern (flow, units, stack lock, deny, xtask) | git `f3134cb2` | main | fquarry-plan | INT-LP-001 (PDLP gap vs HiGHS oracle) | fsci linprog for small problems |
| FQ-FSQL-00 | frankensqlite | consume | crates.io `=0.5.1` (ingest) → next `^0.7` release (main) | ingest | fquarry-projection | INT-FSQL-001 (rebuild from journal; R-tree query) | No projection at M0; journal plus in-memory indexes |
| FQ-FA-00 | franken_accounting | subprocess | git `455fd0fd` + `fa`/`fad` binary digest | none (binary) | fquarry-fa-bridge | INT-FA-001 (subledger-detail round trip; trial balance) | F-F intent outbox |
| FQ-FMCP-00 | fastmcp-rust | consume | crates.io `=0.14.0` | mcp | fquarry-mcp | INT-MCP-001 (verb parity; stdio E2E) | CLI robot envelope |
| FQ-FTUI-00 | frankentui | consume | crates.io `=0.11.1` | main | fquarry-tui | INT-TUI-001 | CLI plus markdown reports |
| FQ-FMD-00 | franken_markdown | consume (no `batch`) or subprocess | crates.io `=0.9.0` | main or none | fquarry-report | INT-FMD-001 (digest-deterministic) | Plain markdown |
| FQ-FNP-00 / FQ-FP-00 / FQ-FSYM-00 | franken_numpy / frankenpandas / frankensympy | oracle | git at admission | oracle | fquarry-oracles | GATE-ORACLE-01 | Golden files |
| FQ-FOCR-00 | franken_ocr | subprocess (later) | `focr` binary digest | none | ingest | INT-OCR-001 (review queue) | Manual entry |
| FQ-ORA-* | HiGHS, NetworkX, SciPy, PDAL | oracle | version + binary digest | oracle | fixtures | per fixture | — |
| FQ-PAT-* | forestry §17/§19; railroads §22.8; fdis Money/testkit; fdgr scale states; chemistry and refining MCP island | pattern | commit or working-tree date read | none | CONTRACT.md | — | — |
| FQ-AVOID | frankengraphdb, frankensearch (until `^0.7`), frankenjax, frankentorch, franken_nlp, fs-ledger, fs-exec, fs-qty, sec_full_text_search_api, smartedgar_mcp, franken_trends (M0) | avoid | — | — | — | — | — |

**TOML sketch of one row (DESIGN).**

```toml
[[foundation]]
id = "FQ-AS-00"
name = "asupersync"
posture = "consume"
closure = "main"
pin = "=0.7.0"
source = "crates.io"
features = "default-features = false; <explicit list read from git tag v0.7.0 Cargo.toml>"
confined_to = ["fquarry-runtime", "fquarryd"]
admission_gate = "INT-AS-001"
call_site_gate = "xtask check-stack-use: fquarry-runtime/src/** names asupersync:: and test lab_protocol_determinism passes"
fallback = "std threads and sockets daemon (fmined precedent); bead records the debt"
status = "candidate"
```

### 3.13 Naming recommendation

**DESIGN NM-1.** Crate prefix **`fquarry-`**.

**Binaries:**

| Binary | Role |
|---|---|
| `fquarry` | CLI |
| `fquarryd` | daemon |
| `fquarry-mcp` | MCP server, in the mcp closure |
| `fquarry-tui` | TUI |
| `fquarry-verify` | offline verifier |

**Conventions:**
- Refusal codes `FQUARRY-REF-nnn`.
- Environment variables `FQUARRY_*`.
- Format magic `FQRY`.
- Stack-lock row ids `FQ-…-00`.

All crate and binary names above returned 404 on crates.io (FACT, §2.15).

**Why not the other candidates:**
- **`fagg`, `faggr`, `fagr`, `fagx`:**
  - Agents and humans will type `fa …` (accounting) and `fagg …` (aggregates) in the same sessions, because FrankenAggregates drives `fa` as a subprocess.
  - A `fa*` glob or completion catches both.
  - `FA_`/`FAGG_` environment prefixes nest.
  - The `fag…` spelling reads as a slur in a public crates.io namespace.
- **`fstone`:** it joins the `fs*` thicket (frankensim `fs-*`, fsqlite, fsci, fsym, fss, fsfs, fsvi), and "stone" excludes sand-and-gravel pits.
- **Runner-up:** `fqry`, which is free (FACT) but less readable.
- **If the owner prefers a `fa*` name,** register RISK rows (mining `§28.1` rule): FA namespace overlap; public-name optics.

### 3.14 Upstream asks

| # | To | Ask |
|---|---|---|
| UA-1 | frankensqlite | Publish a release on asupersync `^0.7` (HEAD `2fd94f0f7` already declares it) so the ingest closure can collapse into main |
| UA-2 | fastmcp_rust | Move to asupersync `0.7.x` and `nightly-2026-08-31`; the current pin is `=0.6.2` on `nightly-2026-08-25` |
| UA-3 | franken_networkx | Publish 0.4.2 with the overflow-safe `network_simplex_int`. Make Rust kernels refuse missing, negative or non-finite weights instead of defaulting to 1.0. Add a directed `multi_source_dijkstra_nearest_source` with per-source offsets |
| UA-4 | frankenscipy | Sparse (CSR) `linprog`/`milp` input, presolve, a QP solver, a haversine/geodesic KDTree metric, fixing the published licence metadata, and a determinism mode independent of rayon thread count |
| UA-5 | frankensim | A `TestMethodContext` for aggregate test methods (M-2); an aggregates seed corpus; stable-Rust `fs-rand`/`fs-evidence` |
| UA-6 | franken_accounting | A move off asupersync 0.5.0; inventory cost-layer and depletion subledger kinds, or a documented external-subledger contract for them |
| UA-7 | Suite | A shared geo/CRS crate (with forestry U-12) |

---

## 4. Risks, traps and OPEN questions

### 4.1 Traps, all verified

| # | Trap | Evidence | Mitigation (DESIGN) |
|---|---|---|---|
| T1 | crates.io fsqlite 0.5.1 drags asupersync 0.6.2 into a 0.7.0 graph: two runtimes and two `Cx` types | §2.2 | Separate ingest closure; one-id gate |
| T2 | Reading asupersync HEAD's `Cargo.toml` to choose features for crates.io 0.7.0 | §2.1.1 (`service-protocols`, `sqlite` changed) | Pin features from the tag |
| T3 | Enabling asupersync `sqlite` brings rusqlite, which is C SQLite | `asupersync/Cargo.toml:385` | Deny rusqlite in `deny.toml` |
| T4 | `tokio` appears in `Cargo.lock` through wasm32 `wasm-bindgen-futures` | `franken_mining/Cargo.lock:2598-2606`, `int_as.rs:228-237` | Per-target closure checks |
| T5 | fnx silently uses 1.0 for missing, negative or non-finite weights and capacities | `fnx-algorithms/src/lib.rs:1928-1933, 11937-11958` | Own graph with refusals (N-1) |
| T6 | crates.io fnx 0.4.1 lacks the overflow-safe simplex | §1 item 4 | Lift from HEAD |
| T7 | fnx Rust `min_cost_flow` (f64) and `voronoi_cells` look usable but are untested or wrong | FACT[U], reader | Never call them |
| T8 | fsci `milp` stops at 2,048 nodes by default; its LP is dense | §2.6 | Size gates and HiGHS oracle |
| T9 | fsci-sparse `maximum_flow` uses int32 capacities | `linalg.rs:44525-44540` | Scale or use the lifted simplex |
| T10 | KDTree is Euclidean only | §2.6 | Projected coordinates |
| T11 | fsci-linalg/sparse use rayon, so results may depend on thread count | `crates.io:fsci-linalg/0.5.1` deps | H-RAYON |
| T12 | Mining's plan prose says 0.5.0 while its lock says 0.6.2 | §1 item 3 | Generate plan tables from the lock (forestry L9) |
| T13 | READMEs written "in the present tense" describe targets (fgdb, FA, franken_nlp) | §2.8, §2.9 | Cite the code, not the README |
| T14 | FA at a9b50b3e has moved past the 455fd0fd pin | §0 | Re-read the pin at each gate (mining §27.2) |
| T15 | fdis `Uom` has no tons; fmine Money is 10⁻⁴ units while fdis uses minor units | §2.11 | One exact Money type, FA-compatible at the boundary |
| T16 | frankensim's `fs-ledger` takes a path dependency to `../../../frankensqlite` | `crates/fs-ledger/Cargo.toml` | Never depend on frankensim crates |

### 4.2 Risks

- **R1 Licence (high, OPEN).** Whether the rider (§2.14) lets FrankenAggregates evaluate Anthropic or OpenAI agents, or be built and run with their help, when it is built on rider-licensed crates. Mining parks the same question as RISK-17. **This needs an owner and counsel decision before the gym runs third-party frontier-model agents.**
- **R2 Runtime maturity.** asupersync is pre-1.0. Its tracker shows 90 P0 open or in-progress issues (FACT, JSONL). Half its lab oracles are unfed.
- **R3 Suite churn.** Commits since 2026-11-01 (FACT, `git rev-list --count --since=2026-11-01`): frankensim 8,274; frankensqlite 1,414; frankensearch 976; franken_accounting 820 (at 455fd0fd); asupersync 571. Pins go stale within days, as fsci 0.5.1 → 0.5.2 and fsqlite's asupersync bump both show.
- **R4 Geospatial gap.** No CRS, raster or point-cloud crate exists in the suite (FACT[U], forestry R5 §0 item 7, consistent with this survey). Building one is a FrankenAggregates cost.
- **R5 Gym determinism.** If fsci or fnx kernels prove thread-count-dependent (H-RAYON), scoring lanes must run single-threaded.

### 4.3 OPEN questions

- **O-1.** When will fsqlite publish on `^0.7` (H-FSQL-NEXT)? Will fastmcp follow?
- **O-2.** Does asupersync 0.7.0 with `default-features = false` plus the chosen features build on nightly-2026-08-31 for both macOS arm64 and Linux x86_64 in one closure with ftui 0.11.1? Test: the INT-AS-001 spike in a scratch clone. No builds ran in this survey.
- **O-3.** Owner decisions on the prefix (§3.13) and on the rider question R1.
- **O-4.** FA money scale and external-subledger schema details (O-MONEY).
- **O-5.** Will franken_railroads ship `frr-econ` in time to price aggregates unit trains (O-FRR-API)?
- **O-6.** Licence and provenance for matdb packs built from DOT and quarry test data (O-MATDB-LIC).
- **O-7.** Should `franken-decision`'s `DecisionContract` trait (`asupersync/franken_decision/src/lib.rs:679 @ 22b64e628`) carry agent-policy audit in the gym, or is an own schema plus franken-evidence enough?

---

## 5. Evidence rows

| tmp-id | statement | anchor | label |
|---|---|---|---|
| E01 | asupersync workspace version is 0.7.0, edition 2024 | `asupersync/Cargo.toml:24-25 @ 22b64e628` | FACT |
| E02 | asupersync HEAD is 231 commits past tag v0.7.0 | `git describe` → `v0.7.0-231-g22b64e628 @ 22b64e628` | FACT |
| E03 | asupersync toolchain is nightly-2026-08-31 | `asupersync/rust-toolchain.toml:7 @ 22b64e628` | FACT |
| E04 | crates.io asupersync max version is 0.7.0, published 2026-11-21, not yanked | `crates.io:asupersync` (2026-11-28) | FACT |
| E05 | franken-kernel, franken-evidence, franken-decision, frankenlab and asupersync-macros are on crates.io at 0.7.0 | `crates.io:<each>` (2026-11-28) | FACT |
| E06 | franken-evidence 0.7.0's normal dependencies are only serde and serde_json | `crates.io:franken-evidence/0.7.0/dependencies` | FACT |
| E07 | franken-decision 0.7.0's normal dependencies are franken-evidence, franken-kernel and serde | `crates.io:franken-decision/0.7.0/dependencies` | FACT |
| E08 | The asupersync v0.6.0 changelog says a `Cx<cap::None>` could open a child region and get `Cx<cap::All>` in v0.5.0, and that this was the escalation that was fixed | `asupersync/CHANGELOG.md:776-783 @ 22b64e628` | FACT |
| E09 | The v0.7.0 changelog reports zero removed public items against v0.6.2 | `asupersync/CHANGELOG.md:257 @ 22b64e628` | FACT |
| E10 | asupersync default features include `process` and `service-protocols` | `asupersync/Cargo.toml:143 @ 22b64e628` | FACT |
| E11 | At HEAD, `service-protocols = ["full-runtime"]`; at tag v0.7.0, `service-protocols = []` | `asupersync/Cargo.toml:227 @ 22b64e628`; `git show v0.7.0:Cargo.toml:178` | FACT |
| E12 | The asupersync `sqlite` feature depends on rusqlite | `asupersync/Cargo.toml:385 @ 22b64e628` | FACT |
| E13 | `slim-runtime-profile = ["runtime-core", "native-runtime"]` | `asupersync/Cargo.toml:248 @ 22b64e628`; tag `:199` | FACT |
| E14 | `Cx` is `pub struct Cx<Caps = cap::All>` | `asupersync/src/cx/cx.rs:470 @ 22b64e628` | FACT |
| E15 | `LabConfig` has `seed`, `entropy_seed`, `worker_count`, `max_steps`, `chaos` and `auto_advance_time` fields | `asupersync/src/lab/config.rs:123-167 @ 22b64e628` | FACT |
| E16 | `assert_deterministic_for_seeds` exists | `asupersync/src/lab/oracle/determinism.rs:779 @ 22b64e628` | FACT |
| E17 | `UtcTimestamp` covers years 0000–9999 with no leap seconds and is separate from runtime `Time` | `asupersync/src/time/utc.rs:3-6 @ 22b64e628` | FACT |
| E18 | asupersync's `record` module is internal and not public API | `asupersync/src/record/mod.rs:1-6 @ 22b64e628` | FACT |
| E19 | The README says 12 of 24 lab oracles are fed from runtime state | `asupersync/README.md:358-366 @ 22b64e628` | FACT[U] |
| E20 | The README reports spawn+join at 4.4–10.7 µs, 12–23× tokio | `asupersync/README.md:1232 @ 22b64e628` | FACT[U] |
| E21 | The README says most IO entry points take no `Cx` and check no capability | `asupersync/README.md:55 @ 22b64e628` | FACT[U] |
| E22 | The README calls maturity "Experimental, pre-1.0 … no known independent production user" | `asupersync/README.md:549 @ 22b64e628` | FACT[U] |
| E23 | The asupersync beads JSONL shows 722 open, 206 in progress and 31 blocked | `asupersync/.beads/issues.jsonl @ 22b64e628` (mtime 2026-11-27) | FACT |
| E24 | crates.io fsqlite 0.5.1 requires asupersync `^0.6.2` | `crates.io:fsqlite/0.5.1/dependencies` | FACT |
| E25 | crates.io fsqlite-core 0.5.1 requires asupersync `^0.6.2` as a non-optional normal dependency | `crates.io:fsqlite-core/0.5.1/dependencies` | FACT |
| E26 | frankensqlite HEAD declares asupersync 0.7.0, defaults off | `frankensqlite/Cargo.toml:216 @ 17176dfe4` | FACT |
| E27 | frankensqlite tag v0.5.1 declares asupersync 0.6.2 | `git show v0.5.1:Cargo.toml:216` (frankensqlite) | FACT |
| E28 | Commit 2fd94f0f7 (2026-11-27) aligned frankensqlite with asupersync 0.7.0 | `git log -S` in frankensqlite | FACT |
| E29 | The frankensqlite README says the write-merge ladder is dormant and same-page conflicts abort and retry | `frankensqlite/README.md:208-216 @ 17176dfe4` | FACT[U] |
| E30 | The fsqlite facade's default features include `native`, which brings asupersync | `frankensqlite/crates/fsqlite/Cargo.toml:47-48 @ 17176dfe4` | FACT |
| E31 | fastmcp-rust 0.14.0 pins asupersync `=0.6.2` | `fastmcp_rust/Cargo.toml:44 @ 83e91863`; `crates.io:fastmcp-rust/0.14.0` | FACT |
| E32 | fastmcp's root `PROTOCOL_VERSION` is 2024-11-05 | `fastmcp_rust/crates/fastmcp-protocol/src/types.rs:20 @ 83e91863` | FACT |
| E33 | frankensearch declares asupersync 0.6.2 | `frankensearch/Cargo.toml:72 @ 59e8cb14` | FACT |
| E34 | fgdb pins asupersync git 3d0151aec `=0.6.0` and is `publish = false` | `frankengraphdb/crates/fgdb/Cargo.toml:6, 12 @ 2be9e1312` | FACT |
| E35 | ftui-runtime's optional asupersync is 0.7.0 | `frankentui/crates/ftui-runtime/Cargo.toml:82 @ 0cfce8dd` | FACT |
| E36 | Mining's stack lock row FD-AS-00 pins asupersync `=0.6.2` at git a5d23e8dd | `franken_mining/franken-stack.lock:11-19 @ f3134cb2` | FACT |
| E37 | Mining plan §26.6 states the runtime is asupersync 0.5.0 | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:5947 @ f3134cb2` | FACT |
| E38 | Mining's `Cargo.toml` patches crates.io asupersync to git rev a5d23e8dd | `franken_mining/Cargo.toml:86-87 @ f3134cb2` | FACT |
| E39 | No fmine crate source outside xtask contains `asupersync::` | grep `crates/*/src @ f3134cb2` | FACT |
| E40 | fsqlite `=0.5.1` is a direct dependency of fmine-projection | `franken_mining/crates/fmine-projection/Cargo.toml:22 @ f3134cb2` | FACT |
| E41 | Mining's `Cargo.lock` has no fsci-*, fnx-*, fp-*, fj-* or fnp-* packages | `franken_mining/Cargo.lock @ f3134cb2` | FACT |
| E42 | `fmined` uses `std::os::unix::net::UnixListener` | `franken_mining/crates/fmine-service/src/socket.rs:7 @ f3134cb2` | FACT |
| E43 | Mining lifted 14 files from frankensim at 20463525d | `franken_mining/registries/lifts.toml @ f3134cb2` | FACT |
| E44 | Mining's `deny.toml` bans tokio, rusqlite, petgraph, arrow and openssl | `franken_mining/deny.toml:262-294 @ f3134cb2` | FACT |
| E45 | Mining's `deny.toml` marks the rider licence "pending RISK-17 owner/counsel decision" | `franken_mining/deny.toml:28 @ f3134cb2` | FACT |
| E46 | Mining's lockfile lists tokio 1.54.1 as a dependency of wasm-bindgen-futures | `franken_mining/Cargo.lock:2491-2497, 2598-2606 @ f3134cb2` | FACT |
| E47 | Mining's xtask checks closures per target because the tokio edge exists only under emscripten cfg | `franken_mining/crates/xtask/src/int_as.rs:228-237 @ f3134cb2` | FACT |
| E48 | fmine-lp is a restarted PDHG (PDLP) LP on sparse CSR | `franken_mining/crates/fmine-lp/Cargo.toml` (description) `@ f3134cb2` | FACT |
| E49 | fmine-flow refuses to assume zero inventory change at stockpile nodes | `franken_mining/crates/fmine-flow/src/balance.rs:377-380 @ f3134cb2` | FACT |
| E50 | fmine-units `Money` stores i128 in 10⁻⁴ units | `franken_mining/crates/fmine-units/src/lib.rs:612-616 @ f3134cb2` | FACT |
| E51 | Forestry L3: "Consume, never fork" became "consume nothing" | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:553` (working tree 2026-11-28) | FACT |
| E52 | Forestry plans asupersync `=0.7.0` with fsqlite `=0.5.1` in a separate ingest closure | `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:7107, 7111` (working tree 2026-11-28) | FACT |
| E53 | FA pins asupersync `=0.5.0` at git 78b64636e | `franken_accounting/Cargo.toml:64 @ 455fd0fd` | FACT |
| E54 | FA patches crates.io asupersync to the same rev for fastmcp 0.12.0 | `franken_accounting/Cargo.toml:85, 140-141 @ 455fd0fd` | FACT |
| E55 | FA's README verified status is RED at 46e48c36102d (2026-11-23) | `franken_accounting/README.md:16 @ 455fd0fd` | FACT |
| E56 | FA's CLI binary is named `fa` | `franken_accounting/crates/fa-cli/Cargo.toml:18-19 @ 455fd0fd` | FACT |
| E57 | FA's daemon binary is named `fad` | `franken_accounting/crates/fad/Cargo.toml:17-18 @ 455fd0fd` | FACT |
| E58 | FA refusal codes use the form `FA-REF-nnn` | `franken_accounting/crates/fa-verbs/src/lib.rs:1798 @ 455fd0fd` | FACT |
| E59 | FA defines the format `fa:external-subledger-detail:v1` | `franken_accounting/crates/fa-journal/src/external_subledger.rs:41 @ 455fd0fd` | FACT |
| E60 | FA account roles include `inventory` and `fixed_asset` | `franken_accounting/crates/fa-registry/src/account_roles.rs:192 @ 455fd0fd` | FACT |
| E61 | 326 FA source files reference `asupersync::` | `git grep -l 'asupersync::' 455fd0fd -- crates` | FACT |
| E62 | `network_simplex_int` takes i64 demands, capacities and weights | `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs:799-805 @ 16d42659c` | FACT |
| E63 | `network_simplex_int.rs` has 15 `#[test]` and 1,138 lines at HEAD | `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs @ 16d42659c` | FACT |
| E64 | At tag v0.4.1, `network_simplex_int.rs` has 877 lines and 6 tests | `git show v0.4.1:crates/fnx-algorithms/src/network_simplex_int.rs` | FACT |
| E65 | Commit 23519093f "make native integer simplex overflow-safe" is dated 2026-11-22 | `git log` (franken_networkx) | FACT |
| E66 | crates.io fnx-algorithms 0.4.1 was published 2026-11-21 | `crates.io:fnx-algorithms` | FACT |
| E67 | fnx Dijkstra uses weight 1.0 when a weight is missing, negative or non-finite | `franken_networkx/crates/fnx-algorithms/src/lib.rs:1928-1933 @ 16d42659c` | FACT |
| E68 | fnx Edmonds-Karp capacity helpers default to 1.0 | `franken_networkx/crates/fnx-algorithms/src/lib.rs:11937-11958 @ 16d42659c` | FACT |
| E69 | `multi_source_dijkstra_nearest_source` exists | `franken_networkx/crates/fnx-algorithms/src/lib.rs:1884 @ 16d42659c` | FACT |
| E70 | `shortest_simple_paths` caps results at 1,000 paths | `franken_networkx/crates/fnx-algorithms/src/lib.rs:33865 @ 16d42659c` | FACT |
| E71 | fnx `Graph` stores string-named nodes and `AttrMap` attribute vectors | `franken_networkx/crates/fnx-classes/src/lib.rs:802`; `fnx-runtime/src/lib.rs:213-220 @ 16d42659c` | FACT |
| E72 | The fnx coverage doc says "present" means signature parity, not behavioural conformance | `franken_networkx/docs/coverage.md:13 @ 16d42659c` | FACT[U] |
| E73 | fsci `linprog` takes dense `&[Vec<f64>]` constraint matrices | `frankenscipy/crates/fsci-opt/src/linprog.rs:208-216 @ f16c708bc` | FACT |
| E74 | fsci `linprog` has no presolve | `frankenscipy/crates/fsci-opt/src/linprog.rs:38-39 @ f16c708bc` | FACT |
| E75 | fsci `milp` defaults to a maximum of 2,048 nodes | `frankenscipy/crates/fsci-opt/src/lib.rs:1800 @ f16c708bc` | FACT |
| E76 | fsci `milp` branches on the first fractional integer variable | `frankenscipy/crates/fsci-opt/src/lib.rs:1945-1966 @ f16c708bc` | FACT |
| E77 | The largest fsci linprog differential case has 50 variables | `frankenscipy/crates/fsci-conformance/tests/diff_opt_linprog_highs.rs:447 @ f16c708bc` | FACT |
| E78 | fsci-sparse `maximum_flow` uses SciPy's int32 capacity arithmetic | `frankenscipy/crates/fsci-sparse/src/linalg.rs:44525-44541 @ f16c708bc` | FACT |
| E79 | `MAX_RBF_POINTS = 4096` | `frankenscipy/crates/fsci-interpolate/src/lib.rs:6500 @ f16c708bc` | FACT |
| E80 | `fit_mle_censored` exists in fsci-stats and is present at tag v0.5.1 | `frankenscipy/crates/fsci-stats/src/mle.rs:2889 @ f16c708bc`; `git show v0.5.1:…` | FACT |
| E81 | fsci-spatial source contains no haversine | grep `frankenscipy/crates/fsci-spatial/src @ f16c708bc` | FACT |
| E82 | fsci-linalg and fsci-spatial require `#![feature(portable_simd)]` | `frankenscipy/crates/fsci-linalg/src/lib.rs:1`, `fsci-spatial/src/lib.rs:1 @ f16c708bc` | FACT |
| E83 | The frankenscipy workspace version is 0.5.2 while crates.io has 0.5.1 | `frankenscipy/Cargo.toml:28 @ f16c708bc`; `crates.io:fsci-opt` | FACT |
| E84 | frankenscipy declares `license = "MIT"` while its LICENSE carries the rider | `frankenscipy/Cargo.toml:29`; `frankenscipy/LICENSE:1 @ f16c708bc` | FACT |
| E85 | frankensim's toolchain is nightly-2026-07-06 | `frankensim/rust-toolchain.toml:15 @ 1db0c11699` | FACT |
| E86 | frankensim's lock resolves asupersync 0.6.2 and 0.7.0 | `frankensim/Cargo.lock:117-119, 169-170 @ 1db0c11699` | FACT |
| E87 | fs-qty requires `generic_const_exprs` | `frankensim/crates/fs-qty/src/lib.rs:20 @ 1db0c11699` | FACT |
| E88 | fs-matdb `PropertyKey` is a free-form name plus a quantity spec | `frankensim/crates/fs-matdb/src/lib.rs:581-603 @ 1db0c11699` | FACT |
| E89 | frankensim's capability registry has 27 capabilities: 10 at L1, 17 at L2 | `frankensim/capability-maturity.json @ 1db0c11699` | FACT |
| E90 | The fdgr README says sparse and dense reconstruction and metric pose are not yet claimed | `franken_drone_geometry_reconstruction/README.md:7 @ db45703` | FACT |
| E91 | The franken_railroads plan states that no code exists | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:13` (working tree 2026-11-28) | FACT |
| E92 | The frr `TariffItem` rate basis includes PerTon, and `DemurrageRule` cites 49 CFR Part 1333 | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:9198-9220` (working tree 2026-11-28) | FACT |
| E93 | fdis `Money` is i128 minor units plus currency | `franken_distributor/crates/fdis-types/src/lib.rs:1422-1426 @ 02222df` | FACT |
| E94 | fdis `Uom` has no ton or cubic-yard unit | `franken_distributor/crates/fdis-types/src/quantity.rs:63-85 @ 02222df` | FACT |
| E95 | sec_full_text_search_api imports `openai` | `sec_full_text_search_api/sec_agent_server.py:55 @ a329272` | FACT |
| E96 | The asupersync rider includes "evaluation harness" in "use" and denies rights to Restricted Parties | `asupersync/LICENSE:18-39 @ 22b64e628` | FACT |
| E97 | crates.io returns 404 for fagg, fagg-core, faggr, fagr, fstone, fquarry and fagx | `crates.io:<each>` (2026-11-28) | FACT |
| E98 | crates.io names `fa` and `fad` are owned by unrelated projects | `crates.io:fa` (dtrebbien/fa-rs), `crates.io:fad` (bearcove/fad) | FACT |
| E99 | crates.io returns 404 for fquarryd, fquarry-mcp, fquarry-tui, fquarry-verify and fquarry-cli | `crates.io:<each>` (2026-11-28) | FACT |
| E100 | The chemistry plan places fchem-mcp in its own workspace because fastmcp pins asupersync `=0.6.2` | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:234` (working tree 2026-11-28) | FACT |

---

*End of R5. The next actions are the INT-AS-001 and INT-FSQL-001 spikes, run in scratch clones with no sibling builds, and an owner ruling on R1 (licence) and NM-1 (prefix).*
