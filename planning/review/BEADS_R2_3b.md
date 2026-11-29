# Bead polish — round 2, batch 3b

Agent R2-3b. Batch: BD-001 fq-3hw, BD-001.01 fq-i8u, BD-001.02 fq-9fw, BD-013 fq-n16, BD-014 fq-rez, BD-015 fq-yr8,
BD-016 fq-wic, BD-022 fq-a51, BD-023 fq-z4r, BD-025 fq-s3o, BD-044 fq-7md, BD-054 fq-82q, BD-055 fq-y8d,
BD-057 fq-34p, BD-064 fq-vfy, BD-065 fq-byo, BD-067 fq-7hj, BD-068 fq-nt6, BD-068.01 fq-ia2.
Plan checked: `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` as it stands after I7 (16,261 lines). Every edit was
made on text fetched with `br show --json`, written back with `br update --description-file` or
`--acceptance-criteria` (with `--lock-timeout 60000`, `RUST_LOG=error`), and re-fetched to confirm. No status changed.

## Close-sequence check (M0 and M1)

- **M0 producers reach the collectors.** The transitive closures of BD-067, BD-068 and BD-025 hold every M0 exit
  producer. BD-067's direct deps are BD-004/006/008/009/010/011/012/013/014/015/016/018/019/020/021/022/023/024/048/
  057/058/066 and BD-068.01. The only M0-labelled beads outside the closures are the optional producers BD-049
  (M0–M1 window, claimed at M1), BD-052 and BD-054 (capabilities), and BD-056 (WP-31). That matches §46.3: "Neither
  collector waits for optional qualification."
- **M1 producers reach the collectors.** BD-064's direct deps (BD-025/026/027/029/030/031/033/034/035/037/038/039/
  040/041/042/043/049/051/059/060/061/062) cover all 37 non-collector M1 exit keys. BD-065 and BD-044 reach them
  through BD-064. Outside the closures sit BD-050, BD-053, BD-055 and BD-063, which are capability rows that the BD-045
  split reads (§46.3).
- **The frozen cut is defined once per milestone.** BD-067 step 1 freezes the M0 cut and BD-064 step 2 freezes the
  M1 cut. Both texts now say so explicitly. BD-068, BD-068.01's drivers, BD-025, BD-065 and BD-044 refer to that cut
  and never freeze one of their own.
- **BD-068.01 is reused at M1.** Its collection and assembly modes now take the milestone as a parameter (§46.3
  DESIGN). BD-064 commits `tests/e2e/bd-065.sh` and `tests/e2e/bd-044.sh` as wrappers run with `--milestone M1`. A new
  AC tests that mode on a synthetic M1 roster with a window, two slots of one gate and a shared row.
- **No bead certifies itself.**
  - BD-067's receipt is issued by `fquarry-verify` and re-verified by BD-068.
  - BD-068's and BD-065's collection receipts are checked independently by the BD-025 and BD-044 assembly. If the
    assembler rejects one, the collection reruns on the same cut. That rule is now in all four beads.
  - The milestone receipts are signed by the verifier principal.
  - BD-068.01 now closes on a BD-013 receipt (L5), not on its own tests.
  - BD-044 still refuses any bundle that names itself as a producer.

## Table

