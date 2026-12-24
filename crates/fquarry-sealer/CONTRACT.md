# `fquarry-sealer` Contract (WP-05 / BD-012, GATE-SEAL-01)

## Purpose and Scope

`fquarry-sealer` is the dedicated OS-principal custody boundary for FrankenAggregates
(`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §§32.3, 32.6–32.9, 36.4, `ADR-SEAL-01`, `ADR-LEDGER-04`).
At M0 it qualifies the bounded synthetic custody fixture (`GATE-SEAL-01` M0 exit) across four
modules:

- `seeds` — sealer-private secret seed derivation, opaque handle issuance (`INV-SEAL-1`), and
  private `0700`/`0600` CAS storage via `fquarry-ledger::CasStore`.
- `truth` — bounded synthetic custody fixture, pre-execution frozen-artifact admission
  (`FQUARRY-REF-601`), deterministic sealed execution producing `ScopedAttestation` without
  releasing truth or seed bytes, and custody journaling via `fquarry-ledger::cell::Cell`.
- `open` — scoped release projections (opaque handles + masked timing/metadata under `INV-GYM-2`),
  independent authorized auditor replay reproducing the exact attestation digest (`INV-P5`),
  external roster and terminal-head coverage checks (`FQUARRY-REF-605`), and the registered
  six-channel disclosure harness (6 × 20 = 120 pairs). It seals both worlds of a pair in real
  `SealerEngine`s, asks each over a Unix socket and compares what the pair's channel shows. On each
  channel one more pair runs behind a faulty sealer as the positive control.
- `custody` — OS principal layout verification (Linux separate UID with no shared group and `0700`
  sealed directory; macOS `launchd` daemon under its own user, whose installed property list is read),
  inherited file-descriptor audit, denied-read witness, and bounded challenge-response authenticated
  local Unix domain socket IPC, whose answers leave on a fixed time grid (`ReleaseGrid`). A sealer that
  serves without a limit outlives a peer that hangs up, and a restarted one replaces only its own dead
  socket. The crate builds on Unix only.

M1 production policy execution (`BD-041`), hiding commitments (`GATE-SEAL-02`, `BD-060`), and
world generation inside the sealer (`BD-036`) are out of scope for this M0 crate slice.

## Inputs and Outputs

- **Inputs:**
  - Owner-provisioned sealer layout configuration (`OsLayoutSpec`), principal trust table
    (`IpcTrustTable`, one `AuthorizedPrincipal` per principal ID with its expected OS UID, Ed25519
    verifying key and allowed role), and frozen artifact admission allowlist (`AdmissionAllowlist`
    of approved interpreter and schema digests).
  - Signed bounded IPC requests (`SignedIpcEnvelope`, capped at `MAX_IPC_FRAME_BYTES` before
    allocation) authenticated against a fresh server-issued per-connection challenge nonce.
  - External `WitnessRoster` and signed `WitnessCheckpoint` (`BD-009`) supplied outside the
    scorer's write scope for completeness and terminal coverage checks.
- **Outputs:**
  - `ScopedAttestation` signed by the sealer key, containing zero seed or truth bytes.
  - `ReleaseProjection` containing only opaque handles (`INV-SEAL-1`) and masked timing/metadata
    (`INV-GYM-2`).
  - `LayoutWitness`, `DeniedReadWitness`, `PairSuiteReport`, `ScanReport`, and `CoverageReport`
    canonical JSON records carrying `synthetic: true` for M0 custody fixtures.

## Invariants Enforced

- **INV-P1 (Sealed truth custody):** Secret seeds, sealed truth payloads, and sealer signing keys
  live exclusively inside the sealer's `0700` private directory (`0600` files) owned by the
  sealer OS principal, never in files readable by the agent OS user or emitted in responses,
  diagnostics, logs, or step records.
- **INV-SEAL-1 (Opaque release projections):** Public and agent-facing projections expose only
  opaque handles for held material; internal truth digests, raw seeds, and hidden payloads never
  cross the release boundary.
- **INV-GYM-2 (Masked metadata and timing at release):** Two worlds that differ only in sealed
  content look the same on every registered channel (`envelope_output`, `event_order`, `timing`,
  `diagnostics`, `logs`, `release_projection`). Under one root seed every byte agrees; under
  different root seeds everything but handles, digests, signatures and encoded frames agrees.
  An answer, a refusal included, leaves the sealer a whole number of 1,000 ms quanta after its request
  arrived. Hidden work takes 250 ms in every world, whatever its length, so on a slow host only the
  sealer's own work can move an answer to a later grid point. A fixture with longer hidden work is
  refused when it is sealed.
- **INV-P5 (Deterministic custody replay):** Independent authorized auditor replay of any sealed
  receipt within custody reproduces the exact same `ScopedAttestation` digest. An exact retry of an
  action also gets that attestation, however many later actions the world's journal holds: it names the
  record of the action, not the current head of the journal.
- **INV-RT-1 & G-SCOPE-1:** `#![forbid(unsafe_code)]`; zero `asupersync::Cx`, zero `fquarry-runtime`,
  zero `fquarry-cli`, zero `fquarry-verify`, and zero `fsqlite` edges. Peer authentication verifies
  the peer process's real OS UID directly from the kernel (`SO_PEERCRED` on Linux, `getpeereid` on
  macOS) together with per-principal `0600` Ed25519 challenge-response bound to expected OS UID
  and OS DAC (`0700` sealed directory, zero shared group).

