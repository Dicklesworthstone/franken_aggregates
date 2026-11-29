# I9: integration of the round-3 bead polish (BEADS_R3_T1..T6, R7X agy_1 on I8, agy_2 on I7)

Inputs: `BEADS_R3_T1.md` … `BEADS_R3_T6.md` (24 PLAN-DEFECTs and their cross-batch notes), `R7X_agy_1_on_I8.md` (8
findings) and `R7X_agy_2_on_I7.md` (5 findings). Rule applied throughout: an exit or collector bead never blocks on an
optional or capability bead. Where an exit bead needed only types, the types moved to a non-optional owner. Where a
remedy needed a route that is not yet admitted, it names `fquarry robot-docs refusal <code>` until then.

Plan sha256 after this integration: `32b8acc67263853c821a71d65bf9e0d6e799e64638cfc2ec653ec4ad69153433`
(header sha16 `32b8acc67263853c`). No refusal code, id or threshold was added or renumbered. The one code a fix
cites, `FQUARRY-REF-534`, already has its §36.6 home row and its App. I entry.

## Defects

A = agree, P = partial, R = reject. Every bead listed was rewritten in place in br and read back.

| id(s) and source | decision | plan fix (part:§) | beads updated |
|---|---|---|---|
| R3-T1-1 (T1) `required_exit_stages` has no writer | A: the field is read by BD-025 and BD-068.01 and was never written | P6A:§36.4 "DESIGN (exit-stage roster writer)": BD-068.01 writes the M0 list and BD-064 the M1 list from BD-014's stage-key registry; from M2 each epic's scope child writes it; an empty or incomplete list refuses with 534 | BD-068.01, BD-064, BD-025, BD-044, BD-067, BD-001.01, BD-014 |
| R3-T1-2 (T1) AGENTS.md:370–371 contradicts §34.7 on M0 | A: §34.7 says BD-002 registers the M0 roster; AGENTS.md describes only M1 | none (plan already right); AGENTS.md text below | none |
| R3-T1-3 (T1) `EvidenceStatus` has no M0 owner | A: BD-001.02 and BD-015 use it at M0, before BD-057 | P7_lead:§40.5 "DESIGN (`EvidenceStatus` owner)": BD-015 defines it; BD-057 adds `PlanEvidenceBundle`/`ReproduciblePin`; xtask keeps a four-variant mirror | BD-015, BD-057, BD-013, BD-001.02, BD-001 |
| R3-T4-7 (T4) same defect | P: same defect as T1-3; the BD-013 alternative is not taken, and BD-015 owns the type | as R3-T1-3 | as R3-T1-3 |
| R3-T1-4 (T1) step-log library has no module | A: §36.4 listed no `steplog` | P6A:§36.4 `fquarry-wire` row (adds `steplog`) and the type-owner paragraph ("BD-017 (WP-02) adds `fquarry-wire::steplog`") | BD-017, BD-001.01 (`xtask e2e-log` in the allowlist list) |
| R3-T2-1 (T2) `WaterQuanta` undefined | P: the gap is real, but the owner is BD-030.02 in `fquarry-plant::blast`, not BD-028; only the blast credit uses it, and BD-030.02 reaches BD-028 | P3A:§15.4: `pub struct WaterQuanta { quantum: MassQuantumSpecId, water: u128 }` beside `WaterMovementCredit`; the quantum must equal the credited `CustodyMass.quantum` | BD-030.02, BD-021.04 |
| R3-T2-2 (T2) §47 BD-019/BD-022 omit the robot-docs remedy edge | A: under INV-SURF-11, the M0 remedies of 701, 702 and 704 need BD-024.03 | P8_lead:§47 BD-019 and BD-022 rows; §46.2 WP-10 row ("WP-07 for the robot-docs remedy route of 701, 702 and 704") | BD-019, BD-022, BD-019.02, BD-024.03 |
| R3-T3 PD-1 (T3) and R7X-agy_1-03 `SupportSpec` owner unreachable; M1 exits wait on capability BD-052 | A: BD-029 and BD-034 (M1 exits) blocked on GATE-GEO-04 capability | P2:§10.4 "DESIGN (type owners)": `SupportSpec`/`SpatialSupport`/`TimeSupport`/`SupportRole`/`GeoArtifactId` to BD-006, FMT-GEO-1 leaf DTOs to BD-008's `fquarry-wire::exchange`, BD-052 keeps `SupportMapping`, compiler and reader; P8_lead:§47 BD-029 and BD-034 rows | BD-006, BD-008, BD-052, BD-053, BD-028, BD-029, BD-034, BD-027.01 (3 edges removed) |
| R3-T3 PD-2 (T3) `RevisionId`, `TimeWindow`, `Pounds` have no owner | A: they are used in §§14–20 with no home | P3A:§14.4: BD-004 adds `RevisionId` (ids), `TimeWindow` (time), `Pounds` (units) | BD-004, BD-030.01, BD-030.02, BD-030.03, BD-027.02, BD-034 |
| R3-T3 PD-3 (T3) ADR-QUAL-01 says "from M0" | A: §18.4 lands the contract types at M1 | P3A:§18.3 ADR-QUAL-01 ("landing at M1 with the §18.4 owners") | BD-027.02, BD-027 |
| R3-T3 PD-4 (T3) no code for a form above the milestone | A: 492 and 533 were both plausible | P5:§34.7 "DESIGN (forms above the active milestone)": an omitted verb or option value exits 2 with 492; 533 (exit 4) is for a held route with its integration unavailable | BD-024.03, BD-030.03, BD-002, BD-067, BD-064 |
| R3-T3 PD-5 and R3-T4-4 (T3, T4) `tally`/`quality` kinds of `evidence rank-measurements` unowned | A: the M1 remedies of 851 and 871 name kinds that no bead builds | P3A:§16.7 "DESIGN (measurement ranking)": BD-032 wires all three kinds; P5:§34.7 M1 roster; P8_lead:§47 BD-032 row | BD-032, BD-029, BD-027.01, BD-040, BD-064 (edge BD-032 → BD-029) |
| R3-T3 PD-6 (T3) §22.4/§20.4 cross-domain refs unowned | A: parallel M1 beads do not reach each other | P3A:§14.4: BD-006 adds the 14 shared references (`MovementId`, `TourCertificateRef`, `ReclaimWitnessRef`, `CapacitySlotRef`, `FeasibleScheduleRef`, `ObligationCaseRef`, `VerifierReceiptId`, `PrincipalRoleRef`, …) | BD-006, BD-031, BD-035, BD-035.01, BD-049.03, BD-028 |
| R3-T3 PD-7 (T3) Day-1 `ForecastCommitment` encoding unnamed | A: BD-020 cannot recompute the digest | P2:§11.4: canonical bytes are RFC 8785 JCS UTF-8 of §12.4; digest is 32-byte BLAKE3 (ADR-LEDGER-02) | BD-048, BD-020 |
| R3-T3 PD-8 (T3) `EconomicEvent` field types and Sim fold policy unowned | P: the field types move to BD-004/BD-006; no new policy type, because the fold reads the policy that `EconomicEvent.policy` names as a registered input | P3A:§14.4 (`CustodyTransferEventRef`, `PolicyRef`, `FreightRole`, `CarrierRelationship` to BD-006); P3C:§25.4 | BD-049.01, BD-042.01, BD-028, BD-062, BD-046.03 |
| R7X-agy_1-01 `EconomicEvent` depends on ledger keys | A: putting the contract type in core with keys from `fquarry-ledger` is a crate back-edge | P3A:§14.4 (effect keys to BD-004 `fquarry-core::ids`; BD-008 persists and indexes); P3C:§25.4 | BD-004, BD-008, BD-049.01 |
| R7X-agy_1-02 `HoldEpoch` owned by BD-028 | A: its consumers (§33 cell) do not reach BD-028 | P3A:§14.4 (`HoldEpoch` among BD-006's shared references) | BD-006, BD-028 |
| R3-T4-1 (T4) GATE-AUTH-02 "timely" undefined | A: the ≥95/100 threshold was not testable | P5:§33.9: timely means the durable disposition is at or before the registered decision deadline (the §33.4 class-clock slot boundary, frozen with the trace); threshold unchanged | BD-049, BD-049.02, BD-009, BD-045.03, BD-046.02, BD-046.03, BD-047.01 |
| R3-T4-2 (T4) `ObligationRecord.finance` does not exist | A: §23.4 names `ObligationAssessment.finance` | P3C:§25.4 | BD-049.01 |
| R3-T4-3 (T4) `RegimePathSpecRef` unowned | A: §§26–32 carry it with no owner | P3A:§14.4: BD-036 adds the bare ref; BD-051.02 defines `RegimePathSpec` | BD-036, BD-051.02 |
| R3-T4-5 (T4) 453/454 carry two next commands | P: both commands are correct, each in its own section's table. The fix says which one applies when, instead of collapsing them to one | P4:§30.6 "DESIGN (remedy milestones)": before M2, route explain on the routing path, plan check on the cell path, robot-docs otherwise; P3B:§20.6 454 row | BD-034, BD-035 |
| R3-T4-6 (T4) "evidence lead" undefined | A: BD-056 closes on a review that has no record form | P7_lead:§44.1 "DESIGN (named leads)": a role, never a name; the review is a dated note citing the artifact digest | BD-056 |
| R3-T5-1 (T5) `decision inspect` has no M1 owner | A: the fallback rule picks a multi-bead WP | P5:§34.7 M1 roster (BD-040); P8_lead:§47 BD-043 row; §46.2 WP-19 row (WP-16) | BD-040, BD-045.05, BD-043, BD-043.01 (edge BD-043.01 → BD-040), BD-064 |
| R3-T5-2 (T5), R7X-agy_1-04 and -05 GATE-SURF-02 and capability routes; twin routes | A: BD-064 would otherwise wait on BD-053 and BD-063 | P5:§34.7 "DESIGN (capability routes)": each binds only with its own receipt, and a late binding carries its own GATE-SCOPE-01 check and a rerun of BD-043.01; BD-043/064/065 never wait on BD-053/063; P8_lead:§47 BD-043 row (BD-051) | BD-043.01, BD-043, BD-053, BD-063, BD-064, BD-051, BD-051.01, BD-051.02 |
| R3-T6-1 (T6) and R7X-agy_1-08 GATE-VERIFY-02 *Why* | A: each M2–M4 design is fixed at its own split (§47) | P7_lead:§41.2 | BD-014, BD-045.10, BD-046.09, BD-047.06 |
| R7X-agy_1-06 `doj_ftc.cis` URL count | A: App. E gives ten document URLs and four FTC index matters | P6B:§38.8 group and resolution rows; App. E.2 `doj_ftc.cases` row | BD-018, BD-018.01 |
| R7X-agy_1-07 `...x` abbreviation rule | A: no cell uses the no-slash form as described | P6B:App. E.1 "Abbreviated URLs (DESIGN)" (no-slash sentence dropped); `.../x` or full URLs in App. E.2 `msha.hours` and App. E.4 `qc.duties`, `bc.prod_pot`, `xborder.bc_mx` | BD-018.01 |
| R7X-agy_2-01 M0 gym refusals name M1 routes | A: under INV-SURF-11, 601, 605 and 608 at M0 need an M0 route | P5:§32.7 601/605/608 rows and "DESIGN (remedy milestones)"; P8_lead:§47 BD-012 row; §46.2 WP-05 row | BD-012, BD-023, BD-037.01, BD-024.03 (edge BD-012 → BD-024.03) |
| R7X-agy_2-02 GATE-STACK-USE-01 required-row class | A: `asupersync` is required but narrowable under KILL-SUB-RUNTIME, and the others are optional | P6A:§35.7 GATE-STACK-USE-01 row and DESIGN; P8_lead:§45.3 M0 row | BD-001, BD-066, BD-068, BD-068.01 |
| R7X-agy_2-03 GATE-TWIN-01 roster cites and TWIN-A1/A2 | A: the inputs sit in §§29–31 and §38.9, not §28 | P4:§28.8 roster paragraph | BD-021.14, BD-051, BD-051.01 |
| R7X-agy_2-04 `wa.wsdot` anchor | A: `ss.pdf` §9-03.8(1) is cited in §§18.1 and 18.8 | P6B:App. E.3 `wa.wsdot` row | BD-021.07 |
| R7X-agy_2-05 `data_contract` propagation | A: the WP-08 and BD-019 rows omitted the module | P8_lead:§46.2 WP-08 row; §47 BD-019 row (S0 schemas) | BD-019, BD-018.01, BD-019.01, BD-019.02, BD-019.03 |

Totals: 37 items. 33 agree, 4 partial (R3-T2-1, R3-T3 PD-8, R3-T4-5 and R3-T4-7) and none rejected.

## Dependency edges (br), each followed by `br dep cycles` (no cycles after every change)

| change | plan text |
|---|---|
| remove BD-029 → BD-052 (fq-sz0 → fq-x81) | §10.4 "DESIGN (type owners)": "BD-027.01, BD-028, BD-029 and BD-034 consume them without waiting on GATE-GEO-04. *Why:* an exit bead never waits on an optional capability bead (§46.3), and every consumer reaches BD-006 and BD-008." §47 BD-029: "BD-028, BD-021, BD-014" |
| remove BD-034 → BD-052 (fq-zol → fq-x81) | same §10.4 text; §47 BD-034: "BD-021, BD-002, BD-007, BD-024 (the robot-docs remedy route of 206 and 207 until GATE-GEO-04 admits the `geo` routes, §10.6)" |
| remove BD-027.01 → BD-052 (fq-f7q → fq-x81) | same §10.4 text |
| add BD-032 → BD-029 (fq-733 → fq-sz0) | §47 BD-032: "BD-029 and BD-027 (the `tally` and `quality` kinds of `evidence rank-measurements`, §16.7)". BD-027.01, the provider of the `quality` gaps, is reached through BD-030.03 |
| add BD-034 → BD-024.03 (fq-zol → fq-27d) | §47 BD-034 row above |
| add BD-012 → BD-024.03 (fq-2su → fq-27d) | §47 BD-012: "BD-024 (the robot-docs remedy route of 601 and 605, §32.7)" |
| add BD-043.01 → BD-040 (fq-h4o → fq-ah3) | §47 BD-043: "BD-040 (the M1 `decision inspect` route)" |

Checks after the changes:
- No exit or collector up to M1 waits on BD-052, BD-053 or BD-063: BD-043, BD-064, BD-065 and BD-068 reach none of
  them.
- The BD-043 → BD-051 edge on the §47 row is met through BD-043.01 → BD-051.01/.02.
- No bead status changed.

## Cross-batch notes

| note (source) | status | action / beads |
|---|---|---|
| BD-042.02 at-a-glance and AC `PostSlotKey` owner (T1) | applied | already current. §39.4 FMT-FAINTENT-1 quote refreshed (BD-042.02) |
| BD-057 shared `EvidenceStatus` and four-variant check (T1) | applied | BD-057 |
| BD-025/BD-068.01/BD-014 `required_exit_stages` writer (T1) | applied | BD-068.01, BD-064, BD-025, BD-014 |
| BD-024.01 cites BD-010 fault inputs (T1, check) | applied | verified: the roster cites 102/309/235/301/232 by fixture id |
| BD-024.03 new consumers and 701/702/704 AC (T2) | applied | BD-024.03 (also 601/605/608 and 130/206/207) |
| BD-035.02 owns `fence-audit`/`scope` and M1 remedy text (T2) | applied | verified: §21.6 quote, 701/702/704 remedies and AC 11 already present |
| BD-001/BD-001.02 xtask subcommands (T2) | applied | BD-001.01 lists `check-rider`, `check-lifts`, `check-lift-drift`, `check-stack-use` and `e2e-log` |
| BD-018.01 and BD-019.02 cite one FMT-DATASRC-1 fixture (T2) | applied | BD-018.01 AC (BD-019.02 AC already cites the golden) |
| BD-045.01 networkx `LiftRecord` row (T2, note only) | applied | verified present (deferred bead untouched) |
| BD-068.01/BD-025 writer (T2) | applied | as T1 |
| BD-029 claims INV-TALLY-3/4 and G-TALLY-1..3 (T2) | applied | verified |
| BD-031 M1 roster 1, 2, 6, 7; fixture 3 at M2 (T2) | applied | verified current (desc and AC 11) |
| BD-030.02 `WaterQuanta` (T2) | applied | BD-030.02 (struct, §15.4 quote, AC) |
| BD-027.x no "(M0)" or BD-006 for §18 types (T2, check) | applied | verified: no match |
| BD-049.03 `SiteId` from BD-006 (T2, check) | applied | verified |
| BD-028 §28 identity ids (T3) | applied | BD-028 |
| BD-029 851 `--decision tally` remedy (T3) | applied | BD-029, BD-032 |
| BD-034 `QualificationReceiptRef`, `Pounds` (T3) | applied | BD-034 (BD-006, BD-004) |
| BD-049.03 `PrincipalRoleRef`, `ObligationCaseRef`, `VerifierReceiptId` (T3) | applied | BD-049.03, BD-031, BD-035.01 |
| BD-035 `MovementId`, `TourCertificateRef` (T3) | applied | BD-035 |
| BD-028 `CustodyTransferEventRef` (T3) | applied | BD-028, BD-049.01 (owner BD-006) |
| BD-062, BD-046.03 `PolicyRef` (T3) | applied | BD-062, BD-046.03, BD-042.01 |
| BD-064 M1 route list (T3) | applied | BD-064 |
| BD-049.01 `ObligationAssessment.finance` (T4) | applied | BD-049.01 (§25.4 quote refreshed) |
| BD-036 `RegimePathSpecRef` (T4) | applied | BD-036 |
| BD-032 all three kinds (T4) | applied | BD-032 |
| BD-045.08/BD-046.05 `gym verify` owner (T4) | applied | both now name BD-060 |
| BD-015 interim `EvidenceStatus` (T4) | applied | BD-015 owns it (§40.5) |
| BD-024.03/BD-024.02 used-by (T4) | applied | BD-024.03 (BD-052, BD-034), BD-024.02 (BD-059.01) |
| BD-045.05 `decision inspect` row is BD-040's (T5) | applied | BD-045.05 |
| BD-053 GATE-SURF-02 coverage (T5) | applied | BD-053 (binding with receipt, own GATE-SCOPE-01, rerun of BD-043.01) |
| BD-051.01/.02 consumer lists name BD-043.01 (T5) | applied | BD-051.01, BD-051.02 |
| BD-035.02 KA-AGG-24 and `CommercialSettlementFacts` (T6) | skipped | no change: KA-AGG-24's cash-branch controls (§21.8) compute on package cash amounts and name no §21.4 `CommercialSettlementFacts`, which stays BD-045.02's M2 DESIGN |
| BD-011 `LocalModelWorkerSpec` (T6) | skipped | no change: its only route is FP-6 / GATE-GYM-08 (M3 capability, WP-37), which BD-046.07 builds. BD-011's M0 supervision dispatches no local model |
| BD-031 FQUARRY-REF-835 (T6) | applied | BD-031: no route emits it; the trigger fixture is BD-047.04's |
| generator header sha (T6) | applied | Task 4: 84 headers set to `32b8acc67263853c` |
| `WPDEPS["WP-25"]` lacks WP-21 (T6) | applied | plan_to_beads.py fix below |
| WP-22 → WP-19 not induced (T6) | applied | plan_to_beads.py fix below |
| stale quotes §32.9/§34.8/§41.2/KA-AGG-14 (T6) | applied | quotes refreshed. No bead fragment made stale by this round's plan edits remains |
| generator artefacts (T6, note only) | skipped | the polished beads hold the right text; the generator is not changed |

Totals: 40 notes, 37 applied and 3 skipped.

The WP summary lines were also refreshed:
- 32 beads whose `- **WP-nn**` line is in generator form now carry the line the current §46.2 generates.
- The four WP-08 children with an abridged line gained `fquarry-core::data_contract` (BD-019).

## Generator fix (`planning/tools/plan_to_beads.py`)

- `WPDEPS["WP-25"]` gains `WP-21`, the dependency §46.2 declares.
- `("BD-045", "WP-22")` gains `BD-063`, with a comment. WP-22's §46.2 dependency on WP-19 has no epic child, so the
  induced edge goes to WP-19's M1 bead, BD-063 (cockpit v0, whose `QueryReadStamp` the MCP replies carry).

Two lines change, plus the comment. The generator still prints two notes for edges that §46.2 does not declare, the
same two as before this round: WP-22 → WP-31 (BD-045.03 → BD-056) and WP-24 → WP-19 (BD-045.05 → BD-063).

## AGENTS.md change needed (not edited)

Replace lines 370–371 with:

> From M1, each bead that wires a route writes its own `registries/verbs.toml` row and its milestone binding in
> `registries/scope.toml` (§34.7); at M0, BD-002 registers the §34.7 M0 roster and its `scope.toml` bindings, and the
> named beads wire the routes. BD-002 owns the schema and the generated parser.

Also suggested, as a new rule beside it:

> A capability route (`geo` by BD-053, `site cockpit` by BD-063) binds only with its own admitted capability receipt,
> and no exit or collector bead waits on it (§34.7 "DESIGN (capability routes)").

## Residuals for the next round

- **M2–M4 beads wait on capability beads.** M2–M4 beads, including the collectors BD-045.10, BD-046.09 and BD-047.06,
  wait on BD-052, BD-053, BD-054 and BD-063. They do so through the §47 BD-045 row ("BD-044, BD-050, BD-052, BD-053,
  BD-055, BD-056, BD-063") and BD-045.01 → BD-053 and BD-045.03 → BD-063. None of the inputs raised this, and changing
  it needs a plan decision on the M2 rows, so this round leaves it unchanged.
- **Older stale quotes.** 35 bead quote fragments in 17 beads were already stale before this round, for example
  BD-004's INV-CORE-1 and BD-008's ADR-LEDGER-01/02. They are unchanged. None of them comes from this round's plan
  edits.

## Tool results (run from `planning/`, each with `python3 -I`)

| tool | result |
|---|---|
| `tools/gen_registers.py plan_parts` | parts=19 ids=965, problems=0 |
| `tools/plan_to_beads.py plan_parts <scratch>/gen` | exit 0; beads=108 stage_rows=165 wps=38 edges=477 sinks_besides_BD-047=[]; the two notes above |
| `tools/audit_fallbacks.py plan_parts` | exit_stages=93 findings=0 |
| `tools/audit_surface.py --parts plan_parts` | commands=472 refusal_entries=773 findings=0 structural=0 major=0 |
| `tools/check_adr_rationale.py plan_parts` | ADRs=164 flagged=0 |
| `tools/reflow.py <part> --check` | P2 0, P3A 9, P3B 0, P3C 2, P4 5, P5 0, P6A 1, P6B 3, P7_lead 0, P8_lead 0 long blocks. Each count equals the pre-I9 baseline, and every added plan line is ≤118 |
| `tools/assemble_plan.py` | sections=48 appendices=10 missing=[] lines=16467 bytes=1403613 |
| `br dep cycles` | no cycles, after each of the 7 edge changes and at the end |

Beads written:
- 96 beads have content changes, read back equal.
- 84 header lines were updated, read back equal.
- 123 beads were written in all, and no bead changed status.

INTEGRATE BEADS-R3 DONE accepted=33 partial=4 rejected=0 notes_applied=37 notes_skipped=3 beads_updated=123