| bead | changes | one line | severity |
|---|---|---|---|
| BD-001 | correctness | The GATE-SCOPE-01 quote gains the I7 M0 bundle-control sentence. The FQUARRY-REF-532 register line now reads "spawn or I/O failure, or deadline or cancellation abort, proven before effect". | minor |
| BD-001.01 | correctness, self-containment | Ownership of `registries/scope.toml` is split. This bead owns the file, its schema and the package entries; the M0 verb roster rows are BD-002's (§34.7 "BD-002 registers the roster"). The §36.7 M0 duplicate-slot instance is now cited. | minor |
| BD-001.02 | correctness | The quoted `StackUseRecord` now has `plan_evidence_bundle: Option<Digest>` (I7 §35.4), matching its own I7 note. | minor |
| BD-013 | none | Checked the toy-gate roster, negatives and trust root against §40.5, §41.2 and §47. Nothing stale. | — |
| BD-014 | correctness, deps, tests | Producers register their own rosters in the trust root (BD-021 incl. .14/.15, BD-022, BD-023). BD-014 now consumes those rosters rather than authoring them. Three edges were added so the M0 lint can see them. A lint-scope note was added and the AC gained a test with one registration removed. | major |
| BD-015 | correctness, self-containment, tests | The `StackUseRecord` quote is fixed to `Option<Digest>`, with an I7 note (records are written with `None`; no edge to BD-057). The FQUARRY-REF-532 trigger now matches §35.6. A HEAD-only-resolution test was added. | minor |
| BD-016 | none | The KAT-AGG-16 / KAT-AGG-19 roster, the `Ineligible` native half and the GATE-FA-01 narrow fallback all agree with §39.7 and §45.3. | — |
| BD-022 | correctness, self-containment | Added the I7 GATE-WALL-01 registration sentence ("channel, case kind, input lineage and expected disposition ..."). Input lineage is now in the frozen roster and in the AC. The R1 PLAN-DEFECT note is updated. Nine stale line anchors are fixed. | minor |
| BD-023 | correctness, self-containment | Added `## At a glance`, since the description is 55k characters. Two I7 §32.9 hunks were missing from the quote: REF-601 with the six channels (6 × 20 = 120 pairs), and BD-023 freezing applicability with REF-608 for a disabled class. REF-608 is relabelled from DESIGN to plan text. Five line anchors are fixed. | major |
| BD-025 | correctness, tests | BD-048's GATE-FCST-01 sub-roster receipt is added to the inputs taken from BD-068. The shared-row rule now covers INT-AS-001 and GATE-FCST-01. Added the "rerun on the same cut" rule and the GATE-SCOPE-01 M0 sentence. Line anchors fixed; one AC added. | major |
| BD-044 | correctness, tests | Added the GATE-SCOPE-01 M0 sentence and the GATE-HAUL-02 shared-row requirement (BD-061 and BD-035 sub-roster receipts). Added "collection reruns on the same cut". | minor |
| BD-054 | correctness, self-containment | Fixed four line anchors. KA-AGG-26 is now cited at its home §27.8, with the stipulation at `:8093–8097`. Added open ownership notes for `fquarry-wire::fa_intent` and the `DecisionCard` schema: this bead consumes both, and the slice records `Pending` until an M0 owner lands each (cross-batch). | minor |
| BD-055 | tests | The e2e record now carries `inputs_digest`. The interruption property test now states its generator domain. | minor |
| BD-057 | correctness, tests | Brought the stage row, GATE-VERIFY-04 quote, outline, AC and e2e step to I7's "all 15 BD-021 M0 batteries": the KA/KAT ids plus E020, LP Cases D/E and the MATDB-01, HAUL-01, LOGI-02, TWIN-01 and INT-NUM-001 rosters. Added the *Why* sentence on the six otherwise unreproduced stages. | major |
| BD-064 | correctness | Added the GATE-SCOPE-01 M0 sentence. The step-2 driver commit is now cited as §46.3 plan text, not DESIGN. Stated that this is the single M1 cut. D1 now runs BD-068.01's M1 mode. | minor |
| BD-065 | correctness, tests | All 48 roster line numbers were shifted by 211 lines (plan drift). Added the GATE-HAUL-02 sub-roster rule with a missing-sub-roster negative AC, and "rerun on the same cut". | minor |
| BD-067 | correctness | Added the GATE-SCOPE-01 M0 sentence. D1's M0 instance is relabelled from DESIGN plus PLAN-DEFECT to §36.7 plan text. Quoted the new §46.3 DESIGN paragraph and declared step 1 the single M0 cut. Five line anchors fixed. | minor |
| BD-068 | correctness, tests | Stage row and §46.3 quote are brought to I7: the bootstrap list adds BD-005, plus the standalone clock logs of the BD-018 capture and BD-048. BD-068 now issues BD-048's GATE-FCST-01 sub-roster receipt, replacing the stale "through BD-020" wording. The full §45.1 never-on-fallback list is in place, including the named safety failures of mixed rows. Two roster fallbacks were completed (AUTH-04, SURF-01/02). Line anchors fixed. | major |
| BD-068.01 | correctness, tests, self-containment | Modes take the milestone as a parameter (§46.3). The resolved R1 PLAN-DEFECT is replaced by the plan text, and the §47 clock-bead sentence added. Added the shared-row (sub-roster) rule, BD-048 receipt issuance and the bootstrap list with BD-005. Closing now follows L5 (a BD-013 receipt). Two ACs added: the M1-mode test and the sub-roster negative. Line anchors fixed. | major |

### Dependency edges (added: 3, removed: 0)

| edge | plan text |
|---|---|
| BD-014 (fq-rez) → BD-021 (fq-yeo) | "BD-021 registers it in the trust root before the stage runs (ADR-VERIFY-02, GATE-VERIFY-02 via BD-014)" (§18.8 `:4330–4332`; also §20.8 `:5163–5164`, §22.8 `:6271–6272`; BD-021.15 `h-rayon-roster.toml` §35.7 `:11666`; BD-021.14 TWIN-01 §28.8 `:8506`). The M0 lint ("every stage has a roster or design") can only pass once these registrations exist. |
| BD-014 (fq-rez) → BD-022 (fq-a51) | "BD-022 registers the 16 fixtures ... in the trust root before the stage runs (ADR-VERIFY-02, GATE-VERIFY-02 via BD-014)" (§21.8 `:5781–5783`). |
| BD-014 (fq-rez) → BD-023 (fq-z4r) | "BD-023 freezes each probe's M0 applicability, `exercised` or `disabled`, in BD-013's trust root before the first run" (§32.9). |

