# Bead polish R3, batch T5: end of M1 and both milestone close sequences

This pass covered 20 beads in implementation order. For each bead it folded the history sections in, checked the bead against the plan as reassembled at I8 (16,390 lines), ran a cold-start read, and checked that every bead the bead depends on actually produces what it says.

How each change was checked:
- Every write was applied with `br update ... --lock-timeout 60000` under `RUST_LOG=error`, read back and compared. No status changed; all 20 beads are still `open`.
- Every quoted blockquote sentence was checked as verbatim against the current plan, and every fully quoted range was checked for missing sentences.
- Every reachability claim was checked by walking the blocking edges in `br`.

## Beads

| bead | changes (correctness / self-containment / outline / split / deps / tests / none) | one line | severity (major / minor) |
|---|---|---|---|
| BD-035 (fq-j8c) | correctness / self-containment / outline / tests | Folded the I8 and "Sequencing notes (R1-C)" sections. Owner of `action status` fixed to BD-010 (§34.7 M0 roster); it had said BD-049.01. GATE-MKT-01 quote (§21.8, 5845–5848) and §20.4 DESIGN quote (4865–4866) refreshed to the current plan. About 20 line refs refreshed. Verb-row owner and remedy-route owners stated. Ownership section added. +1 AC. | major |
| BD-037.02 (fq-vlk) | correctness / self-containment | Folded the I8 section and the R1/R2 provenance notes. `TripTrace` owner corrected to BD-035.01. Ownership section added. | minor |
| BD-037 (fq-ktb) | correctness / deps / self-containment | Folded "Split (polish R1)". Restored the §32.9 quote, which lacked the I8 DESIGN sentence that freezes M1 route applicability (10240–10245). Stated that the §47 BD-020 dependency is carried by BD-037.01, and corrected the deps listed for that child. Ownership section added. | major |
| BD-038 (fq-1an) | correctness / self-containment / tests | Folded the I8 section into step 1, which now quotes the §32.9 M1 DESIGN and its *Why*, plus five inline R1/R2 notes. §32.9 quote restored. AC item 2 now anchored to "§32.9 M1 DESIGN". Ownership section added. | major |
| BD-039 (fq-9wx) | correctness / self-containment / deps | Folded the I8 section and "Polish R2 owners". Ownership of the §11.7 specs, `ClaimFamilySpec`, `SpendEntry` and the exact-binomial helper now quotes §11.4 DESIGN (1510–1515). "Gate text above" corrected to "below". Added a line for what is reached through BD-037. Ownership section added. | minor |
| BD-040 (fq-ah3) | correctness / self-containment / tests | Folded the I8 section and the R1/R2 DecisionCard ownership narrative. The §27.4 DESIGN quote was from before I8; replaced with plan 8003–8013, which includes the BD-006/BD-040/BD-036 owner sentences and the *Why*. §32.9 quote restored. The M1 row and binding for `decision inspect` given a DESIGN owner (PLAN-DEFECT R3-T5-1). +1 AC. Ownership section added. | major |
| BD-041 (fq-c1m) | correctness / self-containment | Folded the I8, "Split (polish R1)" and "Six-link ownership (polish R2)" sections. Quoted the §6.2 Track 1 exit and the receipt DESIGN (657–662). BD-035's note replaced by the §20.8 sentence. Roles corrected: BD-064 measures scope and BD-065 collects receipts. §32.9 quote restored. Ownership section added. | major |
| BD-043.01 (fq-h4o) | correctness / deps / self-containment / tests | Folded the I8 section and the R1/R2 notes. The §34.8 quote (11414–11428: live `action simulate` from M1, and an absence check on a verb above the milestone) and the §12.6 quote (1945–1969: route roster fixed before the run) were from before I8; both refreshed. The roster rule is applied in step 1. §34.7 M1 roster quoted. +2 edges to the twin route owners. +1 AC. Capability-owned routes handled as in PLAN-DEFECT R3-T5-2. | major |
| BD-043 (fq-oh5) | correctness / deps | Folded the I8 and "Split (polish R1)" sections. The full §34.8 quote (11368–11461) was from before I8; refreshed. Task route owners taken from §34.7, and the open "R2-2" gap removed. +1 edge BD-043 → BD-059 (§47 row). Ownership section added. | major |
| BD-055 (fq-y8d) | correctness / self-containment | Folded the I8 section: the type owners moved to step 2, with the §27.4 "add no second definition" quote. Two generator notes were formatted as plan blockquotes; now plain text. Owners named for `decision inspect` and `evidence request`. Ownership section added. | minor |
| BD-062 (fq-hcx) | correctness / self-containment | Folded the "Polish R2 owner note"; the verbs now cite the §34.7 M1 roster. Type ownership quotes §25.4 "DESIGN (type owners)" (7195). `ExpectedRecognitionOrBlocker` and `RawAccountingBundleRef` stated as this bead's (DESIGN). Path to BD-046.03 corrected. Reach to the §47 dependency BD-021 stated. Ownership section added. | minor |
| BD-063 (fq-itg) | correctness / self-containment | Folded the I8 section's three items into the ownership bullets, quoting §34.7, §13.4 and §13.7 DESIGN (2380–2382). Folded the R1/R2 notes. Two stale line refs fixed (15688 → 15816, 11161 → 11234). Added a short Ownership section. | minor |
| BD-066 (fq-ohm) | correctness / self-containment | Folded the I7 section and the "(I7, DESIGN)" notes. Four stale §35.4/§35.7 line refs refreshed. Stated that BD-066 lands before BD-013 and closes on its receipt (§47 L5). Ownership section added. | minor |
| BD-068.01 (fq-ia2) | correctness / self-containment | Folded the R1-B2 and I7 provenance notes. Nine stale line refs refreshed. M0 roster checked against the §45.3 M0 rows: 47 rows (40 exit, 6 capability, 1 monitor) and the six narrow or mixed rows. Ownership section added. | minor |
| BD-067 (fq-7hj) | correctness / self-containment | Folded the R1-B2 and I7 notes and the generator's "Non-bead prerequisite" line; the §47 row is now quoted and the 22 producers are listed. Seven stale line refs refreshed. Ownership section added. | minor |
| BD-068 (fq-nt6) | correctness / self-containment | Folded the R1-B2 and I7 notes. Eight stale line refs refreshed. In the roster's Treatment column, five rows (GATE-LIC-01, GATE-DATA-01, GATE-DATA-03, GATE-FCST-01, GATE-LEDGER-03) had lost the parenthetical part of their §45.3 Fallback text; restored. Ownership section added. | minor |
| BD-025 (fq-s3o) | correctness / self-containment | §47 row quoted with the producer set. Six stale line refs refreshed (§46.3, §45.1, §6.6, §45.2). Ownership section added. | minor |
| BD-064 (fq-vfy) | correctness / self-containment / outline / tests | Folded the I8 section. The DESIGN fallback ("this bead adds the scope.toml entry") contradicted §34.7, where each owner writes its own M1 binding; it is now limited to the `packages`/`required_exit_stages` entry. Step 6 added: the §34.7 roster check (every remedy resolves; a verb above M1 exits 2 with 492). §34.7 quoted. +1 AC. Ownership section added. | major |
| BD-065 (fq-byo) | correctness / self-containment | Folded the I8 section (PX-AGG-21 moved to step 7, quoting §21.8 at 5846) and the R1/R2 notes. All 48 plan-line refs in the roster refreshed (+112), each checked by script against the plan row's gate and bead. Split-producer list completed: 11 producers, where it had listed only batch D. Ownership section added. | minor |
| BD-044 (fq-7md) | self-containment | §47 row quoted with the producer set. §45.2 M1 TARGET anchored (14340). Ownership section added. | minor |

