# Witness service runbook (BD-048.01)

The service proves that a forecast commitment existed before a given time. Once a UTC day it writes a numbered manifest of the
commitments it received, signs it, and has its hash stamped into a Bitcoin block through public OpenTimestamps servers. When the
stamp is finished it issues one signed witness record and one time-evidence file per forecast.

The signature says which service accepted the entry. The block says when. The service's own clock is never evidence.

## What it cannot do

- Root on the host can read the signing key. That is why the time does not rest on the signature.
- A stamp shows that a manifest existed, not that it was the only one. The claim "this was the only forecast" starts at the first
  public push that contains the entry in `registries/commitment_log.jsonl`. The service never pushes.
- The author name in a submission is whatever the author writes. `forecast-day1 check-witness` compares the author inside the
  commitment itself with the witness and refuses when they are the same.
- The proof is an upper bound, about 2.5 hours after the anchor block. With the daily manifest and the wait for a block, an entry
  can take more than a day. Register at least 48 hours before the deadline. A later entry may end up `Retrospective`.

## Where things are

Host `vmi1152480`, the mirror host. The service runs as `fqauditor`.

| Path | Content | Access |
|---|---|---|
| `/usr/local/lib/fquarry-witness/` | `fquarry_witness.py`, `xtask`, `requirements.txt`, `venv/` | root writes, all read |
| `/etc/fquarry-witness/trust.json` | the public trust root (`WitnessTrustConfig`) | root writes, all read |
| `/var/spool/fquarry-witness/` | drop folder for submissions | group `fqwitness` (`fqprod`, `fqauditor`) |
| `/var/lib/fquarry-witness/key/witness.key` | the private key, mode 0400, never copied or printed | `fqauditor` only |
| `/var/lib/fquarry-witness/state/` | log, manifests, `.ots` files, proofs, issued records | `fqauditor` only |
| `/var/lib/fquarry-witness/requests.jsonl` | every request, written before it is sent | `fqauditor` only |
| `/etc/systemd/system/fquarry-witness.{service,timer}` | unit and hourly timer | root |

Versions: Python 3.14, opentimestamps-client 0.8.0 and opentimestamps 0.5.0. `requirements.txt` locks every package by hash.

## Hosts it may contact

This is a narrow exception to "automated web access belongs to `fquarry-mirror`" (ADR-DATA-02), decided under the owner's
delegation of 2026-12-22. Nothing it fetches enters `mirror/` or supports a claim about aggregates.

| Purpose | Hosts | What is sent |
|---|---|---|
| Stamping | `a.pool.opentimestamps.org`, `b.pool.opentimestamps.org`, `a.pool.eternitywall.com`, `ots.btc.catallaxy.com` | a salted hash |
| Fetching the finished stamp | `*.calendar.opentimestamps.org`, `*.calendar.eternitywall.com`, `*.calendar.catallaxy.com`, `ots.btc.catallaxy.com` | a hash in the URL |
| Block headers | `blockstream.info` | a block height or a block hash |

`fquarry_witness.py` refuses every other host, for itself and for the stamping client, and logs each request. The refusal is in the
Python process, not in the kernel: the unit limits address families but cannot filter by host name. Headers may come from anyone,
because `xtask` checks their proof of work.

## Install

As root, from a folder with this directory's files and a Linux `xtask` built through `rch`:

1. Create the group, folders and environment. The commands are in `host_setup.sh`, which only adds what is missing.
2. Copy `xtask` and `fquarry_witness.py` to `/usr/local/lib/fquarry-witness/`.
3. Make the key as the service account, then publish its public half:

       runuser -u fqauditor -- /usr/local/lib/fquarry-witness/xtask time-witness keygen \
         --key /var/lib/fquarry-witness/key/witness.key --trust-root-id <id> --principal fqauditor \
         --trust-config-out /var/lib/fquarry-witness/trust.json
       install -o root -g root -m 0644 /var/lib/fquarry-witness/trust.json /etc/fquarry-witness/trust.json

   `keygen` refuses a folder that another account can write to (exit 7), because that account could swap the key.

4. Copy the unit and the timer to `/etc/systemd/system/`, then `systemctl daemon-reload` and
   `systemctl enable --now fquarry-witness.timer`.

## In service since 2026-12-22

- Trust root `fquarry-witness-1`, published as `registries/witness_trust.json`. The published log is
  `registries/commitment_log.jsonl`.
- Entries 1 and 2 are the two synthetic forecasts of the test fixture (`crates/xtask/tests/fixtures/time_witness/`), not
  forecasts about aggregates. Both were cut on the first day, so the second carries the day label `2026-12-22.2`.
