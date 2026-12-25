# fquarry-ledger: immutable artifacts, journals and fenced cells

This crate implements filesystem CAS, FMT-EXCHANGE-1, the effect identity index,
FMT-LEDGER-1 frames, immutable journal preparation, bounded prefix replay and
fenced local-cell publication for BD-008 (plan §§13.3–13.4 and 33.5). It stores
and reloads actual bytes. A prepared tip is not an activated head; `cell::Cell`
adds explicit head selection, writer fencing and publication recovery. Storage
profile qualification, independent witnesses and the runtime authority boundary
remain required. This implementation does not close BD-008 or an independent gate.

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
The macOS device-cache barriers, the qualified storage profiles with their
kernel-crash, power-loss and disk-loss witnesses, retention and authority
admission remain their planned owners' work (BD-059 for the profiles). The M0
fault matrix and the restore have their own section below.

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

These are exchange objects. FQUARRY-REF-267 is about registered data-lane artifacts, and only
`adopted` raises it here (next section). The command line's corpus lane raises it for corpus blobs
(`corpus_routes.rs` alters and removes one).

## Reading an adopted file (BD-019.07)

`adopted::AdoptedFile` reads one captured file from the store that `fquarry-ingest adopt` writes. It is
opened by source and mirror receipt. The adoption record has to decode and name both. `content` and
`terms` check the SHA-256 that the record gives. `rows` leaves that check to `AcceptedRowsReader::open`,
which decodes the rows. A missing, changed or oversized file refuses FQUARRY-REF-267 (exit 8), and an
unreadable one FQUARRY-REF-235 (exit 5). The module writes nothing and never looks for another file.
`fquarry claim show` and `xtask slices` read through it, and their tests change and remove stored files.

## Verification scope

tests/cas_exchange.rs exercises persisted reopen, raw-byte retention, a fixed
full BLAKE3 body digest, exact retries, independent-handle concurrent puts, every
scope axis, malformed and noncanonical manifests, canonical body checks,
truncated/changed/missing objects, unreferenced-object reuse, bounded reads and
symlink rejection. examples/exchange_round_trip.rs performs a real store/reopen
round trip using project-authored synthetic ticket bytes. Its standalone JSON marks
those bytes synthetic and reports the exact byte count, full body/manifest digests,
reopen and retry result. Usage errors exit 2; storage errors retain CasError's
refusal code and exit. tests/e2e/bd-008.sh runs the example and independently
checks the persisted fixture and context.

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

The returned `PreparedAppend` explicitly retains its base. `Cell` supplies the
local fenced publisher described below. Calling `JournalStore::prepare` alone
never activates the tip. Epoch monotonicity in an immutable prefix is not itself
a writer fence. Immutable files left by failed/discarded preparation do not change
any selected prior prefix.

`tests/journal_history.rs` exercises actual file storage and fresh-handle replay,
the hand-derived 100−60=40 st reservation/fulfilment case, a duplicated 20-st
ticket retaining 80 st, exact and alias retries, refusal then admission, discarded
suffixes, context mismatches, budgets, missing/corrupt objects, and validly
rechecksummed but inconsistent sequence/epoch/alias records. The executable
`examples/journal_round_trip.rs` performs the 60-st case with two reopen cycles
and emits explicitly synthetic JSON. `tests/e2e/bd-008.sh` independently checks
its persisted framing, links, aliases and arithmetic alongside the exchange case.

These are producer checks of immutable preparation and replay. They do not
qualify GATE-LEDGER-03 or close BD-008. Integrity establishes what the supplied
prefix contains; independent coverage, source correctness, current-head freshness
and authority remain separate.

## Fenced local-cell publication and recovery

DESIGN (INV-LEDGER-1, G-HEAD-1, G-DURABILITY-1): `cell::Cell::open` binds a
dedicated private directory to an independently supplied `JournalContext` and
`JournalLimits`. Context is retained even at explicit genesis; an empty cell
cannot be reopened under another company, Sim world or evidence cut. Persisted
controls use bounded canonical encoding. Missing or malformed initialized
controls fail closed instead of resetting the journal. Genesis requires this
opener to create the permanent lock and find an empty object store. An abandoned
partial initialization is not automatically repaired; retained committed or
prepared objects cannot silently acquire a new genesis after control loss.

A permanent regular-file lock inode serializes all publication and recovery.
Readers hold its shared OS lock while selecting and verifying the served prefix;
writers hold its exclusive lock through admission and publication. Writer claims
durably advance a monotonic epoch. Every commit rechecks the token, so a newly
claimed writer fences previous tokens. The implementation never replaces or
unlinks the lock inode. These mechanics require the private filesystem custody
described above; they do not resist an administrator rewriting the whole store.

`Cell::read` verifies the actual selected head. `Cell::claim_writer` returns a
writer token. `CellWriter::commit` accepts the caller's expected head, an
`EffectRequest`, and an admission callback over the freshly verified prefix and
request. A new request requires the expected head and a current writer epoch;
stale ledger heads and tokens refuse with 231 (exit 6). The runtime action layer
remains responsible for its distinct stale-basis 302 projection.

Occurrence and transition identity are resolved before new-resource admission.
An exact retry returns its original disposition without appending, even when the
original expected head is now old. A fresh occurrence for an identical successful
transition appends an alias and returns that same original receipt. Neither retry
runs the new-resource callback. Conflicting bytes retain 306 (exit 6). The caller
must check current receipt visibility on all paths, including retries.

The admission callback runs under the same exclusive lock as publication. It
must derive its result from the supplied prefix and exact request, validate
resource residuals and any authority predicates required by its caller, and
return `Committed`, `Refused` or `Compensated`. It must be side-effect-free and
must not recursively call the cell: the append is the sole state change, and a
failed publication must leave no external resource mutation. A refused record
binds its occurrence while applying no resource delta. Ledger identity checks
do not replace the domain's quantity, reservation, cap or correction rules.

Publication prepares and syncs immutable bodies and frames first. It then
durably records the old head, candidate head and occurrence in a recovery marker,
flushes a staged head, and atomically replaces the live head. The successful
head-file and head-namespace barriers establish the local commit boundary.
The exclusive lock withholds reader visibility and acknowledgement until that
boundary. An error known to precede head replacement leaves the old head and
returns 235 (exit 5). An error after possible replacement but before the commit
barrier returns 310 (exit 9), suspends that writer and retains the recovery
marker. Other handles cannot treat a pending head as a committed read or start
another writer before recovery.

