# Independent Derivation of BD-013 Toy-Gate Known Answers

FACT (ADR-VERIFY-04, BD-013 AC 1 & AC 6): Every expected digest in
`toy_gate_known_answers.json` was derived directly from canonical RFC 8785 JCS
UTF-8 byte strings using the external CLI tool `b3sum` (`b3sum 1.8.7`,
`/opt/homebrew/bin/b3sum`) rather than from any candidate Rust implementation in
`fquarry-verify` or producer code.

## Exact Reproduction Commands

Run each command in any POSIX shell with `b3sum` on `PATH` (no trailing newline
is fed to `b3sum`):

### 1. Pinned Toy Input (`toy_fixture_input`)

```bash
printf '%s' '{"cut":"m0-toy-cut-001","opening_dry_st":"100","shipped_dry_st":"60","synthetic":true}' | b3sum --no-names
# -> 13a5d36fdd4b66d9c6a21dffc80a04ff5267ca4a35542576976939aec2134b35
```

### 2. Three Deterministic Step Outputs (`100 - 60 = 40` dry short tons)

```bash
printf '%s' '{"cut":"m0-toy-cut-001","input_count":"1","stage":"toy_step_01_prepare_inputs","synthetic":true}' | b3sum --no-names
# -> 7fd85529aa950cf14e7876462abf08457f8af0669804eff6f15335d55a1dd1d1

printf '%s' '{"closing_dry_st":"40","cut":"m0-toy-cut-001","opening_dry_st":"100","shipped_dry_st":"60","stage":"toy_step_02_exact_balance","synthetic":true}' | b3sum --no-names
# -> 16f9b846dddfafdf45af65a98d638ab110fc111c6fc7bfe64429bf66c55c440f

printf '%s' '{"closing_dry_st":"40","cut":"m0-toy-cut-001","stage":"toy_step_03_seal_summary","steps_verified":"3","synthetic":true}' | b3sum --no-names
# -> 4f5cb5f13dbf19959cc9f59ba5237a564d7761e667f1c6813b5043b6dc0a89df
```

### 3. Declared 3-Step Roster Digest (`gate-verify-01-toy-v1`)

```bash
printf '%s' '{"roster_id":"gate-verify-01-toy-v1","schema":"fquarry.step_roster.v1","steps":[{"required_detail_fields":["cut"],"step":"toy_step_01_prepare_inputs","world":"Replay"},{"required_detail_fields":["cut"],"step":"toy_step_02_exact_balance","world":"Replay"},{"required_detail_fields":["cut"],"step":"toy_step_03_seal_summary","world":"Replay"}]}' | b3sum --no-names
# -> 27e2e3b11a81fa6f3e06c6ea443590c5685e22f1597167b2bc4f647c7b21a86e
```

### 4. Step-Log Genesis `prev` (`run_id = "toy-run-001"`)

```bash
printf '%s' '{"roster_digest":"27e2e3b11a81fa6f3e06c6ea443590c5685e22f1597167b2bc4f647c7b21a86e","run_id":"toy-run-001","schema":"fquarry.steplog.genesis.v1"}' | b3sum --no-names
# -> 86e6f7f100c7348e69204e196ba586c732ea0f897bc9874b946dd4012b4d4714
```

### 5. Canonical `pinned_inputs` Array Digest (`IndependenceClaim::Recomputation`)

```bash
printf '%s' '[{"digest":"13a5d36fdd4b66d9c6a21dffc80a04ff5267ca4a35542576976939aec2134b35","name":"toy_fixture_input","provenance":"protocol_control"}]' | b3sum --no-names
# -> 7dda9126325e4b9a6a7983fbb5cbc26215b2717c84d688149f86e4c083b598d8
```

### 6. Mutated Controls Specification Digest (`OperatingCharacteristic::Deterministic`)

```bash
printf '%s' '["duplicate_step","extra_step","missing_clean_input_manifest","omitted_step","reordered_step","same_principal","stand_in_fixture","steplog_sequence_gap","substituted_principal","unpinned_build","unregistered_runner","wrong_cut"]' | b3sum --no-names
# -> 79460b002a47adacf9c64389a6431c7574c3a63a25d730d09646d84a276e7a36
```

### 7. Independent Oracle Derivation Digest (`IndependenceClaim::Implementation`)

```bash
printf '%s' 'b3sum-independent-derivation:GATE-VERIFY-01:m0-toy-cut-001' | b3sum --no-names
# -> f097097d9509021aaf37788fdbebfc17185276e32000596ac2ec52c8e545893d
```

### 8. BD-001.01 `CleanBuildManifest.source_tree` Known Answer (producer/verifier parity)

The two-file tree written by `write_source_tree_kat_fixture` (`verify_unit.rs`) and
`write_fixture` (`crates/xtask/tests/source_tree_kat.rs`) hashes `Cargo.toml` =
`[workspace]\n` and `src/lib.rs` = `pub fn f() {}\n`; its `target/`, `data/`,
nested `runs/` and `.DS_Store` entries fall in the producer's skip lanes. The
digest is `BLAKE3(u64_be(34) || "fquarry.clean_build.source_tree.v1" || JCS)`,
the construction of `xtask::canonical::Digest::of_domain_bytes`:

```bash
A=$(printf '[workspace]\n' | b3sum --no-names)
# -> 72b3e746a1f0eae062e566ce333120dd8315191268aefb626851fca4e700b7f8
B=$(printf 'pub fn f() {}\n' | b3sum --no-names)
# -> 13c44134a9bc28e5f5fdbe095ece0fca35befd714457e680736d6d4ce5038fd3
{ printf '\000\000\000\000\000\000\000\042'
  printf '%s' 'fquarry.clean_build.source_tree.v1'
  printf '[{"digest":"%s","path":"Cargo.toml"},{"digest":"%s","path":"src/lib.rs"}]' "$A" "$B"
} | b3sum --no-names
# -> 0ff6e40c363c9e5c4c73b1e6d606f662ec86b8bcae059fc75e76282e46005891
```