- Both stamps are in Bitcoin block 981179. The proven upper bound is 2026-12-22T14:49:54Z. The first forecast's deadline lay
  after it; the second's, 13:00:00Z, lay before it, so the forecast check refuses that one as late.
- Manifest 4 (2026-12-24) holds the thirteen Day-1 forecasts and two mirror runs. The hourly run could not take them out of the
  drop folder: the unit makes the drop folder and the state folder two mounts, and the program renamed files from one to the
  other. Manifest 4 was cut by hand at 00:11Z, with the same program and account, and the service had it stamped. The program
  copies since then.

## Use

- Register a forecast, as `fqprod`. Keep the opening file: without it nobody can show what the entry holds.

      xtask time-witness submit --commitment commitment.json --roster roster.json \
        --drop-dir /var/spool/fquarry-witness --opening-out opening.json

- Look at the last run: `journalctl -u fquarry-witness -n 50`. Run it now: `systemctl start fquarry-witness`.
- Collect the results as root from `state/issued/<commitment digest>/`: `<opportunity>.json` is the witness record and
  `<opportunity>.time.json` the evidence.
- Copy new lines of `state/log.jsonl` to `registries/commitment_log.jsonl`. Old lines never change.
- Check a manifest offline, on any machine:

      xtask time-witness check-log --log registries/commitment_log.jsonl --witness-config registries/witness_trust.json
      xtask time-witness verify --log registries/commitment_log.jsonl --sequence <n> --proof <n>.json --witness-config registries/witness_trust.json

## Mirror runs (BD-018.03)

Each complete capture of `fquarry-mirror` publishes a small manifest that names all its receipts and the manifest before it.
`submit-runs` hands new manifests to this service, so they become `MirrorRun` entries of the next daily manifest. Only a salted
digest leaves the mirror's folder. Names of sources stay there.

Install once, as root, with a mirror binary and an `xtask` that know these commands:

    install -d -o fqmirror -g fqmirror -m 0700 /var/lib/fquarry-mirror/openings
    runuser -u fqmirror -- <new fquarry-mirror> backfill-runs --mirror-dir /var/lib/fquarry-mirror/mirror --config /etc/fquarry-mirror/config.toml
    install -D -m 0644 fquarry-mirror-runs.conf /etc/systemd/system/fquarry-mirror-week1.service.d/runs.conf
    systemctl daemon-reload

`backfill-runs` comes before the first capture with the new binary, because it can only write manifest 1. It lists every receipt of
the earlier captures and is marked `Backfill`: they existed by the day it is anchored, and nothing shows since when.

Check the chain on the host, and one run against the published log on any machine:

    fquarry-mirror verify-runs --mirror-dir /var/lib/fquarry-mirror/mirror
    xtask time-witness verify-run --run <run manifest> --evidence <label>.time.json \
      --log registries/commitment_log.jsonl --witness-config registries/witness_trust.json

The evidence lies in `state/issued/<sha256 of the run manifest>/`. `existed_by_ns` is the only time it proves. The start and end
inside a run manifest come from the host's clock.

## First print of a forecast's outcome (BD-048)

`fquarry forecast resolve` closes no row without a signed statement that its number is the first one the publisher
printed. `first-print` makes that statement from two captures and refuses when they do not show it. Nobody types a
number in.

### A month of the BLS index WPU1321

The file keeps its address and grows by one month. Two mirror runs are needed: the last one whose file lacks the month,
and the first one after it that got the file, which has the month. Both, and the forecast before them, must stand in the
public log with their time proofs. Other runs may lie between the two if none of them got the file. The later run must
come at most 7 runs after the earlier one.

1. As `fqmirror`, adopt the source's receipt of each of the two runs into one store that `fqauditor` can read:

       fquarry-ingest adopt --mirror-dir /var/lib/fquarry-mirror/mirror --store <store> --source bls.ppi \
         --receipt <receipt in the run manifest> --json-table-json '<the table of the source>'

2. As `fqauditor`, with the witness key:

       xtask time-witness first-print --roster registries/day1_tape/roster.json --opportunity rl-agg-03.wpu1321.2026-12 \
         --commitment <commitment.json> --commitment-evidence <opportunity>.time.json \
         --earlier-run <run manifest n> --earlier-evidence mirror-run-<n>.time.json \
         --run <run manifest m> --evidence mirror-run-<m>.time.json \
         --store <store> --log /var/lib/fquarry-witness/state/log.jsonl \
         --key /var/lib/fquarry-witness/key/witness.key --witness-config /etc/fquarry-witness/trust.json --out-dir <folder>

   It writes `<opportunity>.snapshot.json` and, under its digest, the claim that `forecast resolve` reads beside it.

