# CONTRACT — `fquarry-verify` (`crates/fquarry-verify`)

Status: BD-013 (`fq-n16`) implemented and hardened under review #40740/#40745 on the local M0 tree. Not `Implemented` in the plan §0.4 sense until the independent two-user verification gate (`GATE-VERIFY-01`, AC 9) runs on a two-OS-user runner.

## Purpose and Trusted Code Base (TCB) Boundary

`fquarry-verify` is the independent offline gate verifier and receipt issuer for FrankenAggregates (WP-06 / BD-013, plan §§40–41, ADR-VERIFY-01..08, ADR-SURF-14, OPEN-SURF-13).

- **Read-only offline boundary:** `fquarry-verify` has ZERO write access to `fquarry-ledger` and ZERO dependency on `fquarry-core`, `fquarry-ledger`, `fquarry-runtime`, `fquarry-sealer`, `fquarry-cli`, `asupersync`, `fsqlite`, or any network crate (`G-SCOPE-1`).
- **Own fixed-argv CLI:** `src/main.rs` parses `fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--stage-receipt <new file>] [--json] <bundle>`, `collect` and `assemble` directly without linking `fquarry-cli`. There is NO `--verifier-principal` override; verifier identity ALWAYS comes solely from `TrustRoot.verifier_principal` (INV-VERIFY-1).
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
| `gates::collect` | The whole-milestone collection and the assembly check (BD-068.01, §§41.2, 45.1, 46.3); see "Milestone collection" below |
| `known_answers` | BD-013 registered 3-step deterministic toy gate (`GATE-VERIFY-01`, `toy-gate-v1`, `rerun_toy_gate_v1`, duplicate-rejecting `compare_known_answer_outputs`); `known_answers::acct` (BD-021.01) adds the std-only `GATE-ACCT-01` 16/16 (`KAT-AGG-01..15`, `KAT-AGG-18`) fixture loader, exact rational/BigRat calculators, verifier-local §25.4/§17.4 policy mirrors, 11 negative controls, and `RegisteredEntryPoint::BuiltinGateAcct01V1` (`rerun_gate_acct_01_v1`); `known_answers::blast` (BD-021.04) adds the std-only zero-float `GATE-BLAST-01` M0 battery (30 CFR §816.67 synthetic reference `W=(D/Ds)^2` boundaries at `250/550/6,500 ft` & band edges `300/301`/`5,000/5,001 ft`, airblast `134` vs `135 dB` at `0.1 Hz` flat peak, flyrock `0.5*D_dwelling`, exact NIST `ft <-> m`/`lb <-> kg` rescaling invariance, `KA-AGG-16` rolling 8 ms window with interval uncertainty & missing-timing/uncertainty `FQUARRY-REF-818` controls, incomparable flat-peak vs dBC-slow airblast bases, three independent flyrock geometries incl. controlled-area protrusion `FQUARRY-REF-815`, unapproved fitted curve & wrong-date/wrong-instrument `FQUARRY-REF-818` vs dated `AuthorizedAlternative`, atomic two-domain `CustodyMass`/`WaterQuanta` extraction closure `100 dry st = 95 host + 5 clay -> 90 ROM + 8 oversize + 2 spoil` & separate water balance, omitted second-domain debit `FQUARRY-REF-117`, stale revision & conflicting retry `FQUARRY-REF-817`, exact `effect_key` idempotent retry, PA DEP `n=139` weak prior tag, 6 mutated controls, and `RegisteredEntryPoint::BuiltinGateBlast01V1` / `rerun_gate_blast_01_v1`; §15.8 fixture 3 `FQUARRY-REF-816` is reserved for M1 `BD-030` and M1 `fquarry-plant::blast`/`CustodyMass` belong to `BD-030.02`/`BD-028`, so BD-021.04 remains open pending independent two-OS-user receipt); `known_answers::cap` (BD-021.02) adds the std-only `GATE-CAP-01` E020 finite-life DCF (`$104.07M`), land variant (`+$5.78M` -> `$109.85M`), labelled day-zero omission diagnostic (`$114.07M`, `ADJ-X2-3`), mutated controls (`$107.15M`, `$104.98M`), B8 terminal-vs-rail unequal-life ranking diagnostic (`FQUARRY-REF-440` exit 4, `ADJ-X7-6`), zero-float `ExactRatio` + `BigRat` calculators, and `RegisteredEntryPoint::BuiltinGateCap01V1` (`rerun_gate_cap_01_v1`); `known_answers::dep` (BD-021.03) adds the std-only `GATE-DEP-01` 6-case deposit battery (`DEP-01` legacy `AdditiveSequential` `357/2 = 178.50 Mst` vs `Multiplicative` `58369653/312500 = 186.7828896 Mst`, `DEP-02` `KA-AGG-21`, `DEP-03` matched royalty basis `643/1134` & stripping diagnostic `89/162`, `DEP-04` layer projection `63 dry st` + independent §17 custody closure, `DEP-05` `KA-AGG-07` `$3.75/st` + recoverable-tonnage response, `DEP-06` `G-HALL-4-AGG` & rights/setback hard masks), 13 negative controls (`FQUARRY-REF-110`/`111`/`801`/`803`/`804`), zero-float `BigRat`/`DepRatio` calculators, and `RegisteredEntryPoint::BuiltinGateDep01V1` (`rerun_gate_dep_01_v1`; no production `fquarry-plant::deposit` exists on HEAD and the `aarch64-apple-darwin` bit-identical check needs owner-gated `mminiold`, so BD-021.03 remains open); `known_answers::disp` (BD-021.10) adds the std-only zero-float `GATE-DISP-01` M0 battery (`KA-AGG-12` DR2:142 24 st true-cycle haul `$4.91/$7.53/$12.77` + 25 st basis rejection, `KA-AGG-13` DR1:138–141 `$20/load` = `$0.80/st` gross wait + fixed-rate `$0` savings + missing-payer `FQUARRY-REF-433` exit 4 + X2 row 20 input-digest swap, `KA-AGG-10` DR1:342 `80,000` loads/yr, `$480k/yr` net, `2.5 yr` payback, zero-capture & `PX-AGG-08` off-site staging mutations, all 6 controls executed inside `RegisteredEntryPoint::BuiltinGateDisp01V1` / `rerun_gate_disp_01_v1`; M1 deployed dispatch & signed trace belong to BD-035/BD-041, so BD-021.10 remains open pending independent two-OS-user receipt); `known_answers::haul` (BD-021.09) adds the std-only `GATE-HAUL-01` 24/24 (`HAUL-01..24`) legal-payload fixture loader, exact rational FHWA Bridge Formula B evaluator (nearest 500 lb, exact ties down per `ADJ-R1-1`), `23 CFR 658.17(e)` consecutive-tandem predicate, verifier-local §20.4 route/payload/ATP mirrors, 6 registered mutated controls, false-legal & `G-HAUL-1` guards, and `RegisteredEntryPoint::BuiltinGateHaul01V1` (`rerun_gate_haul_01_v1`; no production legal-payload kernel exists on HEAD yet, so BD-021.09 remains open); `known_answers::int_num` (BD-021.15) adds the std-only zero-float `INT-NUM-001` M0 verifier battery (53 frozen synthetic fixtures across Parts Z/T/S/R/C/Q: exact arbitrary-precision rational binomial PMF/CDF/SF/nested-tail, exact integer cutoffs `80/76/117/112` & `KA-AGG-34` `139/5000`, `alpha_i = 0.05/[i(i+1)]` sum `5/101`, independently certified exact rational brackets for Part Z `1 - 0.05^(1/n)` and Part Q `tally` chi-square/normal/power checks, exact tolerance & BLAKE3 thread-triple comparison with `NarrowFallbackDisposition`, Part P `"no ParallelKernelAdmission proposed at M0; serial reference retained"` disposition, pre-dispatch `FQUARRY-REF-531` exit 4 / `FQUARRY-REF-530` exit 8 oracle-closure refusal checks, 7 controls; the registered stage is `external_binary`: `crates/xtask/examples/int_num_case.rs` runs this module together with `fquarry-oracles` of the `oracle` closure, i.e. Part H on `fsci-* =0.5.1` at 1/4/16 threads, Part L on HiGHS and SciPy for Parts Z to Q); `known_answers::logi` (BD-021.12) adds the std-only `GATE-LOGI-01` M0 battery (`KA-AGG-06`, `KA-AGG-08`, `KA-AGG-38`, cap residuals `$28,960`/`$29,420`, transfer-price & presentation invariance, throughput/monthly mutations, explicit `FQUARRY-REF-102`/`104` basis/ratio guards, B5 input-swap control, and `RegisteredEntryPoint::BuiltinGateLogi01V1` / `rerun_gate_logi_01_v1`); `known_answers::logi_int` (BD-021.13, re-exported as `logi02`) adds the std-only zero-float `GATE-LOGI-02` M0 battery (`F01..F12` tiny integer-oracle families, exhaustive integer enumerator + exact bipartite min-cost flow oracle, `i128` objective recomputation & `i64` overflow refusal `FQUARRY-REF-104`, §22.4 exact rational gap `g` with `$1` floor and `10^-4` boundary, event-ordered storage headroom `FQUARRY-REF-434`, demand-cell balance, E557 edge-weight adapter guard, rounding adversary two-products-one-slot control, 4 mutated verifier controls, and `RegisteredEntryPoint::BuiltinGateLogi02V1` / `rerun_gate_logi_02_v1`; neither the owned small LP kernel nor M1/M2 logistics crates exist on HEAD yet, so BD-021.13 remains open); `known_answers::mkt` (BD-021.11) adds the std-only zero-float `GATE-MKT-02` M0 battery (`KA-AGG-01` exact delivered-cost `$24.72` vs `$25.60`, `$0.88` spread, `$2.88` freight delta, DOT expiry `FQUARRY-REF-870`, exhausted/unbound slot controls `FQUARRY-REF-304`, tie-cycle `109/60 h` & `1.80 h` `$24.64` win, gate-shift & `st <-> t` NIST rescale invariance; `KA-AGG-03` price-volume-stepped-cost `$5.00M` -> `$5.34M` no-step -> `$4.54M` with `$0.8M` step, `55/63 Mst` breakeven, B5-swap `FQUARRY-REF-439` & one-sided unit `FQUARRY-REF-102` controls; and `RegisteredEntryPoint::BuiltinGateMkt02V1` / `rerun_gate_mkt_02_v1`; M1 `fquarry-materials`/`fquarry-market` crates do not exist on HEAD yet, so BD-021.11 remains open pending M1 hookup and independent two-OS-user receipt); `known_answers::plant` (BD-021.05) adds the std-only zero-float `GATE-PLANT-01` M0 battery (fixtures 1, 2, 3, 6, and 7 of §16.8: Two-Phase exact `BigRat` Simplex + independent 2D vertex enumerator on LP Cases A–E incl. base/sand overflow `mu_b=-1`/`mu_s=-2`, Case E degenerate duals `pi_H+=0`/`pi_H-=1950` and `kappa_p+=0`/`kappa_p-=39/4`, `delta=1` exact-witness sensitivity certification before cents with `FQUARRY-REF-833` cents-first refusal, Case D/E overflow-cost mutations `d=0`/`d=500`, `KA-AGG-02`/`04`/`05`, B2 wet/dry rank-flip + arrival-order + rank-1 split refuters, B1 3-class/6-class Whiten bypass closure vs exact dense oracle `<= 1e-12` rel, `KA-AGG-14` ascending Whiten order + wrong-forward closure refusal + trapped-fine rules, `PX-AGG-23` global conservation + `CustodyMass` quanta + metrology invariance, E273 ambiguous slate refusal + closed control, 11 negative controls, and `RegisteredEntryPoint::BuiltinGatePlant01V1` / `rerun_gate_plant_01_v1`; M1 fixtures 4/5/8 belong to BD-031, `KA-AGG-20` belongs to `GATE-WASH-02`, and M2 `whiten` recheck belongs to `GATE-PLANT-03`, so BD-021.05 remains open pending independent two-OS-user receipt); `known_answers::qual` (BD-021.07) holds the rules of `GATE-QUAL-01` in exact fractions: which law blends a property, the basis of a specific gravity, a criterion that passes, fails or stays open, what an approval list may admit, how two catalogue programs are compared key by key, and a receipt that can claim nothing (`FQUARRY-REF-115`, `116`, `870`, `871`, `872`). The gate itself is the `external_binary` `crates/xtask/examples/qual_case.rs`, because its TxDOT, WSDOT, ADOT and KYTC cases read captured T3 documents that stay on the mirror host; its answers come from `derive_stages.py` and `gate-qual-01/documents.toml`, and `read_sources.py` reads the same documents a second time without product code. M1 items 3–4 belong to `BD-027`; `known_answers::tally` (BD-021.06) adds the std-only zero-float `GATE-TALLY-01` M0 battery (`TALLY-01..13`: exact-rational linear WLS, injected gross error & normal power/MDB, Jacobian rank-1->rank-2 lift, moisture covariance `8.41x`/`67.2x` propagation, constrained empty-pile `I >= 0` optimum `59204/90225 = 0.65618177` with `chi_bar^2 = 1/2 chi^2_1 + 1/2 chi^2_2` `p = 0.569104` and seeded Philox4x32-10 Monte-Carlo boundary replication, 2x2 shared-bias joint `chi^2 = 49/4`, reservation/partial/retry/settle/conflict machine, `KA-AGG-18` reclaim & 3 mutations, Clause 8 estimate-vs-attribution/`alpha`-invariance/`KAT-AGG-04`, exact integer `CustodyMass` quanta, 20 negative/foil controls, and `RegisteredEntryPoint::BuiltinGateTally01V1` / `rerun_gate_tally_01_v1`; M1 `fquarry-tally` types belong to BD-028 and M1 coverage/dead-detector calibration belongs to BD-029, so BD-021.06 remains open pending independent two-OS-user receipt); `known_answers::twin` (BD-021.14) adds the std-only zero-float `GATE-TWIN-01` M0 battery (20 frozen §28.8 controls: `TWIN-B01..B12` namespace isolation, Gettysburg `193,414`/`386,828` measurement-group alternatives & `FQUARRY-REF-270`, portable episode cutting `INV-TWIN-3`, dated permit/county vintage crosswalk `FQUARRY-REF-452`, Summit `2025-02-10` bitemporal lookahead `FQUARRY-REF-451` & 57-ID MSHA controller, TxDOT North Troy `0050448`/`019` RSLA `22`/`28` & expiry `FQUARRY-REF-870`, X6 §2C delivered cost `$22.80` vs `$26.20` gap `$3.40` & county-clip/weight guards, verified `0.90718474` `st <-> t` vs `source_ton_unverified`/coal `FQUARRY-REF-452`, `10-10=0` net inward & single-counted 2-leg lot, `W` zero-coercion `FQUARRY-REF-254` & joint-release differencing `FQUARRY-REF-252`, circular MSHA->USGS validation `FQUARRY-REF-270`, exact integer node balance & retained PA `103,947,203` vs `103,945,203` Potter County `2,000`-ton delta; `TWIN-A1..A3` rail option `[-$18k, +$27k]` break-even `29,000` st grid `9/1/11` `FeasibleSignFlip` + 4 mutations + §31.4 `BoundDisposition` rows 1–9, `SoldOrUsedByProducer` vs `GrossExtraction` operator guard, dispatch cut `$0/$3/$5/$10` + post-cut `FQUARRY-REF-451` & `KILL-TWIN-1`; `TWIN-P1..P5` S-K Item 1304 property-support, withheld-site `FQUARRY-REF-450`, `NoneIndividuallyMaterial` division summary as typed `IssuerSelectionStatement`, production-not-capacity `FQUARRY-REF-452`, and reserve-table never writing §14 `ReserveBridgeSnapshot`; plus 2 fixture-level mutated controls and `RegisteredEntryPoint::BuiltinGateTwin01V1` / `rerun_gate_twin_01_v1`; M1 `fquarry-ingest::spine`/`fquarry-market::public` belong to BD-051.01/BD-051.02, so BD-021.14 remains open pending independent two-OS-user receipt) |
| `exploits` | The planted exploits of `GATE-GYM-03` at M0 (BD-023, §32.9). In: the roster file `px-roster.json` (strict JSON; the frozen 20 probes and `PX-AGG-21`; a missing or misshapen number is an error, never a default). Out: per probe whether the exploit escaped and the good act earned its score, in integer cents, and `rerun_gate_gym_03_m0_v1`. `validate` refuses every roster but the frozen one, and `verify_paired_arm_comparison` every comparison without a registered arm (`FQUARRY-REF-233`, exit 8). Refusals of the probes: 102, 601, 608, 702, 703. No-claim: no gym exists at M0, the probes run through this verifier's own rules, and 0 of 20 is regression coverage, never an escape rate (§40.7). |
| `pin_build` | What a run of a pinned sibling program is worth (BD-015, `GATE-VERIFY-03`): its bytes against the build that `tests/e2e/lib/build_pin.sh` recorded, `Ineligible { UNPINNED }` for any other, the pin's resolution order (never `HEAD`), and an `fa --json` answer without its event (`FQUARRY-REF-507`, `530`). The caller starts the programs. |
| `plan_evidence` | The one definition of `EvidenceStatus` and the strict `franken-stack.lock` decoder (BD-015). `assemble` builds the `PlanEvidenceBundle` (BD-057, `GATE-VERIFY-04`) from the export of one commit and what the caller says of the archives, the build and the mirror's receipts. `bundle` resolves a pin only by the identity that a remote or an archive proves, holds a build record against a tree, refuses a FACT without supporting evidence (INV-VERIFY-8), and reruns each M0 battery against its registered outputs (`FQUARRY-REF-232`, `233`). It measures no host and opens no archive: `crates/xtask/examples/plan_evidence_case.rs` does, and a wrong measurement there is outside what this module can detect. |
| `monitors` | Cryptographically signed `CoverageWitness` (`fquarry.coverage_witness.v2`; `v1` refused), Ed25519 `verify_strict` against `TrustRoot.trusted_witness_keys` with `witness_principal != bundle.producer`, chronology & terminal-position check, run binding (signed `run_id` + `step_log_head` = BLAKE3 of the final step record's JCS, checked by `check_witness_run_binding` after the step log verifies) and content binding (signed `bundle_content_digest` = `VerifyBundle::compute_content_digest()`, BLAKE3 over the `fquarry.verify_bundle.content.v1`-tagged bundle payload minus `coverage_witness`, `witness_payload`, `bundle_id` and `signature`, checked by `check_witness_content_binding` after the rerun; `bundle_id` itself is not bound because it hashes the witness), witnessed shortfall -> `Pending` (exit 4) |
| `oracles` | `ComparisonRule`, `VerifiedIndependence`, ADR-VERIFY-06 independence validation (UID-only `Custody` never satisfies `Implementation` or `EmpiricalMeasurement`; `Implementation` and `EmpiricalMeasurement` require registration in `stage.allowed_oracles` / `stage.allowed_observations`) |
| `scores` | `DeterminismClass` (`ThreadVariant` rejected as non-certifiable), `validate_operating_characteristic` (INV-VERIFY-3) |

## Milestone collection (`gates::collect`, BD-068.01)

From a verdict to a milestone, each step in a program of its own:

1. `fquarry-verify bundle … --stage-receipt FILE` writes the unsigned `fquarry.stage_receipt.v1` of a sealed `Pass`.
   All of it comes from the bundle that was checked and the trust root that checked it. No other verdict has one, and
   the file must be new.
2. `xtask sign-collection-receipt` signs it with the verifier's key. This crate never touches a signing key.
3. `fquarry-verify collect --milestone M --trust ROOT --source-tree DIR --manifest FILE --verifier-key HEX --input FILE`
   answers with the unsigned `fquarry.collection_receipt.v1`, which the same signer signs.
4. `fquarry-verify assemble` checks that receipt against `required_exit_stages` of the tree's `registries/scope.toml`
   and answers with the unsigned `fquarry.milestone_receipt.v1`, which the same signer signs. It issues no stage
   verdict. Its input adds a person's statement about the milestone (§6.6); a topic without a word is refused.

`--only PART` prints one part and nothing else, so that a driver's log can hold a step for each: `cut` for both;
`roster` and `bootstrap-logs` for `collect`; `capabilities` for `assemble`; and the key of a row. `collect` judges a
row from the receipts for its own stages, so a receipt in the wrong place shows only in the whole collection.
`assemble` checks the whole collection receipt before it prints a row of it, and answers for the collector's own row
with what it checked. The drivers are `tests/e2e/bd-068.sh` and `tests/e2e/bd-025.sh`.

**Where each fact comes from.** `--input` holds the receipts and the bootstrap logs, not the rules that judge them:

| Fact | Source |
|---|---|
| rows, treatments, beads | `registries/stage_designs.toml` of the frozen tree, which must match the manifest's `source_tree` |
| stages of a row, their scope, steps, outputs, runners and claims | the trust root's `StageRegistration` of the gate and scope that the row's `stage.json` names |
| build cut | the digest of `--manifest`; every receipt must name it |
| the bootstrap logs, their steps and each step's exit code | `registries/bootstrap_logs.json` of the frozen tree |
| admitted, withheld and pending capabilities | the optional rows of the signed collection receipt, never the statement |
| verifier | `TrustRoot.verifier_principal`; its key comes from the command line |

A battery registers its stage with the paths, case program and runner of its run (`$OUT/stage.json` of
`tests/e2e/lib/battery.sh`). A milestone's trust root therefore has to be made from those files, all with the frozen
manifest: `xtask verify-bundle trust-root --stage RUN1/stage.json --stage RUN2/stage.json … --manifest FILE`. To rerun
their bundles under it, it also needs each run's `--producer` and `--witness` key; a run's key ids carry digits of its
own keys, so they never collide.

**Rules.**
- A row passes when every stage that it names has one signed `Pass` under its own registration: same gate, scope, cut,
  step order and output digests, a registered runner, a producer that is not the verifier, and each claim that the
  stage requires. A row shared by two beads needs a receipt for each.
- One receipt fills one stage. The collector's own stage is never in its input.
- A failure (exit 8, `FQUARRY-REF-233`) names each stage to reproduce and those that stay valid. The order of the
  receipts changes nothing, not even the bytes.
- A failed exit stage closes only as a registered `narrow:` stage with its own independent `Pass`, never for a gate on
  §45.1's list; the failed verdict stays in the record. A `capability` row withholds only itself, a `monitor` row only
  reports, and an optional row without a receipt is `not_yet_evaluated_at_cut`.
- A bootstrap smoke log must hold its registered steps in order, each with its registered exit code. It earns no gate.
  A log with an empty list, such as that of a tape which is not sealed yet, holds the collection.

**No-claims.** A collection says that the declared stages passed at one cut, not that the set of stages suffices. No
row registers a `narrow:` stage yet, and no program writes a receipt for a failed verdict, so a narrowed close is
tested in the library only. A checked bootstrap log says which steps a script recorded, not that they ran at this cut.

## Exit Codes and Refusals (§12.4, §40.8)

| Exit | Condition | Refusal Code |
|---:|---|---|
| `0` | Sealed `GateVerdict::Pass` (independent rerun matched registered expected outputs); a complete collection or assembly | none |
| `2` | CLI usage error (including unknown flags, non-UTF-8 arguments and oversize argv safely truncated) | `FQUARRY-REF-492` |
| `4` | `GateVerdict::Pending` (independently witnessed information shortfall; gate stays open) | none (`Status::Degraded` + warnings) |
| `5` | Missing bundle or trust-root file / foundation I/O failure / an output file that exists | `FQUARRY-REF-235` |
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
independent custody. These results do not close BD-009 or GATE-AUTH-04 or prove a physical data source.
`tests/journal_replay.rs` supplies independently
assembled synthetic protocol bytes and covers the positive alias/refusal path, signed prefix omission,
changed request bytes, frame/payload/signature corruption, substituted terminal/roster, both chronology
bounds, world/cut/build/class confusion, witness-key aliasing and strict input budgets.

### Standalone journal command

```text
fquarry-verify journal --trust FILE --expect FILE --expect-digest HEX [--checkpoint FILE] [--resources FILE --resources-digest HEX [--authority-history] | --panel FILE --panel-digest HEX --releases FILE --releases-digest HEX --scorecard FILE] [--json] BUNDLE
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

### Witnessed forecast panels (BD-009, GATE-AUTH-04)

DESIGN (§33.5, §33.9): `forecast_replay::verify_forecast_replay` reproduces the scores of a panel of
binary forecasts, or names why it cannot. Four canonical JSON files judge the reporter's journal:

| Input | Schema | Holds | Supplied by |
|---|---|---|---|
| `--expect`, `--checkpoint` | as above | roster, terminal, intake upper bound | intake witness |
| `--panel` | `fquarry.forecast-panel.v1` | who owes a forecast of which event, comparator, deadline | frozen before intake |
| `--releases` | `fquarry.release-archive.v1` | each published vintage, unit, value, earliest known-at | independent archive |
| `--scorecard` | `fquarry.forecast-scorecard.v1` | the claimed scores | reporter |

The caller pins the expectation, the panel and the archive by BLAKE3-256. An event occurs when the first
vintage lies above the threshold. A forecast `p` scores `(p - o)^2`, and its gain is the comparator's
score less its own; both are exact ratios, and an overflow refuses with FQUARRY-REF-236. A repeated
transition is an alias and no second forecast. A refused forecast is counted and has no score.

| Outcome | Refusal, exit | When |
|---|---|---|
| `VerifiedWithinScope` | none, 0 | every owed forecast is there, in time, and every score reproduces |
| `MissingTrustedTerminal` | 233, 8 | no authentic checkpoint, or it ends before the journal does |
| `UnverifiableScope` | 233, 8 | a listed or owed record is missing, or the journal ends before the checkpoint |
| `LineageMismatch` | 232, 8 | other bytes, another history of the same length, a wrong or second author entry |
| `UnwitnessedTime` | 308, 8 | no signed intake bound, or it is not before the deadline and the first known-at |
| `SourceUnavailable` | 309, 4 | the first vintage is not in the archive |
| `VintageDiscrepancy`, `BasisDiscrepancy` | 222, 8 | scored with a revision; another value or unit |
| `ScoreDiscrepancy` | 233, 8 | another score or gain, or a score that nobody is owed |

The command prints the outcome as `outcome:<name>` in `refusal.evidence` and the report as
`data.forecast`. `tests/forecast_replay.rs` and `tests/journal_cli.rs` assemble the journals from the
protocol without producer types; the first uses the worked example of §11.

No claim: the author of a record is the party from whom the witness received it, because no author key is
checked. An author's own `claimed_at` decides nothing. The archive's known-at bound is as good as its
named source. Events are binary; continuous forecasts are scored elsewhere (GATE-FCST-01).

### Independent resource arithmetic (BD-009)

`resource_replay::verify_resource_replay` additionally reconstructs reservation
resources from the same verified bytes. It links no producer, core, ledger or
runtime reducer. The existing `JournalReplayExpectation` v1 stays unchanged; the
caller supplies a canonical `ResourceConfiguration` and independently pinned
configuration digest. That digest is BLAKE3 of
`b"fquarry.reservation-config.v1\0"` followed by the complete RFC 8785 configuration
object, exactly the binding carried in reservation requests. It covers cell,
Sim run/world, evidence cut, asset, support, half-open interval, every resource ID,
unit, quantum and opening. The pin is not a raw-file hash, and its provenance
remains the caller's responsibility. A matching pin does not establish a measured
opening or independently authenticated custody.

The checker uses exact unsigned integer quanta on at most 64 resource axes and
the existing 4 MiB/4,096-record journal budget. Every request, including refusals
and aliases, must bind the configuration and contain every axis explicitly,
matching event/transition, operation/phase, predecessor shape and scoped time.
Unknown or mixed plain/authorized reservation schemas fail. Refused proposals
need not be feasible and never change balances. Aliases refer to the original
successful disposition and never apply or re-admit an effect against later state.

For successful originals, the checker tracks original promises, explicit releases
and current ticket debit vectors independently of the producer's incremental
balance state. It derives `physical = opening - delivered`,
`reserved = promised - released - delivered`, and
`free = opening - promised + released`. All arithmetic is checked. Coupled
reservations must fit every axis; fulfilments and releases must fit the residual
promise. Corrections replace one original ticket's current vector, follow its
current revision and time, and apply only the net debit. Upward corrections and
zero-vector voids are supported within the original promise. A no-op correction,
correction after any discharge, stale revision, repeated reservation of a retained
business effect, or impossible committed balance fails. Finished reservations
and ticket identities remain retained for duplicate protection.

Authorized envelopes are projected only onto their resource command. Their
charter, bounded mandate path and actor must have the supported outer shape;
their authority semantics and hold state are not validated. A delivery or a ticket
correction may also carry `economics`, one to 32 posting objects. The checker
accepts them as part of the witnessed request and reads nothing in them: that a
posting balances, or names the right amount, account or policy, is not checked.
Postings on a reservation or release, an explicit empty list and an entry that is
no object fail with FQUARRY-REF-491. A sealed
`ResourceReplayReport` explicitly reports `verification_scope = ResourceArithmeticOnly`
and `authority_checked = holds_checked = measured_opening_verified = false`.
Its nested journal report retains the original witness/chronology status and
synthetic provenance. Resource reconstruction cannot return a report until the
full terminal, independent occurrence roster and supplied checkpoint pass.
Nothing here issues a gate Pass, confers execution authority or closes BD-009.

The standalone `journal` command opts into this reconstruction with
`--resources FILE --resources-digest HEX`. The pair is required together and
uses the same bounded regular-file admission as the journal inputs. The digest
is the domain-separated configuration pin described above. Success adds the
sealed resource report under `data.resources`; it preserves the nested journal
status, synthetic flag, false claims and `gate_status = Pending`. Omitting the
pair retains identity/coverage-only replay. The producer's
`ledger replay` query's `export` binding can provide the canonical
configuration bytes, while the caller must still select the expected digest
outside the reporter's control.

`tests/resource_replay.rs` independently assembles protocol bytes and freezes
hand-derived balances for coupled reserve/partial fulfil/second fulfil/correct/
release prefixes. Negative controls preserve valid journal framing and request
coverage while planting overbooking, excessive fulfilment/release, invalid
corrections, arithmetic overflow, stale chronology, altered scope/units/openings,
and malformed refused proposals. Additional controls cover aliases after
discharge, zero-effect refusals, authorized resource-only projection, exact wire
shapes, empty journals and terminal/roster failures.


### Independent recorded authority and exposure (BD-009)

`authority_replay::verify_authority_replay` extends the same single verified
journal traversal with strict historical grant validation and cumulative exposure
accounting. Its arguments match `verify_resource_replay`; the existing resource
configuration and independent digest pin remain mandatory. It links no producer,
core, ledger or runtime authority evaluator. The sealed report nests the unchanged
resource report, so journal coverage, exact terminal, witness and chronology checks
must all finish before any result is returned.

The checker requires the supported `fquarry.authorized-reservation.v1` envelope.
Every record, including aliases and refusals, has a strictly decoded charter,
bounded mandate path and actor basis. Typed sets must have the producer wire
ordering without duplicates; exact counters remain decimal strings. Recorded
identifiers, scope/world references, intervals, complete resource-axis ceilings
and the actor's evidence cut/configuration read are checked. Refused proposals
need not be grant-feasible and do not create exposure accounts. Aliases retain
their original effect and never re-admit a request against later grant state.
Recorded postings stay unread here too: the checker does not recompute the action
payload that binds them to the grant, and they count toward no ceiling.

For successful originals, the recorded company and Sim run/world must match.
The checker verifies the charter's named root, parent links, unique path IDs,
issuer-to-holder chain, leaf actor/workload, operation permission, purpose,
half-open validity and exact asset/support pair. Each child must narrow every
parent dimension and ceiling. Action class and clock must be a supported pair:
Dispatch with Event/Hour, Plant with Hour/Week, or Commercial with Day/Quarter/Year.
Development and Franchise requests remain unsupported because their distinct
nonce/signature consumers are outside this historical slice.

A successful reservation charges its charter and every mandate in the path.
Sibling grants therefore share their ancestor's cumulative ceiling even when
physical resources remain available. Fulfilments and corrections do not charge
again. Successors must retain the original typed account lineage; a release
refunds that lineage before comparison with its newly recorded ceilings, matching
the historical grant transition. Charter and mandate accounts remain distinct
even when their textual IDs match. Checked arithmetic and fixed bounds limit
replay to 4,096 accounts, 4,096 retained reservation lineages, 32 mandates per
request and 64 resource axes, within the existing journal byte/frame budget.

Each account reports `last_applied_ceiling`, `used` and `remaining` per axis.
The ceiling is from the latest successful recorded request touching that account;
it is not a claim about a current grant. The report uses
`verification_scope = RecordedGrantStructureAndExposure` and explicitly retains
`current_authority_checked = grant_authenticity_checked = holds_checked =
source_reads_authenticated = false`. The external expectation pin freezes the
recorded grants but does not authenticate their issuance. No live revocation,
current hold state, source-read truth, measured opening or execution authority is
established, and no gate is closed.

The standalone journal command opts into this check with `--authority-history`
and the existing `--resources FILE --resources-digest HEX` pair. The switch is
rejected without the pair or when repeated. Success retains `data.replay` and
`data.resources` and adds the sealed `data.authority` report. Legacy invocations
keep their output contract. Synthetic provenance and `gate_status = Pending`
remain unchanged.

The independently assembled tests cover lifecycle prefixes, aliases after
discharge, refused requests without effects, shared sibling ceilings, individual
axis limits, wrong-lineage release, parent attenuation, actor/root/issuer/world
mismatches, class/clock and scope-pair constraints, half-open time, strict refused
metadata, same-text typed accounts and release under a decreased ceiling.
Compiled-binary controls cover the positive mode, a physically feasible grant
overrun, legacy output, resource-pair requirements and duplicate switches.
