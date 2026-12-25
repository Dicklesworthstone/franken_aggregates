# CONTRACT — `fquarry-runtime`

Candidate M0 runtime code for BD-010 / WP-04. Independent INT-AS-001, native target admission,
GATE-SUB-STABLE-01 and GATE-STACK-USE-01 remain Pending. This crate does not issue a verifier's
`Pass` or claim the full plan §0.4 definition of Implemented.

## Ownership and dependencies

- Sole owner of production `asupersync::Cx` use in the main closure (ADR-RT-01, INV-RT-1).
- `asupersync = "=0.7.0"`, defaults disabled, `slim-runtime-profile` and `process` only.
- Core owns authority, units, evidence and time; ledger owns canonical preparation, fencing,
  root-last publication and retry identity. The runtime does not replace their admission rules.
- This candidate adds existing local core/ledger/wire packages and the workspace's already
  resolved serde, serde_json, blake3 and (on Unix) nix dependencies. No new external version is selected.

## Synthetic scenario provisioning

`intake::provision_synthetic(root, bytes)` accepts a strict `fquarry.synthetic-scenario.v1`
document. It names `synthetic: true`, a full core Sim world, company, evidence cut, resource
scope and half-open validity interval, fixed evaluation instant, resource definitions, exact
opening balances, exact authority ceilings, modeled permit coverage/enforcement and modeled
mandate revocation.

The root must be an absolute local path without parent traversal. Provisioning requires a
new directory and never overwrites or widens an existing root. On Unix the new root is mode
0700 and its scenario control is mode 0600. The cell is initialized under `root/cell`; the
canonical `SCENARIO.json` control is installed with create-new semantics, synced, and followed
by directory and parent syncs. An interrupted initialization may leave an incomplete directory;
neither provisioning nor intake silently resets it. Setup commits no business effect.

The scenario digest covers the full typed canonical scenario with a versioned BLAKE3 domain.
The receipt exposes that digest, the resource configuration digest, full world, evaluation
instant, modeled mandate and modeled principal. Requests cannot submit openings, grants,
current hold state, authority ceilings or arbitrary authority snapshots.

Provisioning also derives an optional synthetic `next_request` from the actual resource definitions,
world, digest and evaluation instant. Every axis is explicit, including zero-capacity axes. The
documented stock, loading-minute and headroom quanta propose at most 60/45/8; other definitions
propose at most one quantum. Each proposal is bounded by both its supplied opening and authority
ceiling. This is a resource example, not a feasible dispatch recommendation or a measured quantity.
The runtime does not alter submitted requests to make them fit.

If every axis lacks positive capacity, the mandate is revoked, or the existing obligation evaluator
withholds admission, `next_request` is absent with `next_request_unavailable_reason`. Initialization
still succeeds without a business effect. The CLI renders these two fields alongside the serialized
provisioning receipt, whose schema and fields remain unchanged. The proposal receives all ordinary
admission and retry checks when the user submits it.

**Trust boundary:** this is an isolated, owner-provisioned synthetic simulation. The owner must
keep the root and its ancestors under trusted OS custody. Hashes bind content and detect
mismatch; they do not authenticate a human, a tenant, a real permit, an external source or
independent chronology. Synthetic witness and reviewer IDs are scenario premises. The fixed
synthetic owner role is not a network authentication mechanism.

## Intake request and publication

`intake::decode_request` accepts bounded strict JSON with schema `fquarry.intake.v1`:

- `synthetic: true` and full core `WorldRef::Sim`;
- `scenario_digest`, matching the provisioned root;
- `identity`: occurrence, business effect, transition, phase and predecessor;
- `at`, matching the scenario's fixed evaluation instant;
- `operation`: Reserve, Fulfil, Correct or Release, using the ledger's typed resource contract.

Every resource axis is explicit. Quantities and timestamps use canonical decimal strings.
Unknown fields, duplicate keys, invalid IDs and over-budget input are rejected. The common
input budget is 512 KiB, nesting depth 32 and 8,192 keys. The resource and journal reducers
apply their additional bounded limits.

`execute` constructs a native current-thread runtime, obtains its live context, spawns a
region-owned child and joins it. The child prepares the existing authorized reservation
encoding and enters `commit_obligation_checked_reservation_with_checkpoint`. The current
scenario is reloaded and digest-compared under the cell fence; grant and obligation admission
uses that owned state and the freshly verified prefix.

