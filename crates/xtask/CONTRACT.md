# CONTRACT — `xtask` (`crates/xtask`)

Status: scaffolded at BD-001.01 (WP-01, M0). Not `Implemented` in the plan §0.4 sense until GATE-SCOPE-01
carries an independent `fquarry-verify` `Pass` verdict at BD-067/BD-068.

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
| `forecast-day1` | BD-048 (WP-09) | BD-048, BD-020, BD-068 | GATE-FCST-01 | Retire once `fquarry-ledger::forecast_registry` (BD-008/BD-020) supersedes the standalone Day-1 tape writer with a byte-identical parity receipt. |

Later beads add and register their own subcommands in `crates/xtask/src/allowlist.rs` and this table:
- `check-stack-use` (BD-001.02)
- `gen-verbs` (BD-002)
- `e2e-log` (BD-017)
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
