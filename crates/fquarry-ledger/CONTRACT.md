# fquarry-ledger: immutable artifacts and prepared journals

This crate implements filesystem CAS, FMT-EXCHANGE-1, the effect identity index,
FMT-LEDGER-1 frames, immutable journal preparation and bounded prefix replay for
BD-008 (plan §§13.3–13.4 and 33.5). It stores and reloads actual bytes. A prepared
tip is not an activated business head: the mutable company-cell head, writer
fence, publication recovery and independent replay witnesses remain required to
complete BD-008.

## Inputs and outputs

CasStore::open takes a dedicated private directory and StoreLimits. The parent
directory must already exist. Reopening uses the existing files without an
in-memory index. The local layout is objects/<full-body-digest> and
exchanges/<full-manifest-digest>; both identifiers are full BLAKE3-256 digests.

ExchangeExpectation::new takes a purpose, typed core EvidenceCutId, explicit
ExpectedParent, producer reference, source-access reference and BodyEncoding.
The expectation comes from the consumer's independently admitted operation.
ExchangeExpectation::manifest_for computes a body digest and exact byte count.
A separately received manifest can be supplied instead.

CasStore::put_exchange accepts the original body bytes, its wire manifest and
the expectation. It checks all fields before writing. It returns an ExchangeRef
identifying the immutable canonical manifest. CasStore::get_exchange requires
the reference and a fresh trusted expectation, then reads and verifies the
manifest and body from disk. LoadedExchange preserves the body byte for byte.

The leaf DTO lives in fquarry-wire::exchange, without a core or ledger edge.
Its schema is fquarry.exchange.v1. The byte count is a canonical decimal string
restricted to u64. Genesis is an explicit parent variant; an omitted parent is
invalid. The body_encoding field is part of the manifest digest and expected
context.

## Validation and storage invariants

- Every operation checks exact schema, purpose, cut, parent, producer,
  source-access reference and body encoding. A body digest alone grants no reuse.
- Opaque bodies retain arbitrary original bytes, including CRLF, binary bytes
  and noncanonical JSON. CanonicalJson bodies must already equal their strict
  RFC 8785 JCS encoding; the store refuses rather than rewriting them.
- Every persisted manifest must be canonical JCS. Bounded strict decoding
  rejects duplicate or unknown fields, invalid digests, numeric byte counts,
  unsupported schema versions and missing references.
  Reserializing the validated DTO must reproduce those exact bytes, refusing
  positional arrays and alternate parent-variant shapes with different addresses.
- Encoded byte limits are checked before file allocation and reading. The reader
  also caps bytes read if a file grows after metadata inspection. Canonical JSON
  has additional decoded-byte, nesting and key budgets.
- Every persisted read recomputes both full digests and checks the body length.
  Reopening does not make old files trusted.
- Publication writes a uniquely created staging file, syncs its content and
  metadata, installs the final name with a same-directory no-clobber hard link,
  rechecks its bytes and syncs the final namespace. Existing names are verified,
  never overwritten.
- The body file and its namespace complete those steps before the manifest is
  published. A successful put returns only after the manifest file and namespace
  have been synced too.
- Exact retries return the same manifest reference. If that manifest already
  exists, the entire stored exchange must still verify before retry can proceed.
  A missing or corrupt referenced file is refused, not silently reconstructed.
- An interrupted put may leave a complete unreferenced body. A later exact put
  verifies and syncs it before reuse. Partial staging names are never read as
  objects. Only staging names owned by the current operation receive best-effort
  cleanup; final object names have no removal API.

Concurrent puts using separate CasStore instances are supported. Final names are
immutable, and a competing writer must present the same bytes to reuse a name.
All names derive from validated full digests; caller identifiers never become
filesystem path components.

## Custody, access and durability boundary

The caller must control the private store directory and its ancestors. New Unix
directories use mode 0700 and new files use 0600. Existing directory permissions
are not changed. Symlink and non-regular leaf entries, including namespace
symlinks, are refused. These checks are not a substitute for OS custody against
a hostile actor concurrently replacing paths.

An ExchangeRef and its manifest are internal scoped metadata. This crate does
not publish a public digest, redacted handle, hiding commitment or public status
projection. Confidentiality and permitted copying must be admitted before bytes
enter the store. Equality of producer and access references does not authenticate
a producer, establish a licence, verify an access grant, or validate a source
document's business meaning.

The backend uses std file and directory sync_all and same-filesystem hard links.
Its usable barrier support depends on the platform. This is a local storage
candidate, not an admitted StorageProfile or evidence of power-loss durability.
The macOS device-cache barriers, independent fault matrix, backup and restore,
retention, journal framing, fences and authority publication remain their planned
owners' work.

