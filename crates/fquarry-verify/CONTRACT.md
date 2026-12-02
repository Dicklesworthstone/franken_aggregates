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
| `known_answers` | BD-013 registered 3-step deterministic toy gate (`GATE-VERIFY-01`, `toy-gate-v1`, `rerun_toy_gate_v1`, duplicate-rejecting `compare_known_answer_outputs`); `known_answers::acct` (BD-021.01) adds the std-only `GATE-ACCT-01` 16/16 (`KAT-AGG-01..15`, `KAT-AGG-18`) fixture loader, exact rational/BigRat calculators, verifier-local §25.4/§17.4 policy mirrors, 11 negative controls, and `RegisteredEntryPoint::BuiltinGateAcct01V1` (`rerun_gate_acct_01_v1`); `known_answers::blast` (BD-021.04) adds the std-only zero-float `GATE-BLAST-01` M0 battery (30 CFR §816.67 synthetic reference `W=(D/Ds)^2` boundaries at `250/550/6,500 ft` & band edges `300/301`/`5,000/5,001 ft`, airblast `134` vs `135 dB` at `0.1 Hz` flat peak, flyrock `0.5*D_dwelling`, exact NIST `ft <-> m`/`lb <-> kg` rescaling invariance, `KA-AGG-16` rolling 8 ms window with interval uncertainty & missing-timing/uncertainty `FQUARRY-REF-818` controls, incomparable flat-peak vs dBC-slow airblast bases, three independent flyrock geometries incl. controlled-area protrusion `FQUARRY-REF-815`, unapproved fitted curve & wrong-date/wrong-instrument `FQUARRY-REF-818` vs dated `AuthorizedAlternative`, atomic two-domain `CustodyMass`/`WaterQuanta` extraction closure `100 dry st = 95 host + 5 clay -> 90 ROM + 8 oversize + 2 spoil` & separate water balance, omitted second-domain debit `FQUARRY-REF-117`, stale revision & conflicting retry `FQUARRY-REF-817`, exact `effect_key` idempotent retry, PA DEP `n=139` weak prior tag, 6 mutated controls, and `RegisteredEntryPoint::BuiltinGateBlast01V1` / `rerun_gate_blast_01_v1`; §15.8 fixture 3 `FQUARRY-REF-816` is reserved for M1 `BD-030` and M1 `fquarry-plant::blast`/`CustodyMass` belong to `BD-030.02`/`BD-028`, so BD-021.04 remains open pending independent two-OS-user receipt); `known_answers::cap` (BD-021.02) adds the std-only `GATE-CAP-01` E020 finite-life DCF (`$104.07M`), land variant (`+$5.78M` -> `$109.85M`), labelled day-zero omission diagnostic (`$114.07M`, `ADJ-X2-3`), mutated controls (`$107.15M`, `$104.98M`), B8 terminal-vs-rail unequal-life ranking diagnostic (`FQUARRY-REF-440` exit 4, `ADJ-X7-6`), zero-float `ExactRatio` + `BigRat` calculators, and `RegisteredEntryPoint::BuiltinGateCap01V1` (`rerun_gate_cap_01_v1`); `known_answers::dep` (BD-021.03) adds the std-only `GATE-DEP-01` 6-case deposit battery (`DEP-01` legacy `AdditiveSequential` `357/2 = 178.50 Mst` vs `Multiplicative` `58369653/312500 = 186.7828896 Mst`, `DEP-02` `KA-AGG-21`, `DEP-03` matched royalty basis `643/1134` & stripping diagnostic `89/162`, `DEP-04` layer projection `63 dry st` + independent §17 custody closure, `DEP-05` `KA-AGG-07` `$3.75/st` + recoverable-tonnage response, `DEP-06` `G-HALL-4-AGG` & rights/setback hard masks), 13 negative controls (`FQUARRY-REF-110`/`111`/`801`/`803`/`804`), zero-float `BigRat`/`DepRatio` calculators, and `RegisteredEntryPoint::BuiltinGateDep01V1` (`rerun_gate_dep_01_v1`; no production `fquarry-plant::deposit` exists on HEAD and the `aarch64-apple-darwin` bit-identical check needs owner-gated `mminiold`, so BD-021.03 remains open); `known_answers::haul` (BD-021.09) adds the std-only `GATE-HAUL-01` 24/24 (`HAUL-01..24`) legal-payload fixture loader, exact rational FHWA Bridge Formula B evaluator (nearest 500 lb, exact ties down per `ADJ-R1-1`), `23 CFR 658.17(e)` consecutive-tandem predicate, verifier-local §20.4 route/payload/ATP mirrors, 6 registered mutated controls, false-legal & `G-HAUL-1` guards, and `RegisteredEntryPoint::BuiltinGateHaul01V1` (`rerun_gate_haul_01_v1`; no production legal-payload kernel exists on HEAD yet, so BD-021.09 remains open); `known_answers::logi` (BD-021.12) adds the std-only `GATE-LOGI-01` M0 battery (`KA-AGG-06`, `KA-AGG-08`, `KA-AGG-38`, cap residuals `$28,960`/`$29,420`, transfer-price & presentation invariance, throughput/monthly mutations, explicit `FQUARRY-REF-102`/`104` basis/ratio guards, B5 input-swap control, and `RegisteredEntryPoint::BuiltinGateLogi01V1` / `rerun_gate_logi_01_v1`); `known_answers::logi_int` (BD-021.13, re-exported as `logi02`) adds the std-only zero-float `GATE-LOGI-02` M0 battery (`F01..F12` tiny integer-oracle families, exhaustive integer enumerator + exact bipartite min-cost flow oracle, `i128` objective recomputation & `i64` overflow refusal `FQUARRY-REF-104`, §22.4 exact rational gap `g` with `$1` floor and `10^-4` boundary, event-ordered storage headroom `FQUARRY-REF-434`, demand-cell balance, E557 edge-weight adapter guard, rounding adversary two-products-one-slot control, 4 mutated verifier controls, and `RegisteredEntryPoint::BuiltinGateLogi02V1` / `rerun_gate_logi_02_v1`; neither the owned small LP kernel nor M1/M2 logistics crates exist on HEAD yet, so BD-021.13 remains open); `known_answers::mkt` (BD-021.11) adds the std-only zero-float `GATE-MKT-02` M0 battery (`KA-AGG-01` exact delivered-cost `$24.72` vs `$25.60`, `$0.88` spread, `$2.88` freight delta, DOT expiry `FQUARRY-REF-870`, exhausted/unbound slot controls `FQUARRY-REF-304`, tie-cycle `109/60 h` & `1.80 h` `$24.64` win, gate-shift & `st <-> t` NIST rescale invariance; `KA-AGG-03` price-volume-stepped-cost `$5.00M` -> `$5.34M` no-step -> `$4.54M` with `$0.8M` step, `55/63 Mst` breakeven, B5-swap `FQUARRY-REF-439` & one-sided unit `FQUARRY-REF-102` controls; and `RegisteredEntryPoint::BuiltinGateMkt02V1` / `rerun_gate_mkt_02_v1`; M1 `fquarry-materials`/`fquarry-market` crates do not exist on HEAD yet, so BD-021.11 remains open pending M1 hookup and independent two-OS-user receipt); `known_answers::plant` (BD-021.05) adds the std-only zero-float `GATE-PLANT-01` M0 battery (fixtures 1, 2, 3, 6, and 7 of §16.8: Two-Phase exact `BigRat` Simplex + independent 2D vertex enumerator on LP Cases A–E incl. base/sand overflow `mu_b=-1`/`mu_s=-2`, Case E degenerate duals `pi_H+=0`/`pi_H-=1950` and `kappa_p+=0`/`kappa_p-=39/4`, `delta=1` exact-witness sensitivity certification before cents with `FQUARRY-REF-833` cents-first refusal, Case D/E overflow-cost mutations `d=0`/`d=500`, `KA-AGG-02`/`04`/`05`, B2 wet/dry rank-flip + arrival-order + rank-1 split refuters, B1 3-class/6-class Whiten bypass closure vs exact dense oracle `<= 1e-12` rel, `KA-AGG-14` ascending Whiten order + wrong-forward closure refusal + trapped-fine rules, `PX-AGG-23` global conservation + `CustodyMass` quanta + metrology invariance, E273 ambiguous slate refusal + closed control, 11 negative controls, and `RegisteredEntryPoint::BuiltinGatePlant01V1` / `rerun_gate_plant_01_v1`; M1 fixtures 4/5/8 belong to BD-031, `KA-AGG-20` belongs to `GATE-WASH-02`, and M2 `whiten` recheck belongs to `GATE-PLANT-03`, so BD-021.05 remains open pending independent two-OS-user receipt); `known_answers::tally` (BD-021.06) adds the std-only zero-float `GATE-TALLY-01` M0 battery (`TALLY-01..13`: exact-rational linear WLS, injected gross error & normal power/MDB, Jacobian rank-1->rank-2 lift, moisture covariance `8.41x`/`67.2x` propagation, constrained empty-pile `I >= 0` optimum `59204/90225 = 0.65618177` with `chi_bar^2 = 1/2 chi^2_1 + 1/2 chi^2_2` `p = 0.569104` and seeded Philox4x32-10 Monte-Carlo boundary replication, 2x2 shared-bias joint `chi^2 = 49/4`, reservation/partial/retry/settle/conflict machine, `KA-AGG-18` reclaim & 3 mutations, Clause 8 estimate-vs-attribution/`alpha`-invariance/`KAT-AGG-04`, exact integer `CustodyMass` quanta, 20 negative/foil controls, and `RegisteredEntryPoint::BuiltinGateTally01V1` / `rerun_gate_tally_01_v1`; M1 `fquarry-tally` types belong to BD-028 and M1 coverage/dead-detector calibration belongs to BD-029, so BD-021.06 remains open pending independent two-OS-user receipt) |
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

