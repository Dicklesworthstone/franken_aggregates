# CONTRACT — `xtask` (`crates/xtask`)

Status: scaffolded at BD-001.01 / BD-001.02 (WP-01, M0). Not `Implemented` in the plan §0.4 sense until
GATE-SCOPE-01 and GATE-STACK-USE-01 carry independent `fquarry-verify` `Pass` verdicts at BD-066/BD-067/BD-068.

## Purpose and Scope

`xtask` lives in the `main` closure and is excluded from the counted package ceiling (7 main packages at M0,
12 at M1; plan §36.4, INV-SCOPE-1). It owns workspace graph and scope enforcement, registry code generation,
lift checks, matdb-pack parity, and gate-record helpers.

Per Lesson L18 (`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §7.2), every `xtask` subcommand is registered in
the in-tree command allowlist (`crates/xtask/src/allowlist.rs`) with an owning bead, consumer, and kill criterion.
Unregistered subcommands are refused with exit code 2 (`FQUARRY-REF-492`).

## Registered Subcommands

| Subcommand | Owner | Consumer | Gate | Kill / Retirement Criterion |
|---|---|---|---|---|
| `check-allowlist` | BD-001.01 (WP-01) | BD-001, BD-067, BD-064, verification runner | GATE-SCOPE-01 | Retire only if superseded by an admitted verifier-native scope checker with parity receipts. |
| `check-stack-use` | BD-001.02 (WP-01) | BD-001, BD-066, BD-057, BD-067, verification runner | GATE-STACK-USE-01 | Retire only if superseded by an admitted verifier-native stack-lock checker with parity receipts. |
| `e2e-log` | WP-02/BD-017 | BD-017, non-bootstrap `tests/e2e/bd-*.sh`, BD-013, BD-068 | `GATE-VERIFY-01` | Retire only if superseded by a first-class `fquarry` subcommand emitting byte-identical §40.3 hash-linked step logs. |
| `forecast-day1` | BD-048 (WP-09) | BD-048, BD-020, BD-068 | GATE-FCST-01 | Retire once `fquarry-ledger::forecast_registry` (BD-008/BD-020) supersedes the standalone Day-1 tape writer with a byte-identical parity receipt. |
| `gen-verbs` | BD-002 (WP-01) | BD-002, BD-010, BD-019, BD-020, BD-024, BD-064, BD-067 | GATE-SCOPE-01 | Retire only if superseded by a verified registry compiler producing byte-identical `fquarry-cli` verb tables with parity receipts. |

Later beads add and register their own subcommands in `crates/xtask/src/allowlist.rs` and this table:
- `check-rider` (BD-019.01)
- `check-lifts`, `check-lift-drift` (BD-026)

---

## Contract Section: `xtask check-allowlist`

### Inputs

- Repository root (`--root <path>`, default `.`) containing root `Cargo.toml`, `rust-toolchain.toml`,
  `registries/scope.toml`, optional separate closures (`ingest/`, `mcp/`, `oracle/`), and optional live or
  fixture inventories (`registries/verbs.toml`, `registries/refusals.toml`, feature manifests, generated-source
  manifests, route/alias inventories, independence receipts, and oracle boundary inputs).
- Mode flags:
  - Default (bootstrap ceiling mode): enforces no package outside the active milestone scope, package count
    ceilings, dependency-direction and INV-SUB-1 banned-edge rules, feature-manifest rules, zero
    `.github/workflows` paths, `CleanBuildManifest` capture, and runner identity.
  - `--milestone <M0..M4>`: additionally enforces exact membership (every package required by the milestone
    scope is present in its closure) and non-empty `required_exit_stages` matching `--stage-registry <path>`
    when supplied.
  - `--control <id>` / `--controls-dir <path>` / `--run-controls`: evaluates one frozen GATE-SCOPE-01 control
    (`P1`, `N1`..`N12`) or the entire 1 + 12 frozen control suite and emits one `ScopeCheckEvidence` per control.
  - `--runner-kind <rch|dsr>` and `--runner-host <host>`: binds the `RunnerReceipt` (`RchWorker` or `DsrHost`,
    `clean_input_manifest: null` inside `CleanBuildManifest`, §40.5).
  - `--output <path>` / `--manifest-out <path>`: writes canonical JSON `ScopeCheckEvidence` and/or
    `CleanBuildManifest`.

### Outputs

- Canonical UTF-8 JSON (RFC 8785 JCS key order, compact, deterministic BLAKE3-256 digests) on stdout (and
  optionally to `--output`):
  - On pass (exit `0`): `ScopeCheckEvidence` (§36.4) carrying `scope`, `target`, `build_manifest`
    (`CleanBuildManifest` with `runner.clean_input_manifest = null`), `passed`, `attempted`, `required`,
    `controls`, `route_inventory`, and `independence` (`Custody`/`Recomputation` only when self-run; never
    asserts `Implementation` or `EmpiricalMeasurement` from UID alone).
  - On scope violation (exit `8`): structured refusal envelope carrying `FQUARRY-REF-534`, exit `8`,
    next action `fquarry doctor --json`, violation list, and the `ScopeCheckEvidence` payload.
  - On CLI usage error (exit `2`): structured refusal carrying `FQUARRY-REF-492`, exit `2`, next action
    `fquarry robot-docs tour`.
  - Exit code `1` is never emitted.

### Invariants Enforced

- **INV-SCOPE-1**: exact milestone membership and count ceiling (7 counted `main` packages at M0, 12 at M1,
  excluding `xtask`; ≤ 2 `ingest` packages through M1); zero `.github/workflows` paths at any depth; no
  out-of-milestone active routes or aliases.
- **INV-SCOPE-2**: clean immutable `CleanBuildManifest` covering source tree, generated sources, allowlisted
  environment, build scripts and proc macros, toolchain, lock checksums, feature union, and runner receipt;
  ambient non-allowlisted build env vars and mutated untracked generated sources fail or change the manifest
  digest; independence claims are typed and a UID-only rerun claiming `Implementation` or `EmpiricalMeasurement`
  is refused.
- **INV-SUB-1**: `main` carries no `franken_accounting`/`fa`, linked `frankensim`, or `fsqlite` dependency;
  `fquarry-wire` carries no `fquarry-core`, `fquarry-runtime`, or domain/driver edge; no back-edges against
  `drivers -> domain -> core -> wire`.
- **G-SCOPE-1 & G-SCOPE-2**: registry vs generated projections, active parser/alias/remedy parse checks,
  silent stand-in detection, and independent boundary oracle verification (Control 12, ADJ-E1-41).

### Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-534` | 8 | Active scope diverges from allowlist, clean build, runner, controls, or evidence | `fquarry doctor --json` |
| `FQUARRY-REF-492` | 2 | Invalid CLI invocation or unregistered `xtask` subcommand | `fquarry robot-docs tour` |

### What `xtask check-allowlist` Does Not Claim

- A producer run of `xtask check-allowlist` produces `ScopeCheckEvidence` only and at most `PassSelfVerified`;
  it never issues a qualifying GATE-SCOPE-01 `Pass` verdict (only `fquarry-verify` on an independent rerun does,
  ADR-SCOPE-03, INV-VERIFY-1).
- Crate membership and allowlist enforcement do not certify sealed custody (`GATE-SEAL-01`), accounting policy
  (`KAT-AGG-17`), or operational skill (`GATE-GYM-*`).
- A passing bootstrap check on an incomplete tree does not claim exact M0 membership (`--milestone M0` at
  BD-067 checks exact membership on the finished tree).

---

## Contract Section: `xtask check-stack-use`

### Inputs

- Repository root (`--root <path>`, default `.`) containing `franken-stack.lock` (or `--lock <path>`),
  root `Cargo.toml`, `rust-toolchain.toml`, optional `Cargo.lock`, and `crates/fquarry-runtime`.
- Graph resolution input:
  - `--metadata-json <path>`: real `cargo metadata --format-version 1 --filter-platform <triple>` JSON
    output for `--target <triple>` (`aarch64-apple-darwin` or `x86_64-unknown-linux-gnu`); or
  - Default offline workspace extraction from `Cargo.toml`/`Cargo.lock` (expanding `asupersync` v0.7.0
    `slim-runtime-profile` to `runtime-core` + `native-runtime`, E508).
- Runner & mode flags:
  - `--runner-kind <rch|dsr|RchWorker|DsrHost>` and `--runner-host <host>` (binds `RunnerReceipt`,
    never hosted CI, zero `.github/workflows` paths).
  - `--candidate-receipt --build-status <succeeded|failed:<reason>|pending:<why>>`: assembles a
    canonical `CandidateBuildReceipt` for `BD-066` with `admitted: false`, pairing `CleanBuildManifest`
    and `TargetGraph` (fails closed with `FQUARRY-REF-530` if the stack check has any violation).
  - `--control <NC1..NC6>` / `--controls-dir <path>` / `--run-controls`: executes one or all six frozen
    `BD-001.02` negative controls (`NC1_transitive_sqlite`, `NC2_duplicate_asupersync`,
    `NC3_short_or_head_commit`, `NC4_unreachable_checked_pin`, `NC5_fsqlite_in_main`,
    `NC6_feature_union_digest_drift`).
  - `--allow-fallback-nightly`: permits `nightly-2026-08-31` in `rust-toolchain.toml` per ADR-SUB-03
    only when explicitly opted in.
  - `--output <path>`: writes canonical UTF-8 JSON to disk in addition to stdout.

### Outputs

- Canonical UTF-8 JSON (RFC 8785 JCS key order, deterministic BLAKE3-256 digests) on stdout:
  - On pass (exit `0`): `StackCheckReport` carrying `verdict: PassSelfVerified`, `admission_state`
    (`CandidateOnly` while any `admission_witness` is `None`), `lock_digest`, `target_graphs`
    (`TargetGraph` with `target`, `toolchain`, `runner`, `lock_digest`, `graph_digest`,
    `runtime_package_ids`, `feature_union`, `feature_union_digest`, `exceptions`), and empty `violations`.
  - In `--candidate-receipt` mode: emits `CandidateBuildReport` wrapping `CandidateBuildReceipt`
    (`target`, `profile`, `toolchain`, `runner` with `clean_input_manifest = Some(digest(build_manifest))`,
    `build_manifest` with `runner.clean_input_manifest = None`, `target_graph`, `status`, and
    `admitted: false`). Exits `0` (`PassSelfVerified`) ONLY when `status == Succeeded`; any `Failed`
    or `PendingRunnerBuild` status exits `8` with `FQUARRY-REF-530` and an explicit typed violation
    (`CandidateBuildFailed` / `CandidateBuildPending`) so failed or unmet builds never pass silently.
  - On violation (exit `8`): structured refusal carrying `FQUARRY-REF-530`, exit `8`, next action
    `fquarry doctor --json`, and the typed `violations` list.
  - On CLI usage error (exit `2`): structured refusal carrying `FQUARRY-REF-492`, exit `2`, next action
    `fquarry robot-docs tour`.
  - Exit code `1` is never emitted.

### Invariants Enforced

- **INV-SUB-1**: `main` carries zero `franken_accounting`/`fa`, linked `FrankenSim`, or `fsqlite` edges;
  `frankensearch` and `frankengraphdb` are refused in every closure.
- **INV-SUB-4**: every `StackUseRecord` carries a full 40-hex commit or exact `=X.Y.Z` pin (never a short
  SHA or `HEAD`), an explicit §40.5 four-variant `EvidenceStatus` mirror (`CheckedAtPinnedSource`,
  `ObservedWorkingTree`, `ReportedInCompanion`, `NotReproducedHere`; any other variant refused), and
  pin reachability via a remote locator or `SourcePin.archive_bundle` before `CheckedAtPinnedSource` is
  accepted. `plan_evidence_bundle` stays `None` until `BD-057`.
- **INV-RT-1**: `main` resolves exactly one `asupersync` package ID per target; banned `asupersync`
  features (`sqlite`, `service-protocols`, `simd-intrinsics`, `nightly-outcome-try`, `default`,
  `full-runtime`, `ci-cross-platform`) are refused anywhere in the resolved `main` feature union.
- **G-SUB-1**: `graph_digest` and `feature_union_digest` are pure canonical functions invariant under
  manifest/node/feature reordering; recorded `TargetGraph` feature-union digests in `franken-stack.lock`
  must match the resolved graph; runner identity must be `rch`/`dsr` with zero `.github/workflows` paths.

### Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-530` | 8 | Lock schema, pin reachability, feature union, duplicate runtime ID, banned edge, digest drift, or runner check fails | `fquarry doctor --json` |
| `FQUARRY-REF-492` | 2 | Invalid CLI flags or unregistered `xtask` subcommand | `fquarry robot-docs tour` |

### What `xtask check-stack-use` Does Not Claim

- Produces candidate graph/build evidence and at most `PassSelfVerified` (`CandidateOnly` while
  `admission_witness` is `None`); never claims `GATE-SUB-STABLE-01`, `GATE-STACK-USE-01`, or
  `INT-AS-001` admission (`BD-066` decides admission after `BD-010`/`BD-011`).
- Offline workspace extraction does not substitute for live native candidate builds on both
  `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu` through `rch`.
- Does not verify `PlanEvidenceBundle` archive assembly (`BD-057` / `GATE-VERIFY-04`) or independent
  verifier custody (`fquarry-verify`, `BD-013`).

---

## Contract Section: `FMT-VERBS-1` (`registries/verbs.toml`) and `xtask gen-verbs`

Status: implemented at BD-002 (WP-01, M0); producer verification is `PassSelfVerified` until `fquarry-verify`
(BD-013) emits an independent verifier receipt and `GATE-SCOPE-01` (BD-067) passes on the finished M0 tree.

### Inputs

- `registries/verbs.toml` (`FMT-VERBS-1`, `schema_version = "fquarry.verbs.v1"`, §34.4, ADR-SURF-11, App. H.1):
  declares `[[verbs]]` rows (`VerbSpec`: `id`, `name`, `binary`, `bare_default`, `milestone`, `owner`, `proof`,
  `integration_available`, `aliases`, `kind`, `visibility`, `schemas`, `worlds`, optional `class`, `effects`,
  `caveats`, `budgets`, `retry`, `exits`, `docs`, `mcp`, `flags` with per-value `milestone` gating, `positionals`)
  and optional top-level `[[aliases]]` rows (`alias`, `target_verb`, `binary`, optional `milestone`).
- `registries/scope.toml` (ADR-SCOPE-02, §36.4): supplies the active `milestone` (`M0..M4`) and the admitted
  `verbs` allowlist. At M0, `registries/scope.toml` binds the exact 39-ID §34.7 M0 verb roster while preserving
  BD-001.01's `[[packages]]` entries byte-identically.
- CLI flags for `xtask gen-verbs`:
  - `--root <dir>` (default `.`), `--verbs <path>`, `--scope <path>`, `--out <path>`
    (default `crates/fquarry-cli/src/generated/verbs.rs`);
  - `--check`: read-only drift check verifying that `--out` is byte-identical to the regenerated source
    (exit `0` on match, exit `8` with `FQUARRY-REF-534` on drift or missing file);
  - `--check-roster`: read-only check verifying `registries/scope.toml` binds the exact §34.7 M0 verb roster
    (zero missing, zero extra such as `site.cockpit`, zero duplicates);
  - `--output <path>`: optionally write the canonical JSON report to disk.

### Outputs

- Generated Rust module `crates/fquarry-cli/src/generated/verbs.rs` (tracked automatically in
  `CleanBuildManifest.generated_sources` via `/generated/`):
  - `VERBS_SCHEMA_VERSION`, `REGISTRY_EDITION`, `ACTIVE_MILESTONE`, `EFFECTIVE_VERSION_HASH`;
  - `EXECUTABLE_VERBS: &[GeneratedVerb]` (only `binary == "fquarry"` rows where `milestone <= active_milestone`
    AND `scope.verbs` admits `id`, ordered strictly by `VerbId`, with flags and option values filtered to
    `<= active_milestone`);
  - `EXTERNAL_ADMITTED_VERBS: &[GeneratedVerb]` (admitted non-`fquarry` entries such as `verify.bundle` for
    `fquarry-verify`, kept separate from the `fquarry` executable lookup table).
- Canonical RFC 8785 JCS JSON report on stdout carrying `registry_digest` (raw `verbs.toml` BLAKE3-256),
  `scope_digest` (raw `scope.toml` BLAKE3-256), `generated_table_digest` (generated `verbs.rs` BLAKE3-256),
  `effective_version_hash` (domain-separated BLAKE3-256 over the canonical sorted joined projection under
  `"fquarry.verbs.effective.v1"`), `executable_verb_ids`, `external_admitted_verb_ids`, `omitted_verb_ids`,
  `pending_scope_roster_ids`, optional `roster_check`, and `status`/`exit_code`.

### Invariants Enforced

- **Byte stability & purity (App. H.1, ADR-SURF-11):** generation is a pure function of canonicalized registry
  and scope contents — independent of `TZ`, `LANG`, working directory, wall-clock time, and hash seeds. Permuting
  `[[verbs]]` or `[[aliases]]` row order in `registries/verbs.toml` produces byte-identical generated Rust source
  and identical `effective_version_hash`. Changing any byte of any joined row changes `effective_version_hash`
  and the generated source.
- **Strict `FMT-VERBS-1` validation:** refuses unknown fields (`#[serde(deny_unknown_fields)]`), missing required
  fields, duplicate `VerbId`, command-path or alias collisions within a binary, empty `WorldMask`, milestones
  outside `M0..M4`, forbidden exit code `1`, malformed refusal codes, duplicate/invalid flags or option values,
  and aliases targeting an absent row.
- **Milestone gating (ADR-SURF-11, ADR-SCOPE-02, §34.7, §34.8):**
  - Any verb row whose `milestone > active_milestone` OR whose `VerbId` is absent from `registries/scope.toml`
    is omitted completely from `EXECUTABLE_VERBS` and the generated source (including internal route lists).
  - Any flag or individual option value (e.g. `plant evaluate-slate --tier t1` bound to M1 on an M0 verb) whose
    `milestone > active_milestone` is omitted from the generated flag specification. If a flag declares
    non-empty `allowed_values` and zero values survive milestone gating, the flag itself is omitted completely
    (and `GeneratedFlag.allowed_values` uses `Option<&'static [&'static str]>` so `Some(&[])` rejects all
    values rather than collapsing to unconstrained `None`); `ref_flag_aliases` are filtered strictly to active
    flags. `xtask check-allowlist` enforces `OutOfMilestoneVerb`, `generated/verbs.rs` drift, `fquarry`-only
    remedy routing, alias milestone inheritance, and milestone-filtered remedy `allowed_values`.
  - M1 and later wiring beads add their own `verbs.toml` row and `scope.toml` binding; the generator and parser
    admit them with zero code changes once bound at that milestone, and keep them absent when unbound.
- **Row ownership (BD-002):** at M0, BD-002 writes ONLY the 8 BD-024.03 entry points (`triage`, `next`,
  `capabilities`, `robot-docs.tour`, `robot-docs.verb`, `robot-docs.refusal`, `robot-docs.schemas`, `doctor`),
  `verify.bundle`, and the M1 `action.simulate` absence-control row; remaining M0 roster IDs are reported in
  `pending_scope_roster_ids` until their owning wiring beads land their rows.

### Behavior of Registered Forms Above Milestone vs Unavailable Integration (§34.7)

| Case | Presence in Generated Parser | Exit Code | Refusal Code | Next Action |
|---|---|---:|---|---|
| Unregistered command path (`fquarry no-such-noun no-such-verb`) | Absent | `2` | `FQUARRY-REF-492` | `fquarry robot-docs tour` |
| Registered verb bound above active milestone or unbound in `scope.toml` (e.g. `fquarry action simulate` at M0) | Omitted completely | `2` | `FQUARRY-REF-492` | `fquarry robot-docs tour` |
| Registered option value bound above active milestone on an active verb (e.g. `plant evaluate-slate --tier t1` at M0) | Omitted from `allowed_values` | `2` | `FQUARRY-REF-492` | `fquarry robot-docs verb <command-path>` |
| Unknown flag, unknown positional argument, or repeated single-valued reference on an active verb | Rejected by parser | `2` | `FQUARRY-REF-492` | `fquarry robot-docs verb <command-path>` |
| Active verb held by the generated parser whose integration is unavailable (`integration_available = false`) | Present in `EXECUTABLE_VERBS` | `4` | `FQUARRY-REF-533` | `fquarry robot-docs tour` (never `492`) |

### Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-534` | 8 | Invalid `verbs.toml`/`scope.toml`, `--check` drift, missing generated file, or `--check-roster` mismatch | `fquarry doctor --json` |
| `FQUARRY-REF-492` | 2 | Unknown CLI flag or missing flag value on `xtask gen-verbs` | `fquarry robot-docs tour` |

### What `xtask gen-verbs` Does Not Claim

- Producer runs emit `pass_self_verified` (`PassSelfVerified`) and never close BD-002 or `GATE-SCOPE-01`; an
  independent `fquarry-verify` (BD-013) receipt is required to close the bead (ADJ-R1-3, Lesson L5).
- Does not perform cross-registry joins against `registries/refusals.toml` (BD-007) or `G-NEXT-1` remedy checks
  (owned by BD-024.03 once both BD-002 and BD-007 are in scope).
- Does not generate `fquarry-verify` argument parsing (`fquarry-verify` keeps its own small independent trusted
  code base, §36.4).
