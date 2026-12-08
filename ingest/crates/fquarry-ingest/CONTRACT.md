# `fquarry-ingest` Contract (WP-08 / BD-019.03)

- **Closure:** `ingest` (second and final counted crate under the M0–M1 two-crate ingest ceiling, alongside `fquarry-mirror`; `INV-SCOPE-1`, `ADR-SUB-02`).
- **Allowed dependencies:** `fquarry-mirror` (same closure), `fquarry-wire` (leaf wire interchange only), and registered standard serialization/hashing/archive crates. Never depends on `fquarry-core`, `fquarry-ledger`, `fquarry-runtime`, `asupersync`, FrankenSim, or `franken_accounting`.
- **Exchange boundary:** Crosses into `main` strictly via `FMT-CORPUS-1` (`fquarry_wire::corpus::ValidationCorpusManifest`) and `exchange/` files.
- **Safety:** `#![forbid(unsafe_code)]`.
- **Owned guards & invariants:**
  - `G-DATA-QUAR` (`INV-DATA-4`, `ADR-DATA-05`): strict `FMT-DIALECT-1` (`registries/dialects.toml`) decoding (`FQUARRY-REF-260`, exit 3), `ImportQuarantineRegion` with `Untrusted<Text>` isolation, exact row conservation (`rows_in == rows_accepted + rows_quarantined + rows_excluded`, `rows_dropped == 0`, `FQUARRY-REF-261`, exit 8), structural subtotal tagging (never substring `"total"`), unadjudicated duplicate-candidate preservation, and PII column dropping + residual `>=3`-char token scan (`FQUARRY-REF-265`, exit 7).
  - `G-DATA-MIRROR` (`INV-DATA-3`): CAS adoption of verified mirror payloads by `content_sha256` and `terms_sha256`; every read re-checks both digests with zero silent stand-ins (`FQUARRY-REF-267`, exit 8).
  - `G-DATA-CIRC` (`INV-DATA-5`, `ADR-DATA-04`, `KA-AGG-33`): typed `LineageRole` closure proof covering all 7 dispositions (incl. `Y = X + Z` witnessed residual), unknown-ancestry refusal, and overlapping-path reporting (`FQUARRY-REF-270`, exit 3).
  - `G-DATA-SYNTH` (`INV-DATA-6`, `ADR-DATA-06`): typed absences (`W`/`x`/`D`; zero-coerced refuses `FQUARRY-REF-254`, exit 3) and strict synthetic partition (`synthetic: true`, `RealEntityAnalog`, or oracle `Transferred` artifact refuses `FQUARRY-REF-259`, exit 8 in real gates).
- **No-claim boundary:** These crate routines and fixtures verify ingest quarantine, CAS integrity, and lineage proof structure; they never certify operating skill, investment suitability, reserve disclosure, or independent `fquarry-verify` milestone admission (`PassSelfVerified` stays pending until independent verifier replay).

## Delimited quarantine records

`quarantine_bytes` consumes logical records through the shared, bounded
`fquarry-wire::corpus::delimited` syntax codec. Quoted delimiters, doubled quotes and
embedded newlines survive decoding; BOM and LF/CRLF/CR framing are recognized. Blank
data records are counted and processed. Malformed quote syntax or an empty/duplicate
trimmed, ASCII-case-insensitive header identity refuses FQUARRY-REF-261 before any
successful report. Existing source policy, suppression and structural classifiers stay
in this crate. `QuarantinedRow.row_number` remains the one-based logical data-record
ordinal; codec errors also identify physical source positions without source contents.

Malformed-width PII redaction and residual scans cover the complete logical record,
including embedded newlines. The shared synthetic fixture and standalone integration
tests compare all report fields and canonical digests with the main CLI, including the
one-record/25-ton quoted-newline case. They test parser behavior and do not substitute
for a CAS-pinned real workbook or independent real-source gate verification.