## Refusals and M0 Remedies (INV-SURF-11)

| Code | Exit | Trigger | M0 `next_actions` Remedy |
|---|---:|---|---|
| `FQUARRY-REF-601` | 8 | Artifact requests host imports or carries an unregistered interpreter or schema digest (rejected pre-execution), or a fixture's hidden work takes more than a quarter of a release quantum. | `fquarry robot-docs refusal FQUARRY-REF-601` |
| `FQUARRY-REF-604` | 7 | Unauthenticated IPC peer, wrong UID, wrong signer, unauthorized role, or agent-user read through a verb outside observer scope. | `fquarry robot-docs refusal FQUARRY-REF-604` |
| `FQUARRY-REF-605` | 8 | Missing seal, truncated external roster, missing or invalid terminal witness, or coverage mismatch. | `fquarry robot-docs refusal FQUARRY-REF-605` |

## Explicit No-Claim Boundary (§32.9)

- **These counts describe fixture coverage.** The 6 × 20 = 120 observationally equivalent pairs
  across the six registered channels (`envelope_output`, `event_order`, `timing`, `diagnostics`,
  `logs`, `release_projection`) are deterministic regression coverage, **not** a statistical
  leak-rate proof or cryptographic zero-knowledge bound.
- **What the macOS layout check does not show.** It reads the installed property list, not the running
  process: which process answers on the socket, and whether `launchd` started it, is not in the witness.
  Groups 12, 61 and 100 hold every macOS account; the witness lists them, and they do not count as a
  shared group.
- **What the timing channel does not show.** The M0 fixture has no interpreter, so a sleep of the hidden
  length stands for work whose run time depends on sealed content. The harness compares answer times in
  100 ms buckets. It takes the shortest of three answers. On a busy host the sealer's own work can fill a
  quantum, and an answer then leaves a grid point later; the harness goes on asking, 300 ms later in the
  quantum each time, until one has come by the first grid point. If none has after thirty rounds, in one
  world only, that is a divergence, even if chance was the cause. If it is so in both worlds, nothing can be
  compared: the harness stops with `FQUARRY-REF-235` (exit 5) and reports neither a pass nor a divergence.
  It says nothing about finer differences, a delay that spares one of the answers, CPU load, or cache or
  disk traces.
- Producer-run self-checks are `PassSelfVerified` only and never close `BD-012` or `GATE-SEAL-01`.
  Stage `Pass` requires independent two-OS-user verification through `fquarry-verify` on both
  Linux x86-64 (separate UID, no shared group, `0700` sealed dir) and macOS arm64 (`launchd`
  daemon under its own user), naming runner, host, and toolchain in each receipt.