Exact retries return the stored disposition without a second frame or resource debit.
A fresh occurrence alias of a successful transition adds a durable alias but no business
effect. Changed bytes under an existing occurrence conflict. A feasible reserve, fulfil,
correction or release uses the ledger's exact coupled resource arithmetic. Resource or
authority-ceiling exhaustion produces a durable Refused disposition, consumes its occurrence,
and does not consume resources or reserve its business transition against a later valid attempt.

`RuntimeOutput` retains the full world, synthetic flag, mandate, principal, occurrence and
stored disposition. Its data binds the current verified head and resource balances to their
units and quanta. `new_effect` distinguishes original effects from retries; `appended_frames`
is an exact decimal count of this request's original/alias frame.

`effect_state` projects that receipt's business effect at the same verified head as the balances:
the originating `reservation_transition`, `reserved_at`, remaining and released resource maps,
and tickets keyed by their original fulfilment transition. Each ticket retains its current
`revision`, modeled revision `at`, and replacement `amounts`. Quantities use the configured
integer quanta. Completed reservations remain visible. An old or refused receipt keeps its own
disposition while its effect's projection reflects later admitted transitions at the reported
head; it is not a historical snapshot at that receipt. An absent occurrence or an effect with
no admitted reservation has `effect_state: null`. This read grants no new permission or effect.

## Cancellation, deadlines and acknowledgement loss

`ExecutionControl` supplies a shared cancellation token and host timeout; `execute` uses
a 30-second default. Checkpoints run after bounded scenario/request resolution before writer
admission, and after immutable preparation immediately before the publication barrier. Cancellation and deadline
checks use the live Cx. A proved pre-publication abort returns FQUARRY-REF-532, exit 5; immutable
candidate objects may remain, but the committed head is unchanged.

A cancelled retry first resolves its original request under current receipt authority. A stored
result wins over cancellation, changed bytes remain a conflict, and a clean abort requires verified
absence. An unresolved publication stays unknown instead of being reported as cancelled.

`execute_and_deliver_with_control` preserves that same host budget across the response boundary.
The CLI's `--withhold-ack` path uses the selected `--timeout-ms`; it cannot replace a zero deadline
with the default budget. Proven pre-publication failure invokes no delivery callback. A recorded
retry remains deliverable after its deadline, and a failed delivery still returns 310/9 without
another resource debit.

Deadlines are cooperative. Synchronous filesystem reads, syncs or lock acquisition cannot be
preempted by this candidate; a blocked OS operation may outlive the timeout. No host deadline
advances modeled time or moves observations to an earlier evidence cut.

There is no abort checkpoint after possible publication. A lost task result or failed response
projection after publication preserves FQUARRY-REF-310, exit 9. `execute_and_deliver` invokes an
actual response callback after obtaining the durable result; a failed callback also returns
310/9. Recovery uses the original occurrence and cell, never a fresh posting identity.

## Status read

`status(root, occurrence)` opens an existing scenario and cell, resolves modeled receipt
authority under the reader lock, and replays authorized resources before disclosing whether
the occurrence exists. It reports the original disposition and a balance snapshot bound to the
same head. `AbsentAtHead` is scoped to that complete verified prefix.

Status creates no directories, claims no writer and performs no recovery or repair. A pending
publication stays unknown until explicit recovery completes. A revoked modeled mandate cannot
inspect either present or absent occurrences. A modeled obligation hold can block a new action
while permitting an otherwise authorized read of its recorded result.

## Explicit recovery

`recover(root, occurrence)` runs as a separate owner operation through a live native Cx child;
`recover_with_control` accepts the same cooperative host budget and cancellation token as intake.
It uses the ledger's non-creating recovery opener, so a missing cell or interrupted initialization
cannot be reset to genesis. Under the exclusive recovery lock it reloads the owner scenario,
requires the same digest, validates current receipt authority and scoped resource replay, and
checks the host budget before any object/control resync or marker cleanup. The default is 30 seconds.
Cancellation or an expired budget with a pending marker preserves that marker and returns 310/9,
even when the selected endpoint is the old head; only completed recovery can establish its durable absence.