`Cell::recover` takes the exclusive lock, compares the actual head with the
marker's old and candidate heads, verifies the selected reachable prefix and
re-establishes its file and namespace barriers. Selecting the candidate also
requires the exact marked occurrence and immediate predecessor relationship.
Recovery returns the selected head and, when present, that occurrence's original
disposition. It never reapplies a resource delta or guesses a third head. The
suspended token remains unusable; a fresh writer claim is required.

Marker cleanup follows the successful head barrier. If cleanup fails after that
barrier, `cleanup_pending` reports housekeeping still needed alongside the known
successful result. This is not an unknown business disposition: a live absent
marker cannot expose an unsynced head. A retained or crash-reappearing marker is
resolved by the same recovery operation. Failure to clear a marker can withhold
availability even when its selected head is already valid.

`tests/cell_commits.rs` exercises persisted active heads, fresh-handle reads,
exact and alias retries, competing writers, stale heads and epochs, checked
synthetic stock/reservation admission, and corrupt controls. Cell unit tests
inject failures on either side of head replacement and check old/new recovery,
reader blocking and suspended writers. These are direct implementation checks,
not power-loss experiments or an independent storage qualification. The
standalone `examples/cell_round_trip.rs` exercises the actual fenced 60-st
reservation/fulfilment path with reopen and replay; its output identifies the
synthetic fixture and local storage candidate scope. It also persists a fresh
occurrence alias and refuses a second 60-st reservation against the remaining
40 st. A same-directory rerun returns the original dispositions without adding
frames. `tests/e2e/bd-008.sh` independently checks the active control files, frame
chain, CRCs, full digests, aliases and resource fold alongside the immutable cases.

`tests/gate_ledger_01.rs` holds the GATE-LEDGER-01 fixture as a table of named
cases, each runnable alone, over the same cell setup as `cell_commits.rs`: 60 st
reserved and fulfilled once through an interruption, a lost acknowledgement, an
exact retry, a changed payload and a fresh occurrence, and a 20-st ticket accepted
twice that leaves 80 st. It also tests four properties. A journal of 1–64 frames
verifies untouched and refuses with 232 after any flipped byte or any dropped,
repeated or reordered frame, also when the chain is hashed again. An unpublished
tail cut at every byte offset recovers the committed head. For up to 32 mixed
requests the total debit equals the sum over distinct authorized transitions
(INV-LEDGER-2). Equal canonical bytes share one reference that another purpose
cannot open. A reducer that debits an alias fails the 80-st case and the debit
property. `tests/e2e/bd-008.sh` runs the eleven fixture steps and logs each one's
head before and after, stock, disposition and refusal.

The only admitted world at this boundary is Sim. No actuator, external book
posting, authenticated mandate, public receipt projection, backup/restore trust
root, independent head witness or platform durability qualification is supplied.
**Integrity establishes what was committed under a named cut. Coverage, correct
source measurements, numerical validity, and the authority to act all require
separately witnessed predicates.**

## Coupled resource reservations and current-ticket corrections

DESIGN (BD-049.01, ADR-AUTH-03, §33.5): `reservation` provides a pure bounded
resource reducer for the existing company cell. It accepts a separately supplied
`ReservationConfig` binding the full cell, Sim world and evidence cut, asset,
support, effective interval, and at most 64 physical resource definitions. Each
definition names its ID, unit, registered integer quantum and exact opening.
Sorted canonical configuration bytes have a domain-separated full BLAKE3 digest;
every request carries that digest. Changing an opening, scope or interpretation
cannot reinterpret an existing request. The configuration is not authenticated
evidence that the opening was measured or complete.

`ReservationConfig::request` produces a bounded canonical effect request with
the authoritative transition identity, effective time and operation. Every
configured resource axis is explicit, including zeros; missing dimensions are
not treated as free capacity. Decimal integer wire encoding is checked. The
request operation and effect phase must agree, and all operations after Reserve
name a predecessor.

`ReservationState::apply_new` consumes distinct successful transitions after
the existing effect index resolves retries. Reserve charges all requested
resources jointly, Fulfil converts part of a reservation into a physical debit,
Correct replaces the current revision of an original ticket, and Release
discharges only outstanding promise. All checks and checked integer arithmetic
precede installation of the new state. A failed axis leaves every other axis
unchanged. The state retains completed reservations and ticket revisions and has
explicit reservation/ticket budgets. A new transition ID cannot reopen an
already reserved business effect.

`ReservationState::effect_state` exposes a borrowed, serializable view of one admitted
reservation at the replayed head. It includes the original reservation transition and instant,
remaining and released amounts in the configuration's quanta, and every original fulfilment
ticket with its current revision, revision instant and replacement amounts. Unknown effects
return `None`; completed reservations retain their tickets and release history. The view
provides no mutation handle and grants no authority to submit the next transition. A caller
serving an older receipt must label this projection with the head used for the replay.

A correction adjusts only the net debit and restores the corresponding promise:
reserve 60 of 100 dry st, ship 20 then 40, and correct the second ticket to 35.
The physical/reserved/free triples are 100/60/40, 80/40/40, 40/0/40 and 45/5/40.
Releasing the remaining five changes the last triple to 45/0/45. These are
hand-derived synthetic known answers from §33.9. A release does not undo a
completed movement. Corrections after any discharge are conservatively withheld
until an explicit amendment/adjustment path exists; discharged promises cannot
be silently recreated. A zero-valued request remains structurally readable and
receives a resource refusal without changing balances.

Resource shortfalls and inadmissible lifecycle acts return FQUARRY-REF-304
(exit 6); changed context or predecessor returns 231 (exit 6); invalid
representation returns 232 (exit 8); exhausted bounded state returns 236
(exit 8). Existing effect and wire errors retain their applicable classifications.

This is the resource admission slice of BD-049.01. It does not implement the
full parcel `CustodyMass` model, measured-opening reconciliation, automatic
unit conversion, capacity scheduling, settlement or external accounting, grant
authentication/attenuation, legal holds, or an action route. Resource feasibility
does not authorize an effect. BD-049.01 and its independent gate remain open.

### Replay and fenced admission

`reservation_cell::replay_reservations` rebuilds resources from a
`VerifiedJournal`, whose trusted context is now retained even for an empty
prefix. Every record is checked against the supplied configuration, including
refusals and aliases. Only successful originals change resource state, and each
one is checked again for feasibility and current lifecycle state. A
cryptographically well-formed but infeasible committed history is a verification
failure, not a usable balance.

