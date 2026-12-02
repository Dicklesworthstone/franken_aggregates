# CONTRACT — `fquarry-verify` (`crates/fquarry-verify`)

Status: BD-013 (`fq-n16`) implemented and hardened under review #40740/#40745 on the local M0 tree. Not `Implemented` in the plan §0.4 sense until the independent two-user verification gate (`GATE-VERIFY-01`, AC 9) runs on a two-OS-user runner.

## Purpose and Trusted Code Base (TCB) Boundary

`fquarry-verify` is the independent offline gate verifier and receipt issuer for FrankenAggregates (WP-06 / BD-013, plan §§40–41, ADR-VERIFY-01..08, ADR-SURF-14, OPEN-SURF-13).

- **Read-only offline boundary:** `fquarry-verify` has ZERO write access to `fquarry-ledger` and ZERO dependency on `fquarry-core`, `fquarry-ledger`, `fquarry-runtime`, `fquarry-sealer`, `fquarry-cli`, `asupersync`, `fsqlite`, or any network crate (`G-SCOPE-1`).
- **Own fixed-argv CLI:** `src/main.rs` parses `fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--json] <bundle>` directly without linking `fquarry-cli`. There is NO `--verifier-principal` override; verifier identity ALWAYS comes solely from `TrustRoot.verifier_principal` (INV-VERIFY-1).
- **Sealed `GateVerdict::Pass` (INV-VERIFY-1):** `GateVerdict::Pass(VerifiedPassProof)` carries a crate-sealed proof constructible ONLY inside `gates::verify::verify_bundle` after a completed independent rerun. External crates cannot construct `VerifiedPassProof` (compile-fail) and `GateVerdict::deserialize` unconditionally refuses `"Pass"`. `VerificationReport` is sealed too: all fields are private (read through accessors; mutation and struct-literal construction are compile-fail), and the `Pass` proof carries an in-process BLAKE3 binding over every other report field that `build_verdict_envelope` re-checks, refusing (exit 8) a transplanted, mutated or unbound `Pass`. `GateVerdict::closes_gate` is crate-private; outside the crate only `VerificationReport::closes_gate` (sealed `Pass` AND a valid binding) answers whether a gate closes, so a cloned, detached `Pass` never counts. Read-only wire inspection uses separate `DecodedGateVerdict` / `DecodedVerificationReport` DTOs that cannot be passed to `build_verdict_envelope`.
- **`Fail` wins over `Pending` (INV-VERIFY-2):** a witnessed shortfall yields `Pending` only after the witness, step-log, witness run binding, rerun, step-output consistency and witness content binding checks have all passed; any integrity failure is `Fail` (exit 8).
- **Implementation independence for step-log verification (BD-013 AC 10, ADR-VERIFY-06):** `gates::steplog_verify` implements its own §40.3 JSONL `StepRecord` decoder, BLAKE3-256 genesis/link hash-chain verifier, and roster-coverage checker against the verifier-owned trust-root roster. It NEVER imports or links `fquarry_wire::steplog::check_log` (verified by both source scan and compiled-binary symbol inspection).
- **Verify-only production cryptography (§36.4):** `#![forbid(unsafe_code)]`; uses audited `blake3` and `ed25519-dalek` (`VerifyingKey::verify_strict` only; zero `SigningKey` or `Signer` in `src/`).

## Parser and Cryptographic Dependency Inventory (`franken-stack.lock` Records)

For `xtask check-stack-use` (`G-SUB-1`), `crates/fquarry-verify` uses the following admitted `main`-closure crates:

| Crate | Version (pinned in `Cargo.lock`) | Posture | Primary Call Sites in `crates/fquarry-verify` |
|---|---|---|---|
| `blake3` | `=1.8.8` | Consume (`main`) | `src/known_answers.rs::blake3_wire_digest`, `src/monitors.rs::CoverageWitness::digest`, `src/gates/verify.rs::execute_external_binary` (streaming binary digest) |
| `ed25519-dalek` | `=2.2.0` | Consume (`main`) | Verify-only in production: `src/gates/bundle.rs`, `src/gates/trust_root.rs`, `src/monitors.rs`, `src/main.rs` (`Signature::from_bytes`, `VerifyingKey::from_bytes`, `VerifyingKey::verify_strict`); `SigningKey`/`Signer` exist ONLY in `tests/` for fixture construction |
| `serde` | `=1.0.229` | Consume (`main`) | Strict `#[serde(deny_unknown_fields)]` and custom validators across `src/gates/*`, `src/monitors.rs`, `src/oracles.rs`, `src/scores.rs` |
| `serde_json` | `=1.0.154` | Consume (`main`) | `serde_json::Value` in `src/gates/steplog_verify.rs::VerifierStepRecord.detail` (all JSON decoding/canonicalization routes through `fquarry_wire::canonical::{from_strict_json, to_jcs_bytes}`) |
| `fquarry-wire` | workspace path | Local leaf | `canonical`, `envelope`, `exact`, `noclaim`, `WireDigest`, `WorldRef` ONLY (ZERO `fquarry_wire::steplog` imports) |