A pending publication must name the supplied original occurrence. Its selected journal verifies
the recorded payload fingerprint and identity; no replacement request or new effect key is accepted.
Recovery never re-executes admission, appends a frame, changes the selected head, or claims a new
writer epoch. OldHead resolves to absence at the durable prior head; CandidateHead returns the
original stored receipt, including a refused record or alias. Repeating recovery after cleanup
returns NoPending with the same occurrence's current receipt or verified absence.

The output uses `append_kind: Recovery`, `appended_frames: "0"` and `new_effect: false`, and adds
`recovery.selection` and `recovery.cleanup_pending`. It projects the exact prefix observed under
the recovery lock, after the ledger establishes its barriers. A cleanup failure can retain a
marker and withhold ordinary reads while the selected result is known. Failure to establish those
barriers preserves an unknown outcome; response construction failure after successful recovery
also returns 310/9. No host deadline changes the modeled instant or evidence cut.

## Cell overview (BD-024.03 / BD-010)

`intake::overview(root)` discovers the current scoped state without requiring a previously known
occurrence. It checks the owner-provisioned scenario's current `ReadReceipt` authority before opening
cell controls, rechecks it under the reader lock, and checks it again before returning a projection.
A private read subject satisfies the existing receipt-query type; it creates no occurrence and is
never represented as a recorded receipt. Revoked or unavailable receipt scope returns opaque 307/7
before any head, pending marker, resource count or receipt identity is disclosed.

For a complete verified prefix, the overview returns the actual committed head, exact physical,
reserved and free balances, and the current mandate's ceiling, consumed exposure and remaining
exposure on each configured unit/quantum. Fulfilment retains the originating commitment's exposure;
releasing unused quantities credits only that remainder. It discovers distinct admitted effects,
counts every recorded occurrence including aliases and refusals, and lists outstanding reservations
under their original receipt identities. The list is bounded to 32 rows with explicit full and omitted
counts, in stable effect-key order. Completed effects stay in the admitted-effect count but are absent
from the outstanding list. If none remain, the latest recorded occurrence is the next receipt to inspect.

Modeled obligation hold and issue projections use the existing obligation evaluator at the scenario's
fixed cut and time. A hold withholds new admission while existing receipts remain readable. These
owner-provisioned premises are synthetic and do not establish real permits, current external data or
independent verification.

A pending publication or fence recovery returns `RecoveryRequired` with no claimed head, balances or
counts. A bounded regular-file read may identify the original pending occurrence; it is explicitly
`ControlMarkerRequiresRecoveryValidation`, not proof of a committed effect. If that identity is absent
or malformed, no replacement is invented. The receiving recovery route still validates the marker and
selected journal. Overview never creates files, claims a writer, appends, resyncs, repairs or recovers.
The focused `cell_overview_*` controls cover live reservation/alias/fulfilment/release arithmetic,
held and revoked scope, both pending publication endpoints, and bounded discovery without denominator loss.

## Refusals

| Code | Exit | Boundary |
|---|---:|---|
| FQUARRY-REF-301 | 7 | Non-Sim, foreign-world or non-synthetic effect request |
| FQUARRY-REF-302 | 6 | Changed scenario/time basis or attempted reinitialization |
| FQUARRY-REF-303/307 | 7 | Modeled authority or receipt scope unavailable |
| FQUARRY-REF-304 | 6 | Stored resource/authority-ceiling refusal, rendered by the intake caller |
| FQUARRY-REF-305 | 7 | Modeled obligation evidence does not admit release |
| FQUARRY-REF-306 | 6 | Conflicting request bytes or recovery under a different pending occurrence |
| FQUARRY-REF-310 | 9 | Durable outcome/acknowledgement unknown; query original occurrence |
| FQUARRY-REF-232/491 | 8 | Corrupt storage/control or invalid strict input encoding |
| FQUARRY-REF-235 | 5 | Foundation I/O without established commit ambiguity |
| FQUARRY-REF-530 | 8 | Live runtime context unavailable |
| FQUARRY-REF-532 | 5 | Runtime start failure or proved pre-publication cancellation |
| FQUARRY-REF-492 | 2 | Invalid root argument |

Core, ledger and wire retain their other typed refusal mappings.

## Known answers and remaining qualification