`admit_reservation` is a side-effect-free callback for `CellWriter::commit`.
It folds the freshly verified prefix under the existing publication lock and
derives the requested transition on private state. A resource shortfall becomes
a persisted Refused disposition; context, predecessor, representation and
budget errors remain errors. The cell owns exact retry, fresh-occurrence aliases,
fencing and recovery; this adapter introduces no second retry index or storage
protocol. Callers must still check mandate, holds and receipt visibility,
including retry paths.

The independently supplied opening becomes bound by the first recorded request;
an empty cell does not authenticate or persist a resource opening by itself.
The adapter is scoped to a reservation journal and rejects unrelated semantic
bodies instead of silently skipping them. A future mixed-domain dispatcher must
explicitly route and validate every effect.

`tests/reservation_cell.rs` covers actual filesystem reopen between partial
shipments, correction and discharge; exact and alias correction retry; coupled
resource admission/refusal; replayable zero and capacity refusals; later
admission after a refused attempt; changed-payload and stale-revision conflicts;
opening reinterpretation; and planted infeasible committed history.
`examples/reservation_round_trip.rs` runs the same production reducer through
real fenced cell publication and emits explicitly synthetic JSON. These are
producer checks, not independent authority or durability qualification.

## Economic recognition on the resource journal

DESIGN (BD-049.01, BD-042.01, §25.3 and §33.5): an optional `EconomicDraft` list travels
inside the existing authorized resource request. The same fenced journal publication therefore
commits the resource disposition and its classified economic inputs. No independent outbox file or
second publication can acknowledge money without its physical transition. Legacy resource-only
requests retain their canonical encoding and authority payload.

Drafts name recognition purpose, policy, exact classified legs and optional custody/control/title
references. They supply no occurrence, event identity, company, source transition, evidence cut or
supersession pointer. Preparation canonicalizes purpose and leg order. Both request fingerprint and
authorization payload bind the full drafts. The consumer authenticates the policy and classification
premises; this adapter never infers a price, tax, conversion, invoice or cash receipt from stock units.

`AuthorizedReservationState::economic_events` reconstructs canonical `EconomicEvent` records only
from applied original frames. Exact retries, occurrence aliases and refused requests add no events.
Book-effect identity is domain-separated over the Sim world, company, authoritative source transition
and recognition purpose. Distinct partial tickets of one physical business effect remain distinct
recognitions; occurrence, transport order and period are not additional recognition identities.

Only fulfilment and correction accept drafts. A correction retains the complete purpose roster and
policy of its original ticket's current revision. Its new records automatically supersede those current
records, which remain in the journal and event projection. An empty correction cannot erase earlier
economics, and an unknown or stale predecessor cannot redirect another ticket's recognition. The
existing resource correction rules, including the hold after discharge, continue to apply.

Each transition admits at most 32 drafts with at most 128 legs each. A reconstructed outbox retains at
most 4096 events, 32,768 legs and 16 MiB of canonical event bytes, including superseded predecessors.
Existing request and journal bounds also apply. Exceeding those limits refuses with 236/8; malformed
events or inconsistent recognition lineage refuse with 232/8. Imbalance is not a new generic admission
policy: the downstream Sim fold reports its own `balanced` result and `NotBookedInFA` status.

`commit_obligation_checked_reservation_with_economic_check` invokes a caller-supplied check on the
complete prospective event set under the actual cell fence, after new resource/authority admission
and before publication. A runtime can execute its real fold and bounded projection there, so aggregate
basis, arithmetic or serialization failure cannot leave an unprojectable committed state. The callback
is skipped for retries, aliases and refused admission; its failure leaves the committed head unchanged.
It performs no external book posting and supplies no independent verification receipt.

`tests/authorized_reservations.rs` exercises partial tickets, original-occurrence replay, correction
supersession, changed-economics conflicts, omitted purposes, changed policies, budget refusals and a
prospective projection failure through the real filesystem cell. These synthetic producer controls do
not qualify external classification policy or close either bead.

## Scoped current and historical reads

`Cell::read_cut` (BD-009, §13.4) selects a verified journal and its active head
under one reader lock. A named prior head must lie on that committed chain.
Historical queries keep their historical label. A current-purpose query backed
by an older committed head retains that prefix for inspection and returns
FQUARRY-REF-238 (exit 4) from `ReadSnapshot::current_journal`.

The caller supplies a trusted workload roster, witnessed evaluation time and
source observations bound to the full cell/world/cut and exact served head.
For each required support the read reports age since observation and availability
to admission lag in nanoseconds, its coverage and thresholds. Equality at a
deadline is eligible. Missing timing, coverage or limits, inconsistent times,
coverage gaps and exceeded thresholds withhold the current-decision projection.
Reports contain private internal head and support identities. This API supplies
local snapshot consistency; source witness authentication, public projection
and measured workload objectives belong to their respective owners.

`VerifiedJournal::bind_evidence_cut` resolves recorded membership from the verified prefix.
It checks the query world and recorded head, then indexes each frame at its own sequence,
including retry aliases. Its `eligibility` method checks valid time, witnessed availability,
and membership together. A sibling branch at the same sequence cannot supply an observation.
An empty prefix has no recorded head to bind. Exhaustive callers still require a complete
source roster. Source timestamp attestation remains the caller's responsibility.

## Import in parts (BD-059.01)

`import` takes the events of an offline collector (§13.4). The source numbers its events from a start that the
reader's roster fixes, and signs every part (`fquarry.import-part.v1`, Ed25519) together with the last number that it
had given out and the instant up to which it had seen everything. The cell keeps one frame per part that brought
something new. An exact repeat writes nothing. Everything else is folded from those frames, and every fold checks the
signatures again.

- **Gaps.** A number up to the stated last one that the journal does not hold is missing. `resume_at` names the first.
- **Reuse.** The content that came first under a number stands. Another content is recorded, reported in `conflicts`
  (`require_no_conflict`: FQUARRY-REF-306, exit 6) and posts nothing. It stays open until a later event names the
  number in `corrects`.
- **Reads.** `read_imported_cut` is `Cell::read_cut` with the observations of the head that it serves, taken under
  the same lock. A gap or an open conflict gives `CoverageGap`, so the read is no basis for a current decision
  (FQUARRY-REF-238, exit 4). The age runs from the instant up to which the source had seen everything. The lag runs
  from the instant at which the last needed part was available to the one at which the last was admitted. An unknown
  instant stays unknown. A support without a source in the roster has no observation.
- **Checkpoint.** `resume_from` tells each source where to start again, from the head that an outside witness signed.
  What came after that head comes again and posts nothing twice. It checks the signature and the place of the head,
  not whether the witness saw every occurrence.

