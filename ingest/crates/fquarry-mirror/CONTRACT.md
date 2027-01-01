# `fquarry-mirror` Contract

> **Closure:** `ingest` (isolated Cargo workspace `ingest/Cargo.toml`, ADR-SUB-02, INV-SCOPE-1).
> **Owning bead:** BD-018.01 (`WP-08`, M0).
> **Safety:** `#![forbid(unsafe_code)]`.

## Purpose and Ownership

`fquarry-mirror` is the sole authorized non-agent public-data fetcher and raw CAS writer
(`ADR-DATA-02`, `INV-DATA-3`). It owns:

- The §38.4 mirror receipt types: `MirrorReceipt`, `MirrorOutcome`, `MirrorFailure`, and
  `AdmittedSnapshot`.
- The frozen Week-1 endpoint roster `registries/m0_week1_mirror.toml` (`FMT-DATASRC-1` bytes,
  golden SHA-256 digest `5bbc1a498f00faaa9fbe1955a0c1d85821a27614baaf83844ed01f5faacf2cc4`),
  which is shared unchanged with BD-019.02's strict decoder in `fquarry-core::data_contract`.
- Raw mirror CAS writes (`mirror/cas/sha256/...`), terms capture receipts (`P04-C15`),
  `health_body_canary` evaluation, the shared durable SEC EDGAR `≤ 10 req/s` token bucket,
  bitemporal `RL-AGG-01..05` snapshot-lane archival (`ADR-DATA-07`), and the Week-2 producer
  audit (`PassSelfVerified`).

## Inputs

- Frozen `FMT-DATASRC-1` TOML roster (`registries/m0_week1_mirror.toml`).
- Owner-supplied `MirrorConfig` TOML (`--config` or `FQUARRY_MIRROR_CONFIG`) naming:
  - `mirror_user`: owner-provisioned non-agent OS username (no default).
  - `sec_user_agent`: owner-configured SEC EDGAR `User-Agent` contact string (no default;
    never invented by an agent).
  - `bls_user_agent`: optional contact string for the four BLS hosts. The owner approved
    `fquarry-mirror/0.1 (+https://franken-aggregates.com)` on 2026-12-22.
  - `loopback_test_mode`: explicit boolean restricting fetches strictly to `127.0.0.1` / `[::1]`
    during local test runs.
- Optional snapshot-lane parameters (`--snapshot-lane RL-AGG-01..05`, half-open validity
  interval, and optional independent `AvailabilityBound::Witnessed`).

The operator can capture a complete frozen roster with
`fquarry-mirror fetch-roster --manifest <toml> --frozen-digest <sha256> --config <toml> --mirror-dir <dir>`.
The command checks the digest before issuing requests, captures non-SEC entries in roster order, then
captures SEC bulk archives before targeted filings. An unavailable source gets a receipt and processing
continues. The final JSON reports attempts and admissions separately and lists the receipt digest for
each member. Exit 5 indicates at least one unavailable member. A custody or integrity failure stops the run.

A request that got no answer, or a 502 or 504 from a gateway, is sent once more at once. Any other status is the
server's answer and stands, and SEC gets each request only once. The receipt holds the last answer. Its time is the
start of the attempt, so a file can have arrived later than that by the time limits of both requests and the download.
`timeout_ms` limits the connection and each single read or write. A body as a whole may take ten times as long and is a
timeout after that, so a server that sends a few bytes now and then cannot hold a run. The head of an answer has no
limit as a whole.

A revision of the roster may move a source from the description of a table to its rows (BD-018.06): from a layer of a
map server to `/query` of the same layer, or from `/api/views/ID.json` of a Socrata portal to `/resource/ID.json`. The
query has to name its columns one by one and to ask for every row, for a portal with a number. So the roster says what
was asked for, and a column that it does not name is not an empty one. A parameter that could leave out rows, such as
a narrower `where` or an offset, is refused, as is one that stands twice. An answer that the map server cut at its limit
(`exceededTransferLimit`), or that has no rows, is a soft error and is not captured. A portal cuts at the number in
the query without a word. With as many rows as that nobody can tell, so such an answer is a soft error, too.

USGS gives every quarterly report a new address. With `--follow-reports` (BD-018.05), a run first fetches the page that
links to all reports (`usgs.mis_conagg_hub`). If it links to one after the report that `usgs.mis_conagg` names, the run
writes a revision of the roster with this one address changed, checks it as `roster-freeze --predecessor --mirror-dir`
does, and captures the report at once. It takes the reports one by one, the oldest first. The revision is stored with
the run. Later runs are started with the same manifest and digest, and use the newest stored roster that goes back to
them by such steps alone; a run of any other roster does not count. No address is built from a pattern. The output names
the address used and, under `not_followed`, why the run could not look or could not follow: the page did not come, has
two addresses for the next report, or names it without a full link to its PDF. The run then captures everything as
before and ends with exit 5. It does the same if the roster of an earlier run cannot be read, and starts again from the
frozen one.