The published example starts with 100 dry short tons, 80 loading minutes and 12 cubic metres
of headroom. Reserving 60/45/8 leaves free balances 40/35/4 without changing physical balances.
Fulfilling 20/15/3 and then 40/30/5 leaves physical balances 40/35/4 and zero reservation.
Correcting the second ticket to 35/28/4 restores physical balances 45/37/5 and reservation
5/2/1. Releasing that unused remainder leaves free balances 45/37/5.

The focused native test surface covers these hand-derived quantities, real response loss,
reopen, exact/alias retry, conflicts, stored capacity refusal, hold/revocation, deadline,
final-barrier cancellation, input binding, control tampering and new-root-only provisioning.
Recovery controls reconstitute old/candidate publication endpoints from actual admitted records,
then assert original and alias receipt recovery, unchanged writer epochs, no second debit,
same-occurrence retry after proved absence, and refusal of re-keying or forged markers. The ledger's
separate fault tests exercise interruption at the actual head-replacement boundaries. These local
controls are not power-loss experiments or independent storage qualification.
Zero-timeout and already-cancelled recovery controls cover both endpoints without modifying the
pending controls. Effect-state checks follow partial fulfilment, correction and release, then query
old, refused and alias receipts to retain their original disposition alongside current resource state.

## Subprocess supervision, worker budgets, and LabRuntime protocol (BD-011 / INT-AS-001)

`quarantine::run_quarantine_worker` connects the registered `data.quarantine` route to
the isolated ingest executable using the same `WorkerRegion` and owned runtime. It
permits only the selected input path, clears ambient environment, limits stdout to
64 KiB and stderr to 4 KiB, and enforces the caller's 0..30000 ms deadline with a 150 ms
kill grace. CPU and file-size limits derive from its fixed logical budget. These are
process limits; the witness continues to disclose the existing advisory filesystem
confinement posture rather than claiming a kernel filesystem sandbox.

After verified process-group reaping, both a zero exit and a normal nonzero domain
refusal can supply a complete `fquarry.quarantine-worker.v1` reply. The observed exit
must match the typed reply and the request's input, registry, source, dialect and PII
identities must match. Cancellation, signals, deadline or output-budget interruptions
return REF-532/5 without accepting a partial report. A missing optional worker returns
REF-531/4. This read-only bridge creates no ledger mutation or source admission receipt.

An optional explicit workbook selection is encoded as bounded canonical JSON in one
`--workbook-table-json` scalar argument, without granting another file path. The complete
selection participates in dispatch/reply identity, alongside input and registry digests.
The returned workbook witness and selected row count are checked by the leaf wire decoder
only after process reaping. Sheet parsing, number interpretation and privacy checks remain
inside ingest; main gains no XML, workbook or ingest dependency.

`supervise` owns bounded OS worker execution using only the pinned `asupersync::process::Command`:
- `WorkerBudget` binds host deadline, kill grace, bounded stdout/stderr ceilings, environment key allowlist,
  permitted file paths, optional-worker flag, and pure logical `ComputeBudget` from the verb row (§34.4, §35.4).
- `WorkerRegion` enforces:
  - cleared ambient environment (`env_clear`) plus allowlisted keys and region variables;
  - pre-spawn path confinement refusing disallowed `working_dir`, parent traversal (`..`), symlink escapes, and
    disallowed `argv` paths (including non-cooperating binaries such as `/bin/cat <forbidden>`) with
    `FQUARRY-REF-301` (exit 7);
  - a failed spawn with `FQUARRY-REF-532` (exit 5) for a program that is no executable file, which the confining
    launcher would otherwise report as a worker's own exit 126;
  - OS kernel `RLIMIT_CPU` and `RLIMIT_FSIZE` derived from `compute_budget` and effective deadline
    (`/usr/bin/prlimit` on Linux, POSIX `ulimit` + `env -u` fallback on other Unix). On Linux a worker gets the
    supervisor's own hard limits where those are tighter, and the witness records the limits that apply. On other
    Unix the launcher cannot start a worker then, unless it is privileged;
  - honest `ConfinementPosture` disclosure in every `ProcessWitness` stating that kernel filesystem-syscall
    sandboxing (`Landlock`/`Seatbelt`) is advisory/not active in M0 (`advisory_no_kernel_fs_sandbox`);
  - effective wall deadline `min(Duration::from_millis(budget.timeout_ms), control.timeout())`;
  - continuous nonblocking stdout/stderr pipe draining during wait and a hard post-exit drain deadline, failing
    closed with `InterruptionTrigger::OutputBudgetExceeded` (`FQUARRY-REF-532`, exit 5) on overflow rather than
    silently truncating or deadlocking on pipe buffers;
  - real scoped reservations in `SupervisionReservationRegistry` whose release requires `ConfirmedReapProof`
    strictly AFTER whole-process-group reaping (`SIGKILL` to `-pgid` after leader exit or grace expiry,
    verifying BOTH leader PID absence and `killpg(-pgid, 0) == ESRCH`, `reap_seq < reservation_release_seq`);
  - truthful `SignalSent` recording ONLY when the underlying `killpg` syscall returns `Ok(())` (never on `ESRCH`).