| Code | Exit | Meaning here |
| --- | ---: | --- |
| FQUARRY-REF-231 | 6 | Source or support is not the roster's, the part is not synthetic, or the witnessed head is not in the journal. |
| FQUARRY-REF-232 | 8 | Wrong schema, key or signature, a number outside the source's own count, or times that run backwards. |
| FQUARRY-REF-235 | 5 | The roster names a support or a source twice, or holds a malformed key. |
| FQUARRY-REF-236 | 8 | More than 512 KiB or 16,384 keys in one part, or a count past 64 bits. |

Limits. The signature shows who numbered the events, not that the source saw everything, or when. A source that
changes its key needs a new name, since old frames are checked with the roster's key. Each import replays the whole
journal, and a cell holds at most 4,096 frames and 16 MiB. No service threshold is set. The tests are
`tests/imports.rs`; `tests/e2e/bd-059.01.sh` runs the read-cut controls of §13.7 through the example `import_case`
and `fquarry ledger show`.

## Fenced authority and resource admission

`authorized_reservation` composes the core authority validator with the existing
resource reducer and durable cell. `prepare_authorized_reservation` binds the
resource command, complete charter/delegation records and actor context into a
versioned semantic request. Physical scope, effective time, permission, payload
digest and new exposure are derived from the resource command. Callers cannot
claim a smaller debit than their reservation. Limit axes must exactly match the
configuration's immutable resource quanta, and the basis must explicitly contain
the `reservation-configuration` digest and evidence cut.

`commit_authorized_reservation` calls a trusted authority resolver under the
cell's exclusive lock. The resolver supplies authenticated current identity,
grants, epochs, holds and scoped read versions for that locked prefix; it must be
side-effect-free and cannot recursively call the cell. Request records are never
treated as that trusted current source. New admission requires the prepared
grant bodies to match the resolved current grants, then jointly checks physical
resources and cumulative exposure of the charter and every ancestor. The domain
uses `CellWriter::commit_scoped`: unrelated journal appends need not stale a
scoped basis, while all resources are refolded at the current head. Existing
`commit` and `commit_guarded` retain their explicit whole-head precondition.

Current receipt access runs before occurrence lookup, payload-conflict reporting,
exact retry or alias handling. `authorized_reservation_status` applies the same
rule under the reader lock. An authorized current reader can recover an old
disposition after a business hold or basis change, without a new debit. A revoked
or expired read grant withholds both presence and content. New effects still
require current action authority, a clear hold and a current scoped basis.
Receipt lookup also checks every record against the immutable configuration;
a mixed-scope prefix is unavailable through this single-scope adapter.
Sharing a company/world/cut does not permit another asset/support view
to distinguish existing occurrences, aliases or conflicts from absent ones.

The first successful reservation binds the business effect to its charter and
ancestor accounts. Later fulfilments, corrections and explicit releases retain
that lineage. Reserve charges commitment exposure once; fulfilment and correction
only move its physical/reserved components; an authorized release credits the
unfulfilled amount to the same original accounts. The 60-st example therefore
keeps exposure at 60 through 20+40-st shipment and correction to 35, then reduces
it to 55 on the explicit 5-st discharge. Sibling desks consume shared ancestor
ceilings even when the physical opening would accommodate both requests.

`replay_authorized_reservations` validates each recorded envelope and reconstructs
resources and exposure from successful originals only. Aliases/refusals cannot
spend or refund exposure. Accepted records repeat historical structural grant,
effective-scope, cap and physical checks; an impossible accepted history fails
verification. Historical replay does not authenticate past signatures, holds,
revocations or source truth. Unwrapped or unrelated records are not silently
skipped. The prior resource-only adapter remains a low-level candidate API.

The resolver's authentication and concurrency contract remains a runtime duty.
This slice does not implement grant issuance/revocation storage, exclusive
suballocations, cross-lineage amendments, reserved-signature nonce consumption,
a general multi-domain journal or a registered action route. Development and
Franchise effects are withheld at this adapter until their durable approval
consumer exists. Authority denials retain core refusal codes; physical/capacity
shortfalls persist the journal's existing `Refused` disposition. Full typed
DecisionReceipts and independent GATE-AUTH-01 qualification remain pending.

`tests/authorized_reservations.rs` exercises the protected path through real
filesystem publication and reopen. The upgraded `reservation_round_trip` example
and `tests/e2e/bd-049.01.sh` cover the partial/correction/discharge arithmetic,
55-st final exposure, held receipt recovery and revoked receipt denial using
explicitly synthetic authenticated-input fixtures. These are producer checks,
not an independent authority, custody or durability receipt.

## Non-creating read entry points

DESIGN (BD-024.02, ADR-SURF-11 and INV-LEDGER-4): `CasStore::open_existing`,
`JournalStore::open_existing` and `Cell::open_existing` inspect already initialized
storage without creating directories, lock files, controls or immutable objects.
They perform no synchronization barrier and never run recovery. Missing or corrupt
state remains a typed error; these readers do not repair it. The cell constructor
checks the supplied context and verifies the active prefix under a shared lock.
Shared locks open their permanent lock file without write access.

These entry points retain the ordinary local custody assumptions. They are
non-creating constructors, not authority tokens or restricted handle types; callers
must still refrain from invoking writer methods on a returned handle. They establish
neither independent completeness nor current source freshness.

The direct regression roster in `tests/read_only_open.rs` checks complete-prefix
reads, namespace and byte preservation, missing initialization, wrong contexts,
corrupt frames, pending recovery and Unix symlink/read-permission boundaries.

## Guarded occurrence recovery

`Cell::open_for_recovery` opens only an initialized, existing namespace and permits a pending
publication marker. It creates no directory, lock, control or immutable object and performs no
repair or sync. It validates the supplied context and required controls; the marker and selected
prefix remain subject to the actual recovery operation. Missing initialization cannot become a new
genesis through this route.

`recover_occurrence_guarded` validates the selected old or candidate prefix, then calls its trusted
current-access/domain guard under the exclusive cell lock, before resyncing immutable objects or
controls and before marker cleanup. The guard can bind retained payload fingerprints through the
verified effect index. A denied guard leaves the pending publication unavailable. After access is
admitted, a different requested occurrence returns FQUARRY-REF-306 (exit 6) without repair.

Recovery never admits or re-executes a business action, appends a frame, changes the head selection or
claims a new writer epoch. An old-head resolution returns proved absence at that head; a candidate-head
resolution returns the original stored disposition. Repeating recovery with no pending marker returns
the same requested occurrence's receipt or absence under current access. Selected-prefix I/O failure
while a marker exists remains FQUARRY-REF-310 (exit 9); an invalid marker is a verification failure and
is preserved. The lower-level `recover` method retains its trusted whole-cell maintenance contract.