## Outputs

- Content-addressed raw payload and terms blobs under `mirror/cas/sha256/<aa>/<sha256>`
  written atomically (`write temp -> fsync -> rename -> chmod 0440`) with write-then-verify.
- Every `MirrorReceipt` in immutable SHA-256 CAS at its `receipt_digest`, with the latest-source view
  under `mirror/receipts/<source_id>.json`. Refresh preserves the previous latest receipt, including an
  existing legacy receipt, before replacing that view.
- One `TermsReceipt` JSON per source under `mirror/terms/<source_id>.json`.
- Non-overwriting lane archives under
  `mirror/lanes/<RL>/<source_id>_rev<NNNN>_<archive_digest>.json`. The versioned archive binds the
  `LaneSnapshotRecord`, the source contract at capture and that capture's `TermsReceipt`. The record
  retains its original receipt digest; later endpoint or terms changes cannot retarget it.
- `fetch` emits `lane_snapshot_digest` for a captured lane. The operator can replay that exact capture with
  `fquarry-mirror snapshot-read --mirror-dir <dir> --lane <RL> --source <id> --vintage-tag <edition>
  --revision <N> --snapshot-digest <digest>`. No latest-vintage or live-URL fallback exists.
- One `MirrorRunManifest` (`fquarry.mirror_run.v1`) per complete `fetch-roster` run, as a blob and as the
  link `mirror/runs/<NNNNNN>_<sha256>.json`. It holds the run number, the SHA-256 of the manifest before it,
  the roster digest and one receipt digest per roster entry, in roster order. A run with unavailable
  sources is complete (exit 5) and lists their receipts too. A run that stops early writes no manifest.
  The roster bytes are stored as a blob, so the order can be checked later.
- `backfill-runs` writes manifest 1 of an existing store with the span `Backfill`: all receipts that runs
  had stored before. It works only while the store has no run manifest.
- `ProducerAuditReport` JSON reporting attempt coverage and usable-vintage coverage separately
  under `ProducerAuditVerdict::PassSelfVerified` or `Fail`.

## Invariants

1. **INV-DATA-3 (Non-agent custody & zero stand-ins):** Only the configured non-agent OS user
   (`id -un`) may fetch or write `mirror/`. Agent principals (`FQUARRY_PRINCIPAL=agent` or
   agent environment markers) are unconditionally refused (`FQUARRY-REF-301`, exit 7). Loopback
   test mode validates strict `http://127.0.0.1[:port]` or `http://[::1][:port]` authority with
   zero userinfo (`@`), and HTTP redirects are disabled (`.redirects(0)`) everywhere so 3xx
   responses never hop to an unchecked host. Missing or 1-byte tampered CAS blobs refuse
   (`FQUARRY-REF-267`, exit 8).
2. **Terms before payload (`P04-C15`):** `terms_sha256` is captured into CAS and verified
   before admitting a source's first payload; missing/failed terms record
   `MirrorOutcome::Unavailable { reason: MirrorFailure::TermsUnverified }`.
3. **Body canaries (`ADR-DATA-02`):** Every HTTP 200 payload must pass its roster-declared
   `health_body_canary` predicate and dialect format check before CAS admission. Soft-error
   HTTP 200 bodies (FHWA `SERVER ERROR` HTML, HIFLD JSON `"status":404`, discontinued BLS PPIs, a BLS
   answer in which a series is missing or has no data point, an EIA page whose `Diesel Fuel Release Date`
   is 14 days old or older, invalid OLE2/BIFF8, `< 43` USGS T2 states, missing MSHA `MINE_ID`) are recorded
   `Unavailable { reason: SoftError }` with zero CAS admission. The date of the next release never counts.
   Archive substitution requires an observed failure of the registered original URL. If it returns HTTP
   200 and passes the checks, the frozen archive row records `Unavailable { reason: OriginalAvailable }`.
   The mirror can admit the restored original once it has a registered source and terms of its own.
4. **Shared SEC EDGAR rate ceiling (`ADR-DATA-02`):** All SEC workers share one durable
   sliding-window log under an OS exclusive file lock (`≤ 10 req / 1,000 ms`) across workers
   and process restarts, require owner-configured `sec_user_agent` (no default), and order bulk
   archives (`companyfacts.zip`, `submissions.zip`) before targeted exhibit pulls. The log never goes back in time. If
   the host clock once stood far ahead, every SEC request is refused as exhausted until the real time has caught up. The
   operator can end that by moving `mirror/state/sec_rate_bucket.json` away while no mirror runs.
