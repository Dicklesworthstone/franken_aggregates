## Appendix H — Registries, formats and consolidated registers

### H.1 Registries

Registries are versioned TOML files under `registries/`. They are the single source from which code, documentation and
checks are generated. A registry change is a reviewed commit, and `xtask` regenerates everything derived from it
byte-stably. Agents read the scoped contracts through the registered routes `fquarry robot-docs schemas`,
`fquarry robot-docs verb <command-path>...` and `fquarry robot-docs refusal <code>` (§34.7), and never edit
registries. In this plan, the tables in H.2–H.5 and I.3 are generated from the part registers by
`planning/tools/assemble_plan.py`; `planning/plan_parts/GEN_registers.md` is the consolidated audit view.

**DESIGN (registry loader).** `fquarry-core::registry` (BD-007) loads each registry strictly. It refuses an unknown
field, a duplicate key and an unsupported version, returns typed rows, and records the canonical content digest in
`RegistryCutRef`. Generators that run before BD-007 lands parse their own registry. *Why:* every runtime reader then
sees the same rows and the same digest that §34.4 persists in the registry cut.

| Registry | Holds | Generates or feeds | Format | Defined in |
|---|---|---|---|---|
| `registries/verbs.toml` | every `fquarry <noun> <verb>`, flags, worlds, exit codes, refusal codes, `next_actions` templates | CLI verb table, robot-docs, MCP projection | FMT-VERBS-1 | §34 |
| `registries/refusals.toml` | every typed refusal: code, kind, exit, retry class, remedy and docs | wire refusals (FMT-ENV-1), robot-docs, App. I | — | §§12, 34 |
| `registries/action_classes.toml` | action classes and their capability and mandate bindings | admission, verb registry | — | §§33–34 |
| `registries/forecast_lanes.toml` | registered public-release forecast lanes, targets, cutoffs and vintage rules (RL-AGG-01..05, written by BD-048 on Day 1; BD-024 reads it) | forecast intake, verb registry, monitor lanes | — | §§11, 34 |
| `registries/witness_policy.toml` | witness-completeness and verification policy bindings per route | admission, verb registry, verifier checks | — | §34 |
| `registries/sources.toml` | every public data source: URL, publisher, grain, cadence, licence tier and use terms | mirror schedule, licence lint, App. E | FMT-DATASRC-1 | §38 |
| `registries/m0_week1_mirror.toml` | resolved M0 Week-1 priority mirror endpoint roster (one publisher, terms receipt, parser and cadence per ID) | Week-1 mirror schedule, MVC-0 corpus | FMT-DATASRC-1 | §38 |
| `registries/dialects.toml` | per-source parse contracts: columns, units, basis, CRS, PII strip, structural subtotals | ingest adapters | FMT-DIALECT-1 | §38 |
| `registries/scope.toml` | milestone-locked crate, module and verb allowlists (M0 and M1 verb rosters, §34.7) | `xtask check-allowlist` (GATE-SCOPE-01) | — | §36 |
| `registries/lifts.toml` | code lifted from sibling repositories, with source commit and licence | lift checks | — | §37 |
| `registries/rider_dispositions.toml` | signed rider dispositions tied to the pinned LICENSE digest | GATE-LIC-01 | FMT-RIDER-1 | §38 |
| `registries/power_register.toml` | per-gate sample size (`n_req`), MDE, `ρ`, registered tail and projected date (Lesson L8) | gate arithmetic and sizing checks | — | §§7.2, 41.3 |
| `registries/service_objectives.toml` | per-decision service objectives (ticket-to-cut lag, dispatch comparison p95, replan time, staleness, worlds per core-hour, storage per site-year, restore time) with their derivation from decision deadlines | read-route freshness, verification-runner SLO checks | — | §34 |

Every `registries/*.toml` path and every registry basename cited anywhere in the plan must have a row here.
`planning/tools/assemble_plan.py` fails assembly otherwise (ADJ-E1-37). Not registries: `distribution_targets.toml`
(a rejected rider workaround, App. F.1). *Why:* a registry an implementer cannot find in the inventory has no owner,
schema or consumer, and drift between prose and inventory is caught at assembly instead of review.

### H.2 Formats

<!-- GEN:FMT -->

### H.3 Upstream asks

Each ask names the owning repository, the exact change requested and the fallback if the owner declines. A declined
ask is never waited on: the pre-named fallback is used instead. Admitting that fallback needs its own scoped receipt,
so an `exit` stage that depends on the ask still needs passing evidence or an admitted fallback (§45.1, ADJ-R1-2).

<!-- GEN:UA -->

### H.4 Invariants

<!-- GEN:INV -->

### H.5 Guards

<!-- GEN:GUARDS -->