Cell tests exercise faults on both sides of head replacement, observe the guard's exclusive lock,
deny access before exposing an occurrence mismatch, reject re-keying and a changed fingerprint, and
prove unchanged heads, writer epochs and one original receipt through repeated recovery. These are
local producer checks; no independent durability or native runtime admission is implied.

## Fault matrix, restore and versioned replay (BD-058)

DESIGN (§13.4, §13.7). `fault::PublicationBoundary` names the 18 write, sync, link, rename and
unlink steps of one commit in their order. `CellWriter::commit_with_fault_hook` takes a
`BoundaryFaultHook` that acts in place of one named step: it returns ENOSPC or an I/O error, or it
halts so that another process can kill the committing one. At a write step half of the bytes are
written first. `commit` runs the same path without a fault. After a fault:

| Fault at | Head | Answer |
| --- | --- | --- |
| a step before `HeadAtomicRename` | old | FQUARRY-REF-235 (exit 5) |
| `HeadAtomicRename` or `FinalDirSync` | old or new, until recovery selects one | FQUARRY-REF-310 (exit 9), and the writer is suspended |
| the removal of the marker or its sync | new | the commit is acknowledged with `cleanup_pending` |

A process that finds the marker on disk refuses to read or write with FQUARRY-REF-310 until
`Cell::open_for_recovery` has resolved it. After every fault a retry of the same request leaves one
effect and one frame. A `ProcessCrash` is a killed process. ENOSPC and I/O errors are injected at the
step, not raised by a full or broken disk. `KernelCrash`, `PowerLoss` and `DiskLoss` stay
`UnwitnessedAtM0`: this crate claims nothing about them before BD-059.

`restore::create_authenticated_backup` signs the committed files of a cell. `restore_clean_host`
checks the signature, the admitted reader builds, the digest of the files and that the backup ends at
the head that the caller got from an independent witness. It then writes the files under
`<target>.restoring`, replays them and renames the folder to the target. A failed signature, digest or
frame count refuses FQUARRY-REF-232, and an unadmitted reader or a gap to the witnessed head
FQUARRY-REF-233 (both exit 8). A storage failure is FQUARRY-REF-235 (exit 5). After a refusal nothing
exists at the target. What was written stays under the staging name, and a later restore to the same
target refuses until an operator has moved it away. The manifest names the cell's current checkpoint
(next section), or `genesis`. A restored cell with another one, or with a checkpoint that differs from
its journal, refuses FQUARRY-REF-232. A backup holds at most 8 MiB, counted in hex.

`replay::interpret` replays one archived event under a named decoder, upcast chain and rule version.
The event's source identity, bytes, times and cut stay as they were, and the output digest binds the
interpretation and the source head. `replay::budget` charges work before it runs. The decoded size and
reference cycles refuse FQUARRY-REF-236 (exit 8); arithmetic, pivots and transitions at one timestamp
refuse FQUARRY-REF-237 (exit 3); an overflow is FQUARRY-REF-104 (exit 3), never 237. A refused
transition group leaves the head and the logical time unchanged.

`tests/gate_ledger_03_m0.rs` checks these within one process. `tests/e2e/bd-058.sh` runs the
registered cases of GATE-LEDGER-03, each commit in a process of its own. Both are producer checks.

## Checkpoints, pinned cuts and collection (BD-059)

DESIGN (§13.4, §13.7, G-DURABILITY-1). `Cell::checkpoint` stores what a replay up to a witnessed head has
given: the disposition of every occurrence, and the list of every frame and body. The caller brings the
signed `WitnessCheckpoint` and the witness's key. `Cell::read_from_checkpoint` then replays only the
records after that head.

- **The journal stays whole.** No frame and no body is ever removed. `Cell::read`, `Cell::open` and every
  writer replay from genesis as before, because reservations, imports and disclosures rebuild their state
  from all records. `CheckpointRead` is a type of its own without `entries()`, so a shortened journal
  cannot reach an admission. A checkpoint therefore saves a reader time and a writer nothing.
- **ROOTS** is a control file beside HEAD. It names the current checkpoint and at most 12 pins. Objects are
  written first and ROOTS last, so an interrupted checkpoint leaves only objects that nothing names. If the
  replacement of ROOTS fails, the outcome is unknown (FQUARRY-REF-310, exit 9); the same call can be repeated.
- **A pin** keeps a cut readable, and the checkpoint that was current when it was set, until `release`.
- **`collect`** removes the objects that neither the journal nor ROOTS names, and staging files of
  interrupted puts. It holds the exclusive lock from the first look to the last removal. Names that this
  store does not write are counted and stay. `collectable` gives the same answer and removes nothing.
- **`audit_checkpoints`** compares every checkpoint that ROOTS names with a replay from genesis.

| Case | Answer |
| --- | --- |
| the head, pin or context is not that of this journal, another interpretation, an older checkpoint | FQUARRY-REF-231 (exit 6) |
| a damaged object, a wrong signature, a checkpoint that differs from its journal | FQUARRY-REF-232 (exit 8) |
| an invalid pin name, an empty journal, a store that also holds exchanges | FQUARRY-REF-235 (exit 5) |
| a 13th pin, or an interpretation that no decoder supports | FQUARRY-REF-236 (exit 8) |
| a commit whose outcome is still open | FQUARRY-REF-310 (exit 9) |

After each of these refusals nothing has been removed.

No claims: the witness signs the head, not the snapshot. A reader from a checkpoint does not look at the
records before it, so damage there shows in the audit and at the next writer. `RetentionTombstone` and the
removal of payloads whose grant has ended do not exist yet. The tests kill no process and cut no power:
`KernelCrash`, `PowerLoss` and `DiskLoss` stay without a witness.

## Obligation checks at the publication fence

`commit_obligation_checked_reservation` extends the authorized reservation path with a resolved
scope/requirement/assessment roster. The trusted resolver supplies both current authority and
obligation evidence under the same cell lock. New transitions require the `reservation-obligations`
digest in both the original action's read set and the current read set. Missing or changed bindings
refuse with 302; missing evidence, unknown assessments or held scope refuse with 305. The evaluator
derives its world, company, asset/support, cut, instant and whole action interval from the actual
reservation configuration and current authority. It never replaces an independent current hold.