3. Only if there are runs between the two: give the manifest of each with `--missed-run <run manifest>`. If that run
   tried `bls.ppi`, its manifest names a receipt. Give that too, with `--missed-receipt <receipt>`, from
   `mirror/cas/sha256/`. A run of another list, such as run 6, names none.

It cannot see a number that the publisher replaced between the two captures. If a run between them is not shown, or got
the file, the command refuses.

### Close the row

This needs no host and no key. The journal is written into the folder of the tape, so work on a copy. The snapshot and
the claim must lie in one folder:

    cp -R registries/day1_tape <copy>
    fquarry forecast resolve --lane RL-AGG-03 --snapshot-file <folder>/<opportunity>.snapshot.json \
      --tape-dir <copy> --witness-config registries/witness_trust.json --json
    fquarry forecast score --lane RL-AGG-03 --tape-dir <copy> --json

A closed row cannot be closed again with another number. Publish the snapshot and the claim with the result, so that
anybody can repeat these commands.

### A quarter of the USGS tons

Each quarterly report has a new address, so an older report cannot show when the new one appeared. The page that links
to all of them can (source `usgs.mis_conagg_hub`). The earlier run is the last one that got this page live and without
the new report. The later run is the first one that got the report, at most 7 runs after it. The daily unit runs with
`--follow-reports`, so the run that first sees the link also captures the report.

1. Around the release, look at the end of the run's output: `tail -n 25 /var/lib/fquarry-mirror/capture.log`. `report`
   names the address it asked for. If `not_followed` says that the page has two addresses or no link the mirror can
   follow, freeze a revision of the capture list by hand within that week (next section). If the page did not come, the
   next run tries again.
2. As `fqmirror`, adopt the later run's receipt of `usgs.mis_conagg` as above, with `--pdf-table-json` for the table.
   Copy the page and the earlier run's receipt for it into a folder that `fqauditor` can read. The run manifest names
   the receipt, the receipt names the page, and both lie under their digest in `mirror/cas/sha256/`.
3. As `fqauditor`, run the command above with the two runs and two more flags:
   `--earlier-list <the page> --earlier-list-receipt <its receipt>`.

The shipments of Vulcan and the MSHA hours have no first-print evidence yet, and the command refuses those two rows.

## Mirror: a corrected roster and the BLS contact string (BD-018.04)

BLS refuses a client that names no contact. The key `bls_user_agent` in `config.toml` gives it one. The order matters, because
an older binary refuses a config with a key it does not know, and the daily capture would stop:

1. Install the new `fquarry-mirror` beside the old one, in a directory named after its commit.
2. Run `backfill-runs` with it, if the store has no run manifest yet (see above).
3. Capture the page that links to the new address, with a second config file that has only `mirror_user` and
   `bls_user_agent`. The daily unit and its config stay as they are:

       fquarry-mirror fetch --manifest <current roster> --source <index source> --config <second config> --mirror-dir <store>

4. Write the revision with the `receipt_id` that command printed, and compare it with the roster before it, in the store:

       fquarry-mirror roster-freeze --manifest <revision> --predecessor <current roster> --mirror-dir <store>

   The output must say `"new_urls_checked": true` and list only the sources you meant to change.
5. In one step, point the unit at the new binary, the revision and its `roster_digest`, and add the key to `config.toml`.
   Then run `systemctl daemon-reload`.
6. After the next scheduled capture, run `verify-runs`.

## When something fails

| Sign | Meaning | Do |
|---|---|---|
| the unit failed, with a line `cut: exit …` | there is no manifest for today yet; the submissions wait in the drop folder | fix what the line names; the next hourly run cuts it |
| the unit failed, with a line `complete: exit …` or `heights: exit …` | that day has no time proof yet; its manifest and its stamp are safe | fix what the line names, for instance an entry that cannot be read; the next hourly run completes it |
| `complete: exit 5` names a file in `state/entries` that does not exist | a `cut` stopped before it had filed this entry | nothing if the entry lies in `state/inbox`: the next day's cut files it. If it is lost, put the author's opening file into the drop folder as `<entry>.json` |
| `not stamped, will try again` | fewer than two servers answered | nothing; the next run tries again |
| `waiting (no block yet)` | the servers have not anchored the hash | nothing; it takes hours |
| `waiting (12 later blocks)` | the anchor block is too young | nothing; about two hours |
| `verify-runs: exit 8`, or a capture that ends with exit 8 after its last source | the run chain is damaged | keep `mirror/runs/` as it is and compare it with the anchored digests; never renumber it |
| `check-log: exit 8` | the log is damaged | stop the timer and compare the log with the published copy; never edit it |
| the key is lost or was read by someone | new signatures prove nothing | stop the timer, make a new trust root, and say so publicly; finished time proofs stay valid |