## Independent journal replay and terminal witnesses (BD-009)

DESIGN (G-WITNESS-1, G-REPLAY-1): `journal_replay::verify_journal_replay` consumes canonical
`fquarry.journal-replay.v1` bytes, a separately provisioned `JournalReplayExpectation`, the existing
`TrustRoot` and an optional `WitnessCheckpoint`. Its fixed budget is 4 MiB and 4,096 frames. Strict
decoding rejects duplicate/unknown fields, noncanonical wire shapes and numeric exact counters.
The expectation binds the full occurrence/fingerprint roster, exact terminal, Sim run and world,
cell, cut, build, interpretation, original target/class and requested replay target/class. Both producer
and verifier records must retain `synthetic: true` in this Sim-only slice.

The module independently decodes FQRY v1 framing and CRC-32, walks sequence/parent/epoch bindings,
rehashes original payloads, recomputes semantic fingerprints and reconstructs unique business
transitions and aliases. It compares every occurrence with the separately supplied roster, including
refusals and aliases, and checks the exact external terminal. This verifies event identity and
declared completeness; it does not rerun the domain reservation/resource reducer.

A supplied checkpoint must have a valid domain-separated Ed25519 signature from a registered
witness distinct from the producer. Existing trust-root validation rejects shared key bytes. The
signature binds the bundle, roster, terminal, witness/key identity and intake upper bound. When
chronology is requested, that bound must be strictly earlier than both the frozen deadline and the
independently evidenced first-disclosure lower bound. Equality fails. Source availability or a later
fetch does not supply that lower bound.