All obligation checks precede resource publication. Exact retries and committed transition aliases
recover their existing disposition without reassessing old effects against amended obligations;
current receipt access remains mandatory, including when obligation evidence is unavailable. A later
amendment therefore blocks new fulfilment without duplicating or hiding an already committed effect.
The content binding survives journal replay; historical source/witness authentication still belongs
to the independent evidence consumer. The lower-level `commit_authorized_reservation` API retains its
caller-resolved hold contract. Neither path supplies a registered runtime route or gate qualification.

Filesystem integration tests specify a 60-st reservation followed by 20-st fulfilment, reopening at
80 physical/40 reserved/40 free st while authority exposure stays 60 st, plus unchanged-head refusals,
missing read bindings, held amendments, exact/alias recovery and revoked receipt access.
The existing `reservation_round_trip` example and `tests/e2e/bd-049.01.sh` also exercise the checked
path through reserve, partial fulfilment, correction and discharge. They verify that a later held
assessment and unavailable evidence reject a fresh affordable commitment without publishing a
frame, while authorized receipt recovery preserves the original effect and 55-st final exposure.

## Cancellation before publication (BD-010)

The checkpoint-bearing `CellWriter` and authorized reservation entrypoints run one caller-owned,
non-reentrant checkpoint after admission and immutable staging, before RECOVERY/HEAD publication.
FQUARRY-REF-532 (exit 5) at this boundary leaves the active head and occurrence index unchanged,
installs no recovery marker, and keeps the fenced writer usable. Unreachable immutable candidate
objects may remain. A retry can use the same occurrence and original request.

Exact retries return the stored disposition without the final publication checkpoint. Current
receipt access is still checked first. A fresh-occurrence alias must pass its publication checkpoint
and cannot create a second resource debit or authority exposure.

Once publication is allowed, the synchronous operation owns its barrier and retains its committed
result or FQUARRY-REF-310 (exit 9) uncertain outcome. A later cancellation must not replace that
disposition. This boundary does not make filesystem locks or fsync interruptible, and it supplies
no independent durability admission. The runtime owns native context/deadline observation.

## Release admission against the disclosure history (BD-019.02)

`disclosure::admit` commits one release to a cell only if `G-DATA-CONF` clears it together with every release
the cell already holds (§38.7, ADR-DATA-03). The check runs inside the commit guard, so of two releases that are
harmless alone and give a number away together, one is admitted and the other refuses FQUARRY-REF-252 (exit 7).
Earlier releases that the cell does not hold go into the request's `prior_released_*` fields.

- A refusal commits nothing. A writer that is fenced out claims the cell again, up to 64 times, and then returns
  FQUARRY-REF-231 (exit 6). Exit 9 means an unknown outcome: retry the same release id.
- An exact retry returns the stored release. The same id with other content refuses FQUARRY-REF-306 (exit 6).
- `disclosure::history` refuses FQUARRY-REF-232 (exit 8) if an entry is not a release record.

No claim: a cell serves a Sim world, so this admits modelled releases. A Reality release also needs the named
human review of §38.7, and no route supplies it. `fquarry data export` stages that review and releases nothing.

## The owner's signature on a licence disposition (BD-019.01)

`rider_review` checks the Ed25519 `review_signature` of an `FMT-RIDER-1` disposition against the owner's trusted
review identity (§38.4, INV-LIC-1). `xtask check-rider` and `fquarry policy rider-status` both call it.

- `owner_review_identity` reads `registries/rider_trust.json`: `null` means that no identity is trusted yet, and a
  test key refuses FQUARRY-REF-269 (exit 7).
- `verify_disposition_signature_for_mode` returns a `ReviewSignatureCheck`. Only `Verified` can admit a workflow, and
  the core's admission rule still compares the actual workflow, actors, access and validity.

No claim: a verified signature shows who signed which bytes. It is no licensor permission (OPEN-LIC-1).

## Immutable witness export (BD-009)

DESIGN (INV-LEDGER-3/4): `witness::JournalReplayBundle::from_verified` exports an already verified
selected Sim prefix without reading or writing a store. It reconstructs the original FQRY v1 frames
and canonical effect payloads, then checks their original digests and lengths before exporting their
lowercase hexadecimal bytes. Genesis is an explicit null terminal. The maximum export is 4 MiB and
4,096 frames. `ReplayBinding` keeps build, interpretation, determinism class, target and mandatory
synthetic provenance attached to the complete byte bundle. These fields describe the caller's
admitted binding; the exporter does not discover or independently authenticate a build.

`WitnessRoster` describes independently captured occurrence/fingerprint expectations, including
refusals and fresh-occurrence aliases. There is deliberately no method deriving that roster from
the reported journal: a reporter's own roster cannot detect pre-capture omission.
`WitnessCheckpoint::signing_preimage` binds schema, purpose, producer, independent witness/key,
bundle digest, roster digest, exact terminal and optional independent intake upper bound under
`fquarry.ledger.witness-checkpoint.sig.v1`. The producer owns no signing key or success verdict here.

The existing `fquarry-verify` crate independently decodes these durable bytes with its own mirrored
types and checks them against separately provisioned expectations and witness trust. It never links
this producer's checker. Release of an export remains subject to the caller's access scope: these
bytes expose the journal's private semantic inputs. Export itself adds no authority, source coverage,
Reality evidence, independent gate Pass or claim of resource-arithmetic verification.

Local controls in `tests/witnessed_replay.rs` cover original-byte preservation, real CAS reopen,
alias identity without another effect, explicit genesis, synthetic provenance and signature-preimage
bindings. They leave BD-009's full witness/first-vintage battery and two-principal gate open.

## Forecast tape replay and exact scoring (BD-020)

DESIGN (INV-FCST-4, ADR-LEDGER-01): a permanent per-store `LOCK` file serializes initial
import, resolution, claim-family registration and inferential spending using the operating system's
exclusive file lock. The lock inode is never replaced during publication. Opening a store holds a
shared lock across head, journal and CAS verification, so readers observe one completed publication.
Existing stores establish this additive lock file without changing their canonical head, journal or
CAS encoding; this first open requires permission to create the lock file in the store directory.

Every mutation replays and verifies the latest committed head while holding the exclusive lock,
then validates the request against that state. Independently opened or cloned handles can therefore
resolve different opportunities and retain cumulative claim-family spend. A handle also requires
the latest journal to contain its previously verified head as an unchanged prefix; rollback or a
replaced history is refused with FQUARRY-REF-222 (exit 8). The `state()` and `head()` accessors expose
the handle's last verified snapshot, refreshed by its next mutation or by reopening the store.