Dev-only test crates: `proptest`, `tempfile`.

## Modules and Owned Contracts (`PLAN_SPINE.md` §S9)

| Module | Owns |
|---|---|
| `gates::bundle` | `VerifyBundle` (`fquarry.verify_bundle.v1`), `VerifyBundlePayload`, `BundleSignature`, validated `GateId`/`PrincipalId` (rejecting whitespace/control chars on decode), `StorageRef`, `OracleRef`, `ObservationRef`, `PathDigest`, `ToolchainDigest`, `RunnerKind`, `RunnerReceipt`, `CleanBuildManifest` (exact BD-001.01 JSON parity with `xtask::scope`; `verify_directory_tree` re-hashes a `--source-tree` exactly as `xtask::scope::hash_source_tree` does: domain `fquarry.clean_build.source_tree.v1`, the producer's skip lanes and `.DS_Store`, pinned by a known answer shared with `crates/xtask/tests/source_tree_kat.rs`; symlinks (except a symlinked skip lane, which the producer also skips) and non-UTF-8 names are refused), `IndependenceClaim`, `PinSet` (requiring non-empty pinned `components` and non-zero toolchain digest), `PinnedComponent`, `FixtureProvenance`, `PinnedInput`, `OutputDigest`, `verify_signature` (verify-only) |
| `gates::trust_root` | `TrustRoot` (`fquarry.trust_root.v1`), `ExternalProvenanceRef` (rejects all-zero `key_ceremony_digest`; stays `"local in scope"` unless `root_signature` verifies against an out-of-band `--authority-key`; an authority key equal to any registered producer or witness key is refused as self-attestation, exit 8), `TrustedPrincipalKey` (`trusted_principals` + `trusted_witness_keys` with global key-byte uniqueness and duplicate `(principal, key_id)`/`registered_stage` rejection), `TypedArgRule`, `RegisteredEntryPoint`, `StageRegistration` (with `allowed_oracles` and `allowed_observations`), `load_trust_root` (refuses symlinks via `lstat`; opens the file once and `fstat`s that handle: same `(dev, ino)` as the `lstat`, owned by the verifier's effective uid, not group- or world-writable; the parent directory must also be verifier-owned and not group- or world-writable; else exit 7) |
| `gates::steplog_verify` | Independent §40.3 JSONL decoder (`parse_jsonl_records`), `VerifierStepRoster`, `ExpectedStep`, `VerifierStepRecord`, `compute_roster_digest`, `compute_genesis_prev`, `compute_step_log_head`, `verify_step_outputs_match_bundle` (a step's logged `output_digests[name]` must equal the bundle's declared output `name`; per-step `argv_digest` is not compared with `VerifyBundle.argv`, which is the registered rerun argv, and is covered by the witness content digest), `verify_step_log_and_roster` (`EmptyLog`, omission, reorder, duplicate, extra, wrong cut, wrong world from both `expected_steps` and `roster.steps`, empty `command`, invalid `refusal_code`, non-expected `exit_code` (`StepFailed`), sequence gap/reorder/duplicate, broken genesis/chain hash link, inconsistent `run_id`, missing required detail) |
| `gates::verdict` | Sealed `GateVerdict` (`Pass(VerifiedPassProof)`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`), read-only `DecodedGateVerdict`/`DecodedVerificationReport`, `OperatingCharacteristic`, `ReceiptRef`, `EvidenceSupportLevel`, `VerificationScopeLabel`, `EvidenceNeed`, `VerifyFailure`, `Ineligibility`, sealed `VerificationReport` (private fields + accessors, truthful `synthetic` propagation), `build_verdict_envelope` (`FMT-ENV-1` with `NoClaimFlags::FALSE` and non-placeholder `next_actions`; refuses a `Pass` whose proof is not bound to the exact report), `build_operational_error_envelope` (supports exits `2`, `4`, `5`, `7`, `8` with bounded messages) |
| `gates::verify` | Ordered offline verification pipeline (`verify_bundle`, `verify_bundle_file`, `VerifyContext`, `VerifyError`), explicit `ComparisonRule` dispatch (`ExactDigest` runs; `Tolerance` and `SealedAttestation` refuse fail-closed with `Ineligible`), bounded/timed/single-open `ExternalBinary` execution, manifest & toolchain cross-checks |
| `known_answers` | BD-013 registered 3-step deterministic toy gate (`GATE-VERIFY-01`, `toy-gate-v1`, `rerun_toy_gate_v1`, duplicate-rejecting `compare_known_answer_outputs`); `known_answers::acct` (BD-021.01) adds the std-only `GATE-ACCT-01` 16/16 (`KAT-AGG-01..15`, `KAT-AGG-18`) fixture loader, exact rational/BigRat calculators, verifier-local §25.4/§17.4 policy mirrors, 11 negative controls, and `RegisteredEntryPoint::BuiltinGateAcct01V1` (`rerun_gate_acct_01_v1`) |
| `monitors` | Cryptographically signed `CoverageWitness` (`fquarry.coverage_witness.v2`; `v1` refused), Ed25519 `verify_strict` against `TrustRoot.trusted_witness_keys` with `witness_principal != bundle.producer`, chronology & terminal-position check, run binding (signed `run_id` + `step_log_head` = BLAKE3 of the final step record's JCS, checked by `check_witness_run_binding` after the step log verifies) and content binding (signed `bundle_content_digest` = `VerifyBundle::compute_content_digest()`, BLAKE3 over the `fquarry.verify_bundle.content.v1`-tagged bundle payload minus `coverage_witness`, `witness_payload`, `bundle_id` and `signature`, checked by `check_witness_content_binding` after the rerun; `bundle_id` itself is not bound because it hashes the witness), witnessed shortfall -> `Pending` (exit 4) |
| `oracles` | `ComparisonRule`, `VerifiedIndependence`, ADR-VERIFY-06 independence validation (UID-only `Custody` never satisfies `Implementation` or `EmpiricalMeasurement`; `Implementation` and `EmpiricalMeasurement` require registration in `stage.allowed_oracles` / `stage.allowed_observations`) |
| `scores` | `DeterminismClass` (`ThreadVariant` rejected as non-certifiable), `validate_operating_characteristic` (INV-VERIFY-3) |

## Exit Codes and Refusals (§12.4, §40.8)

| Exit | Condition | Refusal Code |
|---:|---|---|
| `0` | Sealed `GateVerdict::Pass` (independent rerun matched registered expected outputs) | none |
| `2` | CLI usage error (including unknown flags, non-UTF-8 arguments and oversize argv safely truncated) | `FQUARRY-REF-492` |
| `4` | `GateVerdict::Pending` (independently witnessed information shortfall; gate stays open) | none (`Status::Degraded` + warnings) |
| `5` | Missing bundle or trust-root file / foundation I/O failure | `FQUARRY-REF-235` |
| `7` | Unreadable or custody-unsafe trust root (a symlink, file or parent directory group- or world-writable `mode & 0o022 != 0`, not owned by the verifier's effective uid, or swapped between `lstat` and open) | `FQUARRY-REF-301` |
| `8` | `GateVerdict::Fail`, `GateVerdict::Ineligible`, or strict wire/decode error | `FQUARRY-REF-232`, `FQUARRY-REF-233`, or `FQUARRY-REF-491` |

## What `fquarry-verify` Does Not Claim (§40.1, §40.7)

- A `Pass` verdict certifies ONLY the declared bundle, pins, registered stage, and `ComparisonRule::ExactDigest` under the named trust root; it never certifies sufficiency of the gate set, domain/accounting policy correctness, or empirical reality beyond the stated `granted_support`.
- `ComparisonRule::Tolerance` and `ComparisonRule::SealedAttestation` are intentionally refused fail-closed (`Ineligible`, exit 8) until implemented in a future bead.
- Unauthenticated `external_provenance` JSON metadata never elevates scope above `"local in scope"`; external trust requires an out-of-band pinned `--authority-key`.
- The verifier checks only that the authority key is not a registered producer or witness key; it cannot prove that whoever holds it is independent of the producer. That custody is the owner's key ceremony, and `key_ceremony_digest` is not yet bound to the key.
- A bundle with any synthetic input (`protocol_control`, `sealed_generated`, `stand_in`, or the built-in toy gate) that claims `external_empirical` is `Ineligible` (exit 8): synthetic evidence never reaches empirical support (INV-CLAIM-1).
- A single-OS-user local run (`PassSelfVerified` / `"local in scope"`) never claims cross-UID custody; AC 9 requires a real two-OS-user runner.
- All six `NoClaimFlags` render `false` unconditionally; `fquarry-verify` confers zero side-effect, execution, legal, regulatory, geotechnical, reserve, or competition-law authority.
