# CONTRACT — `fquarry-runtime` (`crates/fquarry-runtime`)

Status: thin M0 candidate skeleton (`BD-001.02`, `WP-01`). Not `Implemented` in the plan §0.4 sense;
candidate status only until `BD-010`/`BD-011` supply live `INT-AS-001` witnesses and `BD-066` admits
`GATE-SUB-STABLE-01` and `GATE-STACK-USE-01` (§35.7).

## Purpose and Ownership

- Sole owner of `asupersync` and `asupersync::Cx` in the `main` closure (`ADR-RT-01`, `INV-RT-1`).
- Pinned dependency profile (`§35.4`): `asupersync = "=0.7.0"`, `default-features = false`,
  `features = ["slim-runtime-profile", "process"]`.
- Banned features kept strictly out of the resolved `main` feature union: `sqlite`,
  `service-protocols`, `simd-intrinsics`, and `nightly-outcome-try`.
- Future modules owned here (`§36.4`): regions/budgets/intake (`BD-010`), `supervise` (`BD-011`),
  and M1 `fa_bridge` spike (`BD-042`, split to `fquarry-fa-bridge` at M4).

## Inputs and Outputs (BD-001.02 Candidate Skeleton)

- Inputs: none (compile-time candidate dependency anchor for `xtask check-stack-use` and candidate
  builds on `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu`).
- Outputs: `candidate_profile() -> RuntimeCandidateProfile` exposing pinned version, feature list,
  resolved `asupersync::Cx` and `asupersync::process::Command` type names, and `admitted: false`.

## Invariants

- **INV-RT-1**: `main` resolves exactly one `asupersync` package ID per target; no other `main`
  crate depends directly on `asupersync`.
- **INV-SUB-1**: zero `franken_accounting`, `FrankenSim`, or `fsqlite` edges in `main`.
- **ADR-SUB-03**: targets stable Rust on `main`; recorded M0 fallback is `nightly-2026-08-31` for
  the identical feature profile if stable fails (admission decided by `BD-066`).

## Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-530` | 8 | Pin, feature union, duplicate runtime ID, or runtime witness fails (`xtask check-stack-use`) | `fquarry doctor --json` |

## What This Candidate Skeleton Does Not Claim

- Does NOT claim `GATE-SUB-STABLE-01`, `GATE-STACK-USE-01`, or `INT-AS-001` admission (`admitted`
  is unconditionally `false`).
- Does NOT execute live `Cx` intake, LabRuntime replay, subprocess supervision, or `fa --json`
  reconciliation (owned by `BD-010`, `BD-011`, and `BD-042`).
- Does NOT confer mandate, commit, execution, legal, qualification, or reserve-disclosure authority.