An already closed opportunity refuses with 222; duplicate family registration and a changed
payload under a committed spend request refuse with 221 (exit 6). An exact spend retry returns the
committed admission without another frame; a new request must use the next committed index.
Initial import rechecks for an existing genesis under the same lock, so simultaneous identical
imports verify one committed genesis. Invalid new tapes create no store files. A CAS, staged head
or other partial initialization without a committed journal/head pair is retained and refused,
as is a damaged or inconsistent journal on mutation. This path never truncates, repairs or silently
reimports such state. These local serialization controls do not qualify a storage durability
profile or provide interrupted-publication recovery.

The forecast tests exercise stale and simultaneous independent handles, competing initial imports,
duplicate resolution, cumulative family registration and spend, retry/conflict behavior, corrupt
tails, rolled-back and rehashed replacement histories, and retained partial initialization. Legacy
store reopening preserves committed bytes; Unix controls also cover read-only existing lock files
and refusal of symlink locks. These controls are not a durability qualification or gate `Pass`.

DESIGN (ADR-FCST-01/02/03, INV-FCST-1): reopening a forecast tape checks recorded registrations
against their retained commitment, distribution, baseline, input and witness bytes. Registration
identity, target, model, segment, units, baseline and time bounds must reproduce those bytes and
the frozen roster. Duplicate or foreign registrations/dispositions and synthetic records claiming
original capture are refused. Historical replay retains the roster's pinned lane-registry digest.

A segment holds forecasts of one lead class, because a nowcast may use what is known within the period and a strict
forecast may not (ADR-FCST-01). Import, later registration and replay refuse the second class with FQUARRY-REF-222
(exit 8), and nothing is written.

For each resolved receipt, replay reloads the committed predictions and archived actual outcome,
recomputes both exact losses and checks the recorded values, target vintage and closure.
Unresolved or retrospective receipts carry no scores. Recomputing journal hashes cannot make altered
registration metadata or loss fields consistent with their retained source bytes.

DESIGN (ADR-FCST-02, ADR-DATA-07): nothing closes a row without a publication witness. The signed
`PublicationWitnessRecord` names the opportunity, source cell, edition, artifact digest, disclosure lower
bound and whether the artifact holds the first print. `resolve_against_snapshot` compares each of them with
the submitted snapshot and refuses FQUARRY-REF-222 (exit 8) on any difference, which leaves the row open. So a
witness for one row cannot resolve another, and nobody but the witness can report a missing first print.

DESIGN (ADR-FCST-02, ADR-DATA-07): `OUTCOME_CLAIMS` names the frozen rows whose outcome is a typed claim of
`fquarry-core` (BD-019.07): the BLS index WPU1321 and the USGS tons of crushed stone and of construction sand and
gravel. Their artifact is one entry of the `claims` that `fquarry claim show` prints, so the outcome carries the
digests of the captured file, its receipt and its terms. A bare number is refused for them, because nobody could
trace it. The claim must have the row's measure, place, period, unit and scale. Tons are divided back into the
thousands that the page prints, and a remainder refuses. A capture that is invented, that came before the period was
over or that already holds later periods refuses too, since its figure need not be the first print. Each of these is
FQUARRY-REF-222 (exit 8), and replay applies the same check (`decode_archived_outcome`). Rows without an entry, now
the issuer's shipments and MSHA's quarterly hours, still take `{"actual_value_scaled":"<i128>"}`. The claim does not
prove when the publisher first printed the figure. That stays with the publication witness.

DESIGN (ADR-FCST-03, plan §11.4): supported frozen rules are `mae_exact_scaled`,
`brier_exact_ratio` and `crps_discrete_exact_scaled`. MAE reads
`{"median_scaled":"<i128>"}` and records absolute errors. Brier requires strict committed
distribution and baseline objects of the form
`{"probability":{"num":"9","den":"10"}}`, with canonical reduced exact ratios in `[0,1]`.
An archived Brier outcome must explicitly encode `{"actual_value_scaled":"0"}` or `"1"` for
the frozen binary event. The scorer never invents a threshold over a continuous publisher value,
changes the registered resolver or substitutes a later publication vintage.

`BrierScore` retains both probabilities, the binary outcome, both exact squared losses and signed
baseline-minus-forecast improvement. It reuses checked core ratio subtraction and multiplication,
including reduction before narrowing intermediate results. Invalid probabilities, nonbinary outcomes
and unrepresentable exact arithmetic refuse before a resolution artifact or receipt is written.
The result appears only in optional `ResolutionReceipt.brier_score`; Brier receipts leave all five
legacy point-score fields null. On MAE and unscored receipts this new field is omitted entirely,
preserving their existing canonical wire bytes and hash chains. Replay rejects mixed score fields,
altered probabilities, outcome or losses even when the journal has been rehashed.

The discrete CRPS rule requires both pinned streams to contain exactly an `atoms` array,
whose entries have `value_scaled` (a canonical i128 decimal string) and `weight` (a canonical
reduced exact ratio). There must be 1–1024 raw atoms, every weight must lie in `(0,1]`, and
the exact sum must be one. The decoder and public scorer enforce these constraints without
renormalizing. Sorting by support value and then canonical weight deterministically coalesces
equal support values in memory; original distribution and baseline bytes remain pinned unchanged.
Unknown fields, positional-array object forms, numeric rather than string values, noncanonical
ratios and invalid total mass are refused before import writes. The Day-1 writer already retains
and verifies both streams as opaque bytes, so this representation follows the existing capture path.

`score_crps_exact` computes `E|X-y| - E|X-X'|/2` by integrating nonnegative squared CDF errors
over sorted support gaps. This takes O(n log n) time and O(n) space, including validation and
sorting. Unsigned i128 endpoint distances are cross-cancelled against both probability-denominator
factors before narrowing, avoiding needless overflow from a denominator square or a wide support
gap. Cumulative weights, gap terms, partial loss sums and the final improvement must still fit
the existing i128/u128 exact-ratio representation; otherwise scoring refuses without writing an
outcome artifact or receipt. The method does not round, approximate or silently switch rules.

`CrpsScore` records the exact archived scalar outcome, forecast and baseline losses, and signed
baseline-minus-forecast improvement, all in the frozen scaled target unit. A one-atom distribution
has the MAE loss when that loss fits the ratio representation. This capability represents finite
weighted discrete distributions; other continuous densities, parametric models, quantile grids or
unit normalizers require their own explicitly frozen representation. No parameters or weights are
estimated from the realized outcome.

CRPS results appear only in optional `ResolutionReceipt.crps_score`; all five legacy point fields
are null and `brier_score` is absent. MAE, Brier and unscored receipts omit `crps_score`, retaining
their previous canonical bytes. Replay recomputes CRPS from both retained streams and the archived
outcome, under the original unit, baseline, evidence cut and vintage bindings. Missing, forged or
mixed score-family fields are refused even after journal hashes have been recomputed.

