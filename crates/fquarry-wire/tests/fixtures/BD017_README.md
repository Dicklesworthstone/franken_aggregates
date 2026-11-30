# BD-017 Known-Answer Step-Log Fixtures (`bd017_fixtures.json`)

Every digest in `bd017_fixtures.json` was derived **outside `fquarry-wire`** using the
independent reference `b3sum` CLI (`b3sum --no-names -`) over compact RFC 8785 JCS UTF-8 bytes
(ADR-VERIFY-04, BD-017 AC 5).

## Fixed Four-Step Roster (`bd-017-fixture-four-step`)

1. `step-0-prepare` (`world = "Reality"`, required detail: `inputs_digest`, `recorded_at_ns`)
2. `step-1-execute` (`world = "Sim"`, required detail: `inputs_digest`, `recorded_at_ns`)
3. `step-2-verify` (`world = "Replay"`, required detail: `inputs_digest`, `recorded_at_ns`)
4. `step-3-seal` (`world = "Reality"`, required detail: `inputs_digest`, `recorded_at_ns`)

## Independent `b3sum` Derivations

| Artifact | Preimage rule | External `b3sum` BLAKE3-256 |
|---|---|---|
| `roster_digest` | `b3sum` of `roster_jcs` (`fquarry.step_roster.v1`) | `b6af13ec1c3962539f83076f872ecbc71bfe489b005c16405de54567d84484d7` |
| `genesis_digest` | `b3sum` of `{"roster_digest":"b6af...","run_id":"bd-017-fixture-run-001","schema":"fquarry.steplog.genesis.v1"}` | `22d041c07b8e992a4c94c931d8b88347d9cf81d7d6adf9f98166416deee2a637` |
| `record[0]` (`seq = "0"`) | `prev = genesis_digest`; `b3sum` of `valid_record_jcs_lines[0]` | `511f6a07d19a5b8877eda483c6198852d1f5d486c0aa099379334aa640908ef0` |
| `record[1]` (`seq = "1"`) | `prev = digest(record[0])`; `b3sum` of `valid_record_jcs_lines[1]` | `e8fb57fe562bc782990878d7ec2a70ba9f10469035d0ba4bef7ae67f08d65ae2` |
| `record[2]` (`seq = "2"`) | `prev = digest(record[1])`; `b3sum` of `valid_record_jcs_lines[2]` | `ae324a44227cbeb127e354b07794d204fab2248fb004c0c7e867eb3856edf2d2` |
| `record[3]` (`seq = "3"`) | `prev = digest(record[2])`; `b3sum` of `valid_record_jcs_lines[3]` | `3dc09ccefd5890bfa68a4d0e15e7481895a9fe139c40e6b8363bae81f4e728c4` |

Reproduction command for any entry:
```bash
jq -j '.valid_record_jcs_lines[0]' crates/fquarry-wire/tests/fixtures/bd017_fixtures.json | b3sum --no-names -
```

## Seven Negative Controls (each exits `8` from checker CLI)

1. `gap`: `seq` `(0, 1, 3)` -> `Gap` at `seq = 2`
2. `reorder`: `seq` `(0, 2, 1, 3)` -> `Reorder` at `seq = 1`
3. `duplicate`: `seq` `(0, 1, 1, 2, 3)` -> `Duplicate` at `seq = 2`
4. `broken-link`: 1 byte altered in record 1 (`"note-step-1"` -> `"note-step-X"`) -> `BrokenLink` at `seq = 2`
5. `truncated`: 3 of 4 declared steps `(0, 1, 2)` -> `Truncated` at `seq = 3`
6. `extra-step`: undeclared 5th step `"step-4-undeclared"` chained after record 3 -> `ExtraStep` at `seq = 4`
7. `non-canonical-encoding`: exact integer `"duration_ms":35` as JSON number token in record 1 -> `NonCanonicalEncoding` at `seq = 1` (`FQUARRY-REF-491`)