`br dep cycles` afterwards: no cycles. Nothing that BD-021, BD-022 or BD-023 depends on reaches BD-014. The beads
that wait on BD-014 are the collectors (BD-067, BD-068, BD-068.01, BD-025, BD-064, BD-065, BD-044) and M1+ beads,
and all of them already wait on those producers.

## PLAN-DEFECT

1. **GATE-VERIFY-02 M0 lint scope.** The rows disagree:
   - §45.3 `:14277` (M0 row, BD-014): "lint: every stage has a roster or design".
   - §47 `:14604`: "every §45.3 stage has a roster or a registered design".
   - §45.3 `:14317` (M1 row, BD-065): "every M1 stage and split M2 design".
   - The M2–M4 rosters and study sizes are fixed only at the M2 split (BD-045; §46.3 `:14547–14549`).

   So at M0, BD-014 cannot hold rosters for M2–M4 stages, and M1 producers have not registered theirs. *Proposed
   fix:* the M0 row reads "every M0 stage has a roster or design, and every later stage key is registered with its
   producer and the milestone at which its design is fixed". BD-014's bead text keeps the plan's wording until then.
2. **§47 BD-014 dependencies omit the roster producers.**
   - §47 `:14604` lists only "BD-013".
   - §18.8, §20.8, §21.8, §22.8, §28.8, §32.9 and §35.7 have BD-021 (and its children), BD-022 and BD-023 register
     their deterministic rosters "before the stage runs (ADR-VERIFY-02, GATE-VERIFY-02 via BD-014)".
   - The M0 lint checks those registrations.

   *Proposed fix:* §47 BD-014 depends on "BD-013; BD-021, BD-022, BD-023 (their registered rosters, which the lint
   checks)". This matches the three edges added here. The alternative is to move the M0 lint run to the collection
   step.
3. **No M0 owner for `fquarry-wire::fa_intent` or the `DecisionCard` schema, yet M0 slices need both.**
   - §36.4 `:11765` lists `fa_intent` in `fquarry-wire` at M0.
   - §36.4 `:11782` puts the DecisionCard schema in `fquarry-core::contract` "during the early milestones".
   - §6.5 `:740–742` runs INT-SLICE-002 ("cash on the FA outbox") and INT-SLICE-004 ("static card") at M0.
   - §47 assigns neither artifact to an M0 bead. BD-003 defers `fa_intent` to "its first FA bead", BD-042.02 (M1)
     claims it, and BD-040 (M1) builds the card schema.

   *Proposed fix:* name the M0 owner of each in §47. One option is BD-016 or a BD-042 M0 slice for the
   FMT-FAINTENT-1 contract, and BD-006 for the card schema. The other is to move those two slice links to M1. Until
   then, BD-054 records `Pending` at those links. These slices are capability rows, so the M0 exit is unaffected.

## Cross-batch notes

- **BD-002.** §34.7 `:11269`: "BD-002 registers the roster". BD-002 should state that it writes the M0 verb roster
  rows into `registries/scope.toml`, whose file, schema and package entries are BD-001.01's. BD-002 reaches
  BD-001.01 through BD-001.
- **BD-048 and BD-020 (GATE-FCST-01).**
  - §45.3 DESIGN `:14248–14253`: "BD-068 issues the BD-048 receipt, since BD-048 precedes BD-013".
  - BD-048 and BD-020 should say the stage has one key and one verdict over two sub-rosters (BD-048's Day-1 roster,
    BD-020's import and controls).
  - BD-048's receipt comes from BD-068, not "through BD-020". BD-068 and BD-068.01 were changed to match.
- **BD-010 and BD-011 (INT-AS-001 M0), BD-061 and BD-035 (GATE-HAUL-02 M1).** Each should describe its own
  sub-roster under the same §45.3 DESIGN rule. BD-068.01, BD-065, BD-025 and BD-044 now check one receipt per
  sub-roster.
- **BD-021, BD-021.14 and BD-021.15.** BD-014 now depends on BD-021. Do not add any edge from BD-021 or its children
  to BD-014, because it would close a cycle. If a battery needs `tools/oc/`, log it instead.
- **BD-003, BD-042.02, BD-006 and BD-040.** See PLAN-DEFECT 3. BD-054 now names the open ownership of
  `fquarry-wire::fa_intent` and the `DecisionCard` schema. This is the third consumer of the BD-006/BD-040 schema
  question that round 1 raised; this one is at M0.
- **BD-018.01 and BD-048 (clock beads).** §47 `:14563–14565` now says "So do the two standalone clock beads, the
  BD-018 capture and BD-048". Their smoke-log ACs should say BD-068 checks the logs (with no early credit), as
  BD-068 and BD-068.01 now do.

BEADS R2 3b DONE beads=19 changed=17 split_children=0 edges_added=3 edges_removed=0 plan_defects=3