- `classify_interruption` distinguishes optional worker unavailability (`FQUARRY-REF-531`, exit 4),
  proven pre-commit abort with durable absence (`FQUARRY-REF-532`, exit 5; fresh preparation allowed),
  and post-publication unknown with missing witness (`FQUARRY-REF-310`, exit 9; ONLY `fquarry action status
  --occurrence <original pending id>` resolved from `cell/RECOVERY` as next action; fresh occurrences held in
  recovery).
- `verify_supervision_witness` detects release-before-reap, unconfirmed `pgid_gone`, mismatched reservation IDs,
  planted post-publication abort classifiers, and forged PIDs (`FQUARRY-REF-530`, exit 8).
- `lab_harness` executes the intake + supervision state machine inside four concurrent `LabRuntime` async tasks
  at equal priority (`0`) with `asupersync::runtime::yield_now().await` at step boundaries and live `Cx`
  `ObligationKind::Lease` / `ObligationKind::Ack` tokens. A task that waits for another one blocks until its
  condition holds, so every program has a finite number of schedules and a deadlock shows as a stalled run.
  `check_lab_trace` is the one check of a finished schedule. The seed protocol
  (`asupersync::lab::oracle::determinism::assert_deterministic_for_seeds`, `0..1000`, 1,000/1,000 replay pairs)
  applies it to all nine adverse schedule points and counts the distinct orders of each. Its one-sided 95%
  zero-miss bound `≈ 0.2991%` is a bound over random seeds; it does not say how many possible orders ran.
  `LabFaultInjection::PlantedDoubleCommit`, `PlantedRootFirst` and `PlantedReleaseBeforeReap` are negative
  controls.
- `lab_search` (BD-010.01) runs the schedules of one point's program one by one with the pinned
  `ExactScheduleExplorer` and the same check, under limits that are registered first (`REGISTERED`: 200,000
  runs per point) and whose digest is in every result. `Coverage::Exhausted` means that every schedule of that
  program under one virtual worker, without injected faults, was run; it says nothing about several workers or
  real threads. Every other end is `Coverage::Bounded` with its counts, never a share of the possible schedules.
  A schedule that fails is saved as bytes, and `replay_schedule` replays it in another process. A zero limit is
  refused before any run. `ScheduleSearchReport::check` refuses a report that lacks one of the nine points.
  `tests/e2e/bd-010.01.sh` runs the registered search and records each step with `xtask e2e-log run`.
- `tests/e2e/bd-010.sh` runs one commit, one lost acknowledgement with its recovery, and the refusals of the
  `intake` command on the native target it is started on, and makes the `RuntimeWitness` of that run with
  `xtask check-stack-use --witness-answer`. No input to `intake` reaches FQUARRY-REF-102 (exit 3) or
  FQUARRY-REF-309 (exit 4); other routes hold those two examples in the GATE-SURF-02 roster.

Independent native verification receipts on both targets (`x86_64-unknown-linux-gnu` and `aarch64-apple-darwin`)
from a separate verifier principal remain Pending until BD-013 / BD-068 issues them (`PassSelfVerified` only).
No output grants real-world execution, legal, reserve, geotechnical or source-qualification authority.

## Stored ledger reads from a synthetic scenario