A put acknowledges immutable storage only. A manifest can become readable before
the final directory sync completes; its mere presence is not a business commit
or a durability receipt. Any error, including an error after final-name promotion,
may leave complete files behind. It never means that nothing was written. Exact
retry revalidates and resyncs those files. No economic effect or mutable head is
created, so this API does not return a business commit-unknown disposition.

## Refusals

| Code | Exit | Meaning in this slice |
| --- | ---: | --- |
| FQUARRY-REF-231 | 6 | Trusted purpose, cut, parent, producer, access or encoding does not match. |
| FQUARRY-REF-232 | 8 | Exchange schema, canonical encoding, reference, digest, length or regular-file invariant fails; referenced exchange data is missing. |
| FQUARRY-REF-235 | 5 | Storage I/O/barrier support or explicit configuration is unavailable. A failed put can still have installed immutable names. |
| FQUARRY-REF-236 | 8 | Encoded or decoded data exceeds the caller's byte/structure budget. |

These are exchange objects. The registered source/corpus/data-lane artifact
precedence for FQUARRY-REF-267 is not implemented by relabelling these errors.

## Verification scope

tests/cas_exchange.rs exercises persisted reopen, raw-byte retention, a fixed
full BLAKE3 body digest, exact retries, independent-handle concurrent puts, every
scope axis, malformed and noncanonical manifests, canonical body checks,
truncated/changed/missing objects, unreferenced-object reuse, bounded reads and
symlink rejection. examples/exchange_round_trip.rs performs a real store/reopen
round trip using project-authored synthetic ticket bytes. Its standalone JSON marks
those bytes synthetic and reports the exact byte count, full body/manifest digests,
reopen and retry result. Usage errors exit 2; storage errors retain CasError's
refusal code and exit. tests/e2e/bd-008.sh records the actual RCH build and local
execution separately, then independently checks the persisted fixture and context.

These local controls are implementation checks. They do not establish
GATE-LEDGER-01, GATE-LEDGER-03, a qualified StorageProfile, witness authenticity,
full population coverage or BD-008 completion.

## Occurrence and business-transition identity

DESIGN (ADR-LEDGER-01, INV-LEDGER-2): `effect::EffectRequest` binds the core
occurrence, domain-effect and transition IDs to a phase, optional predecessor
and bounded canonical semantic JSON. Its BLAKE3 fingerprint covers a versioned
domain tag, length-delimited identity binding and canonical body. Occurrence,
transport spelling, writer epoch and expected head do not alter that fingerprint.
The domain adapter must include units, scope and authoritative event/revision in
the body and resolve business identity before constructing the request.

`EffectIndex::preflight` distinguishes a new request, an exact occurrence retry
and a fresh occurrence for an existing transition. Changed semantic content at
either occupied key refuses with FQUARRY-REF-306 (exit 6). Exact retries return
the stored disposition, including a prior refusal. A refused attempt binds its
occurrence without reserving the business transition, so a newly admitted attempt
under a fresh occurrence can later succeed.

`record` indexes a new original disposition; `record_alias` binds a fresh
occurrence directly to the original successful receipt without applying another
effect. The caller must durably record the alias before acknowledging it. Merely
returning an old receipt would leave the new occurrence available for reuse.
Replaying originals and aliases through these same methods rebuilds the index.
Duplicate originals, unknown or mismatched alias receipts, and inconsistent
phase/disposition combinations fail integrity with 232 (exit 8).

Successful predecessors must already exist and belong to the same effect;
missing, foreign or self predecessors refuse with 231 (exit 6). Corrections need
a predecessor and a `Compensated` disposition. Refusals may retain an unresolved
predecessor without admitting it. All fallible checks precede index mutation.
Explicit occurrence/transition limits refuse with 236 (exit 8), never evict old
identities. Receipt sequence numbers serialize as canonical decimal strings.

The index must be built from a verified committed prefix, or validated on a
private copy before publishing that prefix. It neither authenticates authority
or receipt access nor checks available stock, reservation residuals, economic
caps, phase-specific admission or the correctness of an authorized correction.
Those belong to the domain reducer and authority boundary. No index call writes
storage or establishes a durable business commit.

`tests/effect_identity.rs` covers the protocol preimage independently spelled
from the candidate serializer, semantic/transport identity, changed-payload
conflicts, refusal recovery, durable-alias replay semantics, corrections,
predecessor isolation, strict codecs and atomic budget refusal. Its synthetic
index replay is not a process-crash or power-loss qualification.