## Edges

`br dep cycles` was run after every change and reported no cycles each time.

| op | edge | plan text |
|---|---|---|
| add | BD-043.01 → BD-051.01 (fq-h4o → fq-9nk) | §45.3 M1 GATE-SURF-02 row (14461): "every active M1 route". §34.7 (11357) makes BD-051.01 the owner of the `twin` routes. BD-051 is an M1 exit producer (14464–14465), and nothing else reached it from the conformance suite. |
| add | BD-043.01 → BD-051.02 (fq-h4o → fq-95q) | Same rows; §34.7 (11358): BD-051.02 owns `twin bound` and `twin world-seed`. |
| add, then remove | BD-043.01 → BD-053 (fq-h4o → fq-y6p) | Removed. BD-053 produces the M1 capability row GATE-GEO-04 (14425), and the edge made BD-064, BD-065 and the M1 exit GATE-SURF-02 wait on it. §46.3 (14655): "Neither collector waits for optional qualification." See PLAN-DEFECT R3-T5-2. |
| add, then remove | BD-043.01 → BD-063 (fq-h4o → fq-itg) | Removed for the same reason: GATE-SURF-03 is an M1 capability row (14471). |
| add | BD-043 → BD-059 (fq-oh5 → fq-rqg) | §47 BD-043 row (14748): "BD-024, BD-041, BD-059". The bead reached only the child BD-059.01. |