5. **No host-clock availability bounds (`ADR-DATA-07`, `INV-P4`):** Unwitnessed captures
   record `AvailabilityBound::UnknownRetrospectiveOnly`; host wall-clock time never stands in
   for an availability bound.
   Archive reads check the complete archive digest, source/lane/vintage/revision identity, validity and
   witness-bound structure, exact original receipt, capture times, source and terms URLs, raw byte lengths,
   payload and terms hashes, and the frozen canary/schema. They preserve unknown availability. These
   integrity checks do not authenticate a publication witness or establish forecast eligibility.
   Revision allocation is serialized per source and lane; only a complete CAS object is published.
   The writer uses the terms receipt captured by that fetch, even if a concurrent refresh changes the
   latest terms view. A full-history read refuses missing, duplicate or legacy unbound revisions.
   Legacy bytes remain intact; no read manufactures a missing frozen archive or substitutes a newer capture.
6. **Run chain (BD-018.03):** `verify-runs` rereads every run manifest, its number and predecessor, the
   roster order, every receipt it lists and the bytes each receipt admitted. A missing middle manifest, a
   changed receipt or blob, swapped manifests, a wrong predecessor or a foreign file in `mirror/runs/`
   refuses (`FQUARRY-REF-267`, exit 8), and the next run then refuses to extend the chain. Manifests have
   one spelling, because their digest is what the witness service anchors.
7. **Zero invented URLs (App. E.1, §38.8):** Pattern-built or unreceipted freeze-time URLs
   are refused by the strict roster loader; `sc.scdot_qpl2`, `ia.dot_t203`, and `atri.costs`
   are absent from `registries/m0_week1_mirror.toml`.
8. **A roster is corrected by a new one (BD-018.04):** The revision names its predecessor by SHA-256 under
   `[revision]` and is frozen later. `roster-freeze --predecessor` refuses it (`FQUARRY-REF-492`, exit 2) if an
   earlier source is missing, moved, or has another publisher, licence, group, dialect or lane, if a
   discontinued series differs in anything, or if a source that is to be fetched has a notice for its terms
   page. Each new address is either the BLS API address of an earlier source with one series id added, or is
   listed under `new_urls` with a source of the earlier roster and the receipt of its capture. A page listed there
   may in turn lead to an address after it, if the revision has that page as a source. A source that the earlier
   roster lacks may also have an address listed under `plan_urls`: App. E gives those word for word, which a test
   checks for the committed revision.
   With `--mirror-dir`, the captured page must contain the address as a quoted link (`FQUARRY-REF-267`, exit 8);
   without it, the output says `"new_urls_checked": false`. The first frozen roster names a BLS notice as the
   terms of its BLS sources. It keeps decoding, and its receipts stay as they are.
9. **One client name per host (BD-018.04):** `bls_user_agent` in the config goes to `www.bls.gov`,
   `api.bls.gov`, `data.bls.gov` and `download.bls.gov` and to no other host. The loader refuses a value without
   `(+https://…)` or with an `@`. Without the key, BLS gets the generic `fquarry-mirror/0.1`, like every other
   host. SEC hosts get only `sec_user_agent`, and without it there is no request.

## Refusals and Exit Codes

Exit 1 is never emitted.

| Code | Exit | Condition |
|---|---:|---|
| `FQUARRY-REF-492` | 2 | Invalid CLI flags, roster schema violation, unknown field, or unreceipted URL |
| `FQUARRY-REF-255` | 5 | Endpoint unreachable/404/403/timeout/too-large, body canary failed, SEC budget exhausted, or owner `sec_user_agent` missing |
| `FQUARRY-REF-301` | 7 | Agent principal denied `mirror/` write or `fquarry-mirror fetch`, OS user mismatch, missing owner `mirror_user`, or `T4Banned` fetch |
| `FQUARRY-REF-259` | 8 | Synthetic, `RealEntityAnalog`, or oracle `Transferred` stand-in offered for a real source |
| `FQUARRY-REF-267` | 8 | Missing or tampered CAS blob, or post-freeze roster digest drift |

## What This Crate Does Not Claim

- **No time from the run chain alone:** The start and end in a run manifest come from the host clock and
  order nothing. `xtask time-witness submit-runs` hands each manifest digest to the witness service, and
  `verify-run` then gives one time claim: the manifest existed by the anchored bound. For a `Backfill` that
  is the only time known. The chain also cannot show that its newest manifests were removed; the public
  commitment log can.
- **No independent gate verdict:** The Week-2 producer audit emits `PassSelfVerified` or
  `Fail` only (`ADJ-R1-3`). Only `fquarry-verify` (BD-013 / BD-018) issues `GATE-DATA-02` `Pass`.
- **No live capture in agent loopback tests:** Loopback fixture tests prove retry, timeout,
  canary, custody, CAS, rate-limit, and receipt logic; real Week-1 capture requires the
  owner-provisioned non-agent mirror OS user and SEC `User-Agent`.
- **No licence clearance or operating-skill claims:** Capturing raw bytes under T1–T3 confers
  zero export clearance (`BD-019.02`) and zero forecast skill (`ADJ-P-6`).