## Framed journal records

DESIGN (FMT-LEDGER-1, ADR-LEDGER-02): `frame::JournalFrame` binds cell, full typed
world, evidence cut, writer epoch, sequence, explicit previous head, body digest
and byte length, disposition and optional effect identity. The canonical JCS
payload is prefixed by `FQRY`, a big-endian u16 version (1), and a big-endian u64
payload length. A big-endian u32 CRC-32/ISO-HDLC trailer covers the header and
payload. The CRC detects damaged framing; full BLAKE3 addresses establish content
integrity. Neither supplies signer authentication.

All counters use exact decimal strings and fit u64; epochs start at 1 and
sequences at 0. Sequence zero requires an explicit genesis parent. The codec
checks compensation/predecessor shape, supported schema/version, exact framing
length, canonical JSON and its unique serialized wire shape. Truncations,
trailing bytes, altered CRCs, duplicate/unknown fields and malformed counters
refuse with 232 (exit 8). Encoded, decoded, nesting and key limits refuse with
236 (exit 8). Caller field strings, including JSON escape expansion, are bounded
before serialization; declared frame lengths are bounded before decoding.

`tests/journal_frames.rs` carries a literal 295-byte canonical payload whose
313-byte frame has CRC `bf811e0c`, independently derived with Python zlib. The
standard CRC check string `123456789` yields `cbf43926`. These are framing known
answers, not evidence of witness authenticity or storage durability.

## Immutable preparation and bounded prefix replay

`journal::JournalStore` uses the existing private CAS. Its raw-object seam is
crate-private; external exchange consumers still supply `ExchangeExpectation`.
`JournalContext` is supplied independently and fixes cell, Sim run/world and
evidence cut for the entire prefix. `JournalTip` supplies the expected full frame
digest and terminal sequence. An explicit absent tip selects genesis, regardless
of other unreferenced objects in storage. The store never guesses a current head.

`verify` re-reads every referenced frame and body, recomputes their full digests,
checks lengths, context, contiguous sequence and monotone writer epochs, and
reconstructs the effect index from genesis. Semantic JSON is retained canonically
in the versioned payload; replay rebuilds its fingerprint. An alias must name the
exact prior original digest, sequence and disposition. Missing/corrupt records,
duplicate original effects, forged aliases and invalid effect history refuse
with 232 (exit 8); a consumer context mismatch retains 231 (exit 6).

Replay bounds frame count, per-frame and per-payload bytes, semantic structure,
and cumulative frame/payload bytes. Read limits apply before file allocation,
including the remaining cumulative budget. A declared body length mismatch is
an integrity refusal, even when it is caught by the bounded reader. No partial
history or index is returned after failure.

`prepare` verifies the selected base afresh, resolves idempotency, validates a
private index, and persists the payload before the framed candidate tip. Exact
retries return the original disposition without appending. A fresh occurrence
retry persists an alias record and returns the original result. Changed content
refuses with 306 (exit 6); an append epoch below the selected prefix refuses with
231 (exit 6). The supplied admission disposition cannot overwrite a retry's
original result. An existing candidate is fully verified before reuse, so retry
does not silently recreate its missing referenced body. `JournalEntry::applies_effect`
excludes aliases and refusals from a domain fold. Stock, reservation residuals
and authority remain the domain adapter's responsibility.

The returned `PreparedAppend` explicitly retains its base. A future fenced
publisher must compare that base, activate the tip atomically, establish the
required barriers, and recover ambiguous publication before acknowledging a
business effect. Epoch monotonicity here is not a writer fence. Immutable files
left by failed/discarded preparation do not change any selected prior prefix.
There is no current-head, business-commit or exit-9 recovery API in this slice.

`tests/journal_history.rs` exercises actual file storage and fresh-handle replay,
the hand-derived 100−60=40 st reservation/fulfilment case, a duplicated 20-st
ticket retaining 80 st, exact and alias retries, refusal then admission, discarded
suffixes, context mismatches, budgets, missing/corrupt objects, and validly
rechecksummed but inconsistent sequence/epoch/alias records. The executable
`examples/journal_round_trip.rs` performs the 60-st case with two reopen cycles
and emits explicitly synthetic JSON. `tests/e2e/bd-008.sh` independently checks
its persisted framing, links, aliases and arithmetic alongside the exchange case.

These are producer checks of immutable preparation and replay. They do not
complete the live-head interruption/lost-ack cases of GATE-LEDGER-01, qualify
GATE-LEDGER-03, or close BD-008. Integrity establishes what the supplied prefix
contains; independent coverage, source correctness, current-head freshness and
authority remain separate.