DESIGN (BD-024.02 / BD-009): `intake::read_ledger` resolves active, genesis, committed-head
and original-occurrence selectors in an existing owner-provisioned synthetic cell. A transport
alias selects its original durable receipt and prefix. Current receipt authority is required
before opening the cell, while selecting the cut under its shared lock, and before returning.
Revoked scope yields the same opaque denial for present and absent receipts; historical
selection does not revive old read rights. A modeled obligation hold does not erase an
already recorded effect.

The installed scenario supplies the exact resource configuration. Replaying the selected
authorized-reservation prefix checks the original admission arithmetic and configuration
digest, rejecting a substituted opening. It does not reauthorize old effects against today's
resources. Unknown heads and absent receipts refuse rather than selecting another cut.
Pending recovery returns REF-238/4 with no invented transaction or head; the read never
initializes, claims a writer, appends or repairs. The returned snapshot preserves its historical
or current-purpose evidence. External source freshness, complete opportunity coverage and
independent admission are not established by this local synthetic read.

## Economic outbox and exact synthetic projection (BD-049.01 / BD-042.01)

**DESIGN — plan §§25.3–25.4, 33.5 and ADR-ACCT-21:** an optional `economic_scope`
in the owner-provisioned scenario enables classified economics for that same resource cell.
It contains `coordinate` (`entity`, `book_basis`, `period_id`), a complete `money_basis`,
`policy` and `policy_digest`. The entity must equal the scenario company. This bounded
cents projection requires two decimal places and one complete money basis, including
unit/version, currency, price date, period, price axes and rounding policy. The scenario
digest binds these premises. The supplied policy digest is stipulated synthetic input;
it does not authenticate or independently qualify a classification policy.

A configured fulfilment or correction supplies a nonempty `economics` list. Each draft
names a unique `purpose`, the provisioned `policy`, and explicit classified economic
`legs`; optional custody, control-transfer and title-cutoff references remain visible.
Each leg uses the existing exact amount or unit-rate contract and must match the complete
provisioned money basis. Amounts are never inferred from resource quantities. Reserve and
release requests carry no drafts. A resource-only scenario keeps its existing format and
returns `economic_projection: null`; it cannot accept economic drafts without separate
owner provisioning.

The ledger normalizes drafts into the authorized request body and binds them to both the
request fingerprint and the authority payload. The same fenced publication carries resource
changes, disposition, receipt and the durable economic outbox. Book effect and event identities
derive from world, company, source transition and recognition purpose; replay supplies the
original applied occurrence, effective time and evidence cut. A partial fulfilment has its own
recognition identity. Exact retries and occurrence aliases reuse the original events, while
refused requests create none. Corrections must replace the complete current ticket-purpose
roster under the same policy; the ledger derives supersession links. An omitted economic
correction cannot leave the previous amount silently active.

Before publication, the runtime folds the complete prospective outbox under the actual cell
fence and validates the bounded response projection. Per-leg posting overflow, aggregate
overflow, incompatible bases and fold-encoding limits therefore fail before any resource,
occurrence or head is committed. The fold encodes every outbox that the ledger admits (4,096
events, 32,768 legs, 16 MiB). Exact residuals add up per leg family, so amounts over many
unrelated denominators can exceed the exact ratio and refuse with 104/3; nothing is rounded to
make them fit. A repeated effect key or event id, or a second correction of one event, refuses
with 502/3. The final cancellation checkpoint still precedes publication.
A lost acknowledgement remains 310/9 and resolves through the original occurrence.

Intake, status, recovery, cell overview and stored-ledger reads return `economic_projection`
at the same verified prefix as their resource balances. The bounded response includes the
explicit scope and money basis, exact gross debits/credits and net cents, all six leg-family
summaries, recorded/active/superseded event counts, source root, fold digest and close cell.
Historical receipt reads retain the old fold; querying an old receipt through status shows
the current cut without changing that receipt's original disposition. Recovery-required
overview does not expose a purported economic projection.

All output retains `NotBookedInFA`, `NotClosedSimFold`, `OwnerProvidedSyntheticPremise`,
`CommittedJournalPrefixOnly` and pending independent qualification. Balanced arithmetic is
reported, not promoted to accounting-policy correctness. No external book is opened or written,
and no complete external source population, empirical classification or native FA parity is
established. The direct ledger, native runtime and CLI controls exercise partials, correction,
retry, lost acknowledgement, historical reads and atomic refusal on aggregate overflow.