## PLAN-DEFECT

1. **R3-T5-1: the M1 verb roster names no owner for `decision inspect`.**
   - **Where:** §34.7 "DESIGN (M1 verb roster, ADR-SCOPE-02)" (plan lines 11346–11364) lists the owners of each M1 route. It does not list `fquarry decision inspect --card <ref> [--as-of <cut>]`, which is defined in §27.7 (8212) and in the §32.8 gym verb table (10154).
   - **Why it matters at M1:** two M1 beads read cards through this route: the GATE-DEC-01 cohort (BD-040, §27.8) and the live INT-SLICE-004 card (BD-055, §6.5).
   - **Why the fallback rule doesn't settle it:** "Any other M1 route is wired by the bead of the work package that owns its home section" picks WP-16, the §32 home. WP-16 has several beads (BD-036, BD-037.0x, BD-038, BD-039, BD-040, BD-060), so the rule names no single bead. WP-24 ("card verbs under GATE-SURF-02", 14601) is M2.
   - **Bead-side DESIGN:** BD-040 writes the row and the M1 binding. BD-055 reuses the route, and BD-045.05 serves it through `fquarry-decide` at M2.
   - **Proposed fix:** add "BD-040 (WP-16): `decision inspect` (§27.7; the §32.8 gym-scoped alias)" to the §34.7 M1 owner list.

2. **R3-T5-2: GATE-SURF-02 at M1 does not say how it covers routes owned by capability beads.**
   - **The conflict:**
     - The M1 GATE-SURF-02 row (14461) and the §34.8 table say "Every active M1 route".
     - Two of the §34.7 M1 route owners produce only capability rows: BD-053 (`geo`, GATE-GEO-04 at 14425) and BD-063 (`site cockpit`, GATE-SURF-03 at 14471).
     - §46.3 (14655) says "Neither collector waits for optional qualification". An M1 exit that depends on those two beads would make BD-064 and BD-065 wait on them.
   - **What the plan leaves open:** whether the conformance suite (BD-043.01) waits for those routes, and how a capability route that is bound after the suite runs gets its conformance evidence.
   - **A gap in §47:** the BD-043 row (14748) lists BD-024, BD-041 and BD-059 but not BD-051. BD-051 owns the `twin` routes (through BD-051.01 and BD-051.02) and is an M1 exit producer.
   - **Bead-side DESIGN:**
     - Added edges BD-043.01 → BD-051.01 and BD-043.01 → BD-051.02.
     - No edge to BD-053 or BD-063.
     - BD-043.01 covers the `geo` and `site cockpit` routes if they are bound at its build. Otherwise its roster records each as not active at that build, naming the owner.
   - **Proposed fix:**
     - Add BD-051 to the §47 BD-043 row.
     - In §34.8 or §46.3, state that a capability bead whose M1 route is bound after the GATE-SURF-02 M1 run reruns the BD-043.01 suite on that route as part of its own disposition, or leaves the route unbound at M1.

## Cross-batch notes

- **BD-045.05 (fq-ryn):** it lists `fquarry decision inspect` among its §27.7 verbs. Under R3-T5-1, the M1 `registries/verbs.toml` row and the M1 `scope.toml` binding for this route are BD-040's (DESIGN). BD-045.05 should add only the M2 binding and the `fquarry-decide` serving, not a second row.
- **BD-053 (fq-y6p):** its `geo show`, `geo explain` and `geo verify` M1 routes get GATE-SURF-02 M1 conformance only if they are bound at BD-043.01's build (R3-T5-2). Its acceptance criteria may need to say so, or to carry a conformance rerun on its routes.
- **BD-051.01 (fq-9nk) and BD-051.02 (fq-95q):** both now block BD-043.01 (the GATE-SURF-02 M1 conformance suite). Their consumer lists could name BD-043.01.

## Summary

BEADS R3 T5 DONE beads=20 changed=20 split_children=0 edges_added=5 edges_removed=2 plan_defects=2 history_sections_folded=19

Two of the five added edges, BD-043.01 → BD-053 and BD-043.01 → BD-063, were removed again within this pass. The net change is three new blocking edges.
