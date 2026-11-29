# I10 — integration of the R8X cross-model review (Gemini 4 Neon)

Inputs: `R8X_agy_1_on_I9.md` (plan diff I9 plus the §44.2 owner-decision paragraph; 5 findings) and
`R8X_agy_2_beads.md` (12 M0-critical beads plus BD-049; 21 rows). The lead checked every finding against the plan
parts before acting. Scripts: `fix_r8x.py`, `fix_r8x2.py`, `cap_reach.py` in the session scratchpad `lead/`.

## Plan changes (planning/plan_parts)

| Finding | Disposition | Change |
|---|---|---|
| agy_1-01 `OccurrenceId` unowned | fixed | P3A identifier placement: BD-004 adds `OccurrenceId` to `fquarry-core::ids` |
| agy_2 BD-006 `BasisRef` owner conflict | fixed | P3A: BD-006 adds `BasisRef` (§33.4); BD-049.01 keeps its resolution |
| agy_1-02 exit parents wait on capability children | fixed | P8 §47 polish-split rule: exit parents never wait on capability children; §24.4: BD-006 owns the shared evaluation types |
| agy_1-03 FACT without anchor; table not terminated | fixed | §44.2 paragraph relabelled DESIGN with a `planning/STATE.md` anchor; blank line added |
| agy_1-04 OPEN-LIC-1 "reconsidered at M1" not in §45.4 | fixed | dropped the M1 claim; the default holds until the licensor grants permission |
| agy_1-05 WP-03 crate column omits `fquarry-wire::exchange` | fixed | §46.2 WP-03 row |

## Bead changes

| Bead(s) | Finding | Change |
|---|---|---|
| BD-035, BD-035.01, BD-035.02, BD-037.01 | M1 exits and collectors reached the GATE-DISP-02 and GATE-MKT-01 capability beads (12 exit beads; `cap_reach.py`, which derives capability beads from §45.3, found what the hand-listed spot check missed) | children now depend on BD-035 and plug into its one-transaction admission seam; BD-035's exit runs on the FIFO path and records the dispositions at its cut; BD-037.01 takes the §24.4 types from BD-006; BD-035.02 → BD-006, BD-020 instead of BD-035.01 |
| BD-049 | partial decoupling; fallback-lane receipt unnamed | text no longer composes or compares BD-049.02's run; disjoint or parent lane is cited by the independent receipt over e2e step (5) |
| BD-068.01, BD-025, BD-068 | 40-row `required_exit_stages` vs 39-row collection roster; "all on one cut" deadlock | the collection's exit rows plus its own GATE-VERIFY-01 row equal the list; each receipt is checked on its own registered cut (§41.2) |
| BD-067, BD-068.01 | BD-067 committed its driver and helpers | `tests/e2e/bd-067.sh` and its helpers move to BD-068.01 (§46.3); D1 uses test-key stand-ins for receipts not yet issued |
| BD-001.01 | exact membership cannot hold on the bootstrap tree; stale OPEN on the roster writer; no 534 check for an empty list | default bootstrap-ceiling mode; `--milestone M0` adds exact membership and the FQUARRY-REF-534 list check |
| BD-006, BD-004, BD-049.01 | type owners | `BasisRef` and the §24.4 types in BD-006 (quoted); `OccurrenceId` in BD-004 |
| BD-008 | FMT-GEO-1 DTOs not quoted; wrong refusal block | §10.4 block quoted; `GeoNode`/`VolumeEnclosure` DESIGN; blocks 200, 250 and 300 |
| BD-003 | AC needed downstream BD-054 | local sample shaped like INT-SLICE-002 |

## Not changed

- Stale plan line numbers in about 249 bead citations (agy_2, minor): the forms are mixed and some cite source files.
  AGENTS.md now says beads cite by § and quote, and line numbers are hints.
- BD-004/BD-008 list BD-017 under Consumes while their smoke logs use the standalone writer (minor wording).
- BD-003 `fquarry-wire` "std and serde only" versus audited JCS/signature primitives (minor; needs a placement ruling).
- BD-013: no exit code for `GateVerdict::Ineligible` and no `RunnerReceipt` in Creates (minor; the plan's §40.8 exit
  table has no Ineligible row, so this is a plan gap to settle when BD-013 starts).

### Follow-up (2026-11-29, after the first public commit)

Three of the four minor items are now settled. Lead only; script `fix_minor.py` in the session scratchpad.

| Item | Plan change | Bead change |
|---|---|---|
| BD-013 `Ineligible` exit; `RunnerReceipt` undefined | §40.5 DESIGN: `RunnerReceipt` and `RunnerKind` owned by BD-013, with `clean_input_manifest: Option<Digest>` (`None` inside a `CleanBuildManifest`, which cannot carry its own digest; a `VerifyBundle` without it is `Ineligible`). §40.8 DESIGN: `Ineligible` exits 8 like a failed proof, and the verdict tells them apart. Both are new paragraphs, so the nine beads quoting the §40.8 row stay verbatim. | BD-013 Creates, step 6, a verbatim plan section and an `Ineligible`-controls AC; BD-001.01 records the `runner` JSON shape |
| BD-003 "std and serde only" vs JCS and signatures | §12.4 DESIGN: `fquarry-wire` builds JCS bytes and signing preimages and carries signatures as opaque metadata. Signing and verification live in the crates that sign or verify. Its only dependency beyond std and serde is `blake3` for the `steplog` hash link (BD-017). | BD-003 step 3, a verbatim section and a dependency-boundary AC; BD-017 Creates the `blake3` use record |
| BD-004/BD-008 list BD-017 while logging standalone | none | Consumes and Depends-on now say what is taken: the §40.3 record field names, not the library |

The stale plan line numbers stay as they are, covered by the AGENTS.md rule.

Checks after the follow-up: the plan reassembles (16,514 lines); registers, ADR, fallback and surface audits are
clean; `br lint` 0; no cycles; capability violations 0; quote audit still the 4 known fragments.

Checks after I10: `br dep cycles` none; `br lint` 0; `cap_reach.py` 0 violations; close-order clean; quote audit 4
known non-matching fragments; depends-on audit 1 flag (BD-033.02, a false positive of the audit's "not wait" rule);
gen_registers, ADR rationale, fallback and surface audits clean.