`ForecastTapeStore::discrete_calibration` reconstructs paired descriptive calibration for
resolved finite-discrete CRPS registrations from pinned CAS distributions and replay-verified
outcome receipts. It writes no frame and changes no durable receipt encoding. Schema
`fquarry.discrete_calibration.v1` fixes central levels 50%, 80% and 95%: `Q(p) = min{x: F(x) >= p}`
chooses endpoints at `(1-level)/2` and `(1+level)/2`, and coverage includes both endpoints.
Duplicate atoms coalesce and all cumulative probability comparisons remain exact.

The interval score is width plus `2/(1-level)` times distance outside the interval, giving
exact integer penalties 4, 10 and 40. Widths and scores use unsigned 128-bit values, preserving
the entire signed-128 support span; checked arithmetic overflow refuses with REF-222/8.
The discrete PIT diagnostic reports `[F(y-), F(y)]`, without randomization or an assertion
of continuous uniformity. Pending, unresolved and non-CRPS representations have no interval
diagnostic. Descriptive calibration confers no effective-information, qualification or
operating-skill claim.

`ForecastTapeStore::committed_summary` says what a finite-discrete CRPS registration committed to,
with or without an outcome: the number of distinct values, the lowest, the median, the highest and
the central 50%, 80% and 95% ranges of the forecast and of its frozen baseline. Both are read again
from their pinned CAS streams, and the values are exact integers in the row's scaled unit. The same
`Q(p)` applies: the median is `Q(1/2)`, and where the cumulative probability reaches a level exactly,
the lower value is taken, never a mean of two. A row without a registration, or under another scoring
rule, has no summary. A summary is the forecast as it was committed, with no claim that it is good.

Other rule names can still be captured and imported under the existing point-stream representation;
an eligible resolution with an unsupported rule is withheld with FQUARRY-REF-223 (exit 4) before
appending a receipt. No score is substituted for an unspecified `crps` or `brier` rule or another
declared rule. Scored historical receipts under unsupported rules are also withheld on replay. Scoring support
does not admit a calibration, inferential promotion or operating-skill claim.

These are structural and arithmetic checks. A local hash chain does not authenticate an external
witness trust root, independently establish chronology or prove complete opportunity capture. Fresh
intake-witness verification still requires the original tape and independently provisioned trust;
publication-witness reauthentication requires evidence beyond the stored receipt and artifact alone.
The focused controls in `tests/forecast_registry_unit_and_props.rs` include rehashed semantic
mutations, unsupported-rule withholding, legacy MAE byte preservation, probability and arithmetic
refusals, and independent Brier known answers: `.90` versus `.50` yields `−.56` at outcome `0` and
`+.24` at outcome `1`; `.60` versus the frozen `.80` yields `−.12` at outcome `1`. Property cases
compare hundredth-grid probabilities with independently calculated integer-squared losses. These
controls also cover discrete CRPS hand answers, point masses, unsigned endpoint extremes and
denominator cancellation, the raw support bound, invalid mass/shape refusals, frozen baseline and
vintage checks, pre-publication arithmetic refusal and rehashed receipt mutations. CRPS property
cases use an independent integer-mass pairwise formula and check translation, positive unit scaling
and permutation invariance. These controls do not issue a milestone gate `Pass`.

### Continuing witnessed forecast registration

DESIGN (BD-020, ADR-FCST-01/02, INV-FCST-1/2): `register_witnessed_entry` admits a
complete, independently witnessed commitment for an unfilled opportunity in the already
frozen roster. It reuses the original import checks for all pinned streams, the external
witness signature, author/roster separation, frozen lane/unit/vintage/resolver/baseline,
input availability and both intake cutoffs before writing any candidate object. Existing
forecasts and evidenced dispositions cannot be replaced; roster expansion is not provided.

The witness signature shows who accepted a commitment, not when it existed. Under a live trust root
the import and every later registration therefore recompute the upper time bound, offline, from the
stored `TimeEvidence` bytes: the signed manifest holds the commitment, the proof leads from that
manifest to a Bitcoin block, and later block headers give the time (`fquarry_wire::time_anchor`). Missing
evidence, a proof of another manifest, a manifest that another key signed, or a stated bound that
differs from the recomputed one refuses FQUARRY-REF-308 (exit 8) before anything is written. The rule
for proofs is `ANCHOR_POLICY`; a trust configuration file cannot name another one.

The new `ForecastRegistered` event retains the five original streams and the time evidence in CAS and binds
`registration.inputs` to `cut.bd020.registration.<previous-journal-head>`. Replay checks
that cut against the preceding frame and verifies the retained commitment, witness and
stream bindings before exposing the registration. Scoring uses each registration's own
CAS input cut, so later admissions remain resolvable after reopening. The permanent store
lock serializes these admissions with resolutions and inferential spending.

An exact retry verifies the supplied signature and time evidence and compares all six byte streams
with the retained originals. It returns the existing registration without a new frame, including
after resolution. Different commitments or witness bytes for an occupied opportunity
refuse FQUARRY-REF-221 (exit 6). Unwitnessed, substituted or late streams refuse 308/8;
off-roster or inconsistent recorded admissions refuse 222/8.

Reimport still compares the original Day-1 tape against its immutable genesis commitment
set. It also re-verifies all retained intake witnesses and their time evidence, including later
admissions, against the supplied external trust root. New registrations never rewrite the original source tape,
erase omissions or supply a missing original capture. The bundle reader accepts fixed files
`commitment.json`, `distribution.bin`, `baseline.bin`, `as_of_inputs.bin`, `witness.json` and
`witness.time.json`, each a regular non-symlink file bounded to 2 MiB; trust configuration is supplied separately.

Focused synthetic controls cover append/reopen/score with independently calculated 50/200
absolute losses, concurrent admissions, unchanged Day-1 reimport, exact retry after resolution,
late/unsigned/substituted inputs, closed dispositions, rehashed metadata and altered external
verification keys. These controls do not establish live-source chronology or gate admission.

## Guarded stored-cut resolution

DESIGN (BD-009 / BD-024.02): `Cell::read_cut_guarded` runs a caller-owned read access
check and resolves its requested cut from the verified active journal under the same
shared lock. The lock remains held through historical-prefix verification and read-evidence
assessment. A selected head must belong to that committed chain; prepared forks cannot
become history. The callback is read-only and cannot reenter the cell. This API creates
no writer epoch, publication, recovery or source witness.