The returned `JournalReplayReport` has private fields and is distinct from `GateVerdict::Pass`.
A valid checkpoint yields `VerifiedWithinScope` at the supplied roots; missing checkpoint permits
only `LocalHistorical`/`UnwitnessedTime`. A present but invalid checkpoint fails rather than silently
falling back. Requested guarantees stronger than the recorded class, `ThreadVariant` source records,
and cross-target `DeterministicPerIsa` replay fail. The checker performs no I/O and appends zero frames.

Trust and expectation provenance remain a caller obligation. The surrounding entrypoint must admit
them outside the reporter's write scope; file existence or an arbitrary caller key is not proof of
independent custody. These results do not close BD-009 or GATE-AUTH-04, prove a physical data source,
or implement forecast first-vintage arithmetic. `tests/journal_replay.rs` supplies independently
assembled synthetic protocol bytes and covers the positive alias/refusal path, signed prefix omission,
changed request bytes, frame/payload/signature corruption, substituted terminal/roster, both chronology
bounds, world/cut/build/class confusion, witness-key aliasing and strict input budgets.

### Standalone journal command

```text
fquarry-verify journal --trust FILE --expect FILE --expect-digest HEX [--checkpoint FILE] [--json] BUNDLE
```

`--expect` supplies canonical `JournalReplayExpectation` bytes, including the complete
occurrence roster and independently selected terminal. The mandatory `--expect-digest`
pins those exact bytes by BLAKE3-256, preventing a replaced file from redefining scope.
The caller must supply this pin outside the reporter's control; matching it does not
authenticate its provenance. Witness keys still require independent provisioning.

The existing verifier-owned trust-root loader retains its file and parent-directory
custody checks. Bundle, expectation and optional checkpoint must be bounded regular
non-symlink files (4 MiB each) containing canonical JSON. Duplicate or unknown flags,
missing values and additional positional paths are refused.

Successful reads emit a canonical FMT-ENV-1 envelope with synthetic provenance and
`gate_status = Pending`. A valid signed checkpoint yields `VerifiedWithinScope`;
without one the result is `LocalHistorical`/`UnwitnessedTime`. Invalid supplied
checkpoints fail. No result grants external-trust provenance or a gate Pass.
`tests/journal_cli.rs` executes the compiled binary against independently assembled
synthetic inputs, covering both successful modes, pin substitution, malformed/missing
inputs, argument ambiguity, byte bounds, symlink refusal and Unix trust custody.
