# JavaScript MCP Codec Consumer Fixture (`tests/conformance/js/`)

Single owner: **BD-024.01** (`WP-07`, M0 `GATE-SURF-02`). Reused unchanged by
M1 (`BD-043.01`), M2 (`BD-045`), and M3 (`BD-046`).

## Purpose
Verifies signed-byte, RFC 8785 JCS canonicalization, strict JSON refusal, exact
`BigInt` 128-bit integer/ratio/timestamp decoding, and Ed25519 signature parity
against Rust (`fquarry-wire` / `fquarry-cli`) and `fquarry-verify` (§12.4, §12.6,
ADR-SURF-04).

## Runtime Contract
- Zero external npm dependencies (uses only Node.js built-ins `node:crypto` and `node:fs`).
- Every run records `node_version` (`process.version`) in its JSON output for
  inclusion in step logs and verifier receipts.
- Negative control `--plant-float-decode` parses `9007199254740993` (`2^53 + 1`)
  through IEEE-754 `Number` (yielding `9007199254740992`) and fails with exit 8.
