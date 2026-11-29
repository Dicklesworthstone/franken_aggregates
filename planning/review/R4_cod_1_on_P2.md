# R4 review of P2 · cod_1

## Summary table

| Change | Part:§ | Kind (correctness/seam/implementability/ergonomics/over-reach/value) | Severity (structural/major/minor) | One line |
|---|---|---|---|---|
| R4-cod_1-01 | P2:§8.7 | correctness | major | Contain an invalid claim at its source and at every affected decision or projection. |
| R4-cod_1-02 | P2:§12.4–§12.6 | seam | major | Route exit-9 recovery to the original Sim occurrence, gym request or FA posting slot. |

P2 is ready for integration after these two fixes.

## Changes

### R4-cod_1-01 · Contain failed claims before they reach a decision

`KILL-CLAIM-1` only disables a renderer. `ADR-CLAIM-02` computes class and state at the consuming boundary,
and §8.4 projects `Claim<T>` for kernels there. If that boundary upgrades an unverified lot claim, switching off the
card still leaves the upgrade available to a Sim decision or a derived export. `INV-CLAIM-1` and §42.1 require the
containment to follow the affected evidence and the narrowed status to reach DecisionCards. Block the failed claim
and its dependents at consumption. A separately verified state-and-provenance view remains available under the
current grant. Exercise containment with an unsupported upgrade before rendering and one unaffected control.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -180,8 +180,12 @@
   linked 23-st revision for 48 st. Summing both versions to 73 st refuses with `FQUARRY-REF-101` (exit 3).
   An unresolved alias returns a degraded partial or bounded result (exit 4 with `DegradeReason`).
   Both stages close on independent verification (§45.3, ADJ-R1-2/3).
-- **KILL-CLAIM-1.** One leaked value or unsupported upgrade disables the affected renderer. Serve state and
-  visible provenance only through `claim show` and `claim explain` until positive and negative controls pass.
+- **KILL-CLAIM-1.** One leaked value or unsupported upgrade disables the implicated path. Block failed claims
+  and their affected derivatives from decision admission and release, including cached projections. Serve state
+  and visible provenance through `claim show` and `claim explain` only on an independently verified fallback.
+  Inject an upgrade before rendering and verify that disabling the renderer leaves the claim barred at the
+  decision boundary and from derived exports. Require one unaffected claim to remain usable. Restore the failed
+  path only after independently passing the applicable gate under a fresh registration (§42.1).
 - **OPEN-CLAIM-1.** Evidence lead with quality staff, M1. Register site/lot absence sensitivity and expiry plus
   seed UU reference classes. Default to A0/A1/A4 as supported and probability-free flip margins.
 
@@ -1074,7 +1078,7 @@
 FQUARRY-REF-202 | UU requirement unsatisfied, exit 3 | §8.6
 FQUARRY-REF-203 | Eligible observations conflict or are stale, exit 6 | §8.6
 GATE-CLAIM-01 | M0 world, family, absence and population fixtures. M1 signed-trace claim audit | §8.7
-KILL-CLAIM-1 | Remove failed renderer and retain state and visible lineage | §8.7
+KILL-CLAIM-1 | Withhold failed claims and affected derivatives from decisions and release | §8.7
 OPEN-CLAIM-1 | Site and lot detection rules and seed UU reference classes | §8.7
 ADR-CORE-01 | Quantities carry typed bases and registered conversion cards | §9.3
 ADR-CORE-02 | Exact money and explicit freight attribution at settlement | §9.3
```

### R4-cod_1-02 · Recover an unknown outcome through its owning route

The common exit table in §12.4 directs every exit 9 to a Sim occurrence, and its register gloss repeats that
identity. The parser can accept a syntactically valid command that still queries the wrong state machine.
§33.7 owns `310` on `OccurrenceId`, §32.7 owns `606` on the caller-known confirmation request, and §39.6 owns
`508` on the FA posting slot. Appendix I.1 already requires the owning route and original identity. Encode that
rule in `G-NEXT-1` and exercise it at each route's existing `GATE-SURF-02` stage. In particular, an authorized
M1 gym confirmation's unknown-admission reply must resolve the same request through `gym confirm status`.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -818,10 +818,10 @@
 | 6 | Conflict or stale basis | Observe current state, then prepare a fresh proposal if warranted |
 | 7 | Safety or authorization denial | Use the permitted analysis or named escalation path |
 | 8 | Verification failure | Inspect the verifier's evidence or regenerate a qualified artifact |
-| 9 | Outcome unknown after a possible commit | Query the same occurrence until authoritative status is known |
-
-Exit 1 is unassigned. A partial query may return an `Indeterminate` claim with exit 4. Exit 9 is a commit
-ambiguity, never an epistemic state. The FA subprocess maps its own outcomes through §39.
+| 9 | Durable outcome unknown | Query the owning route on the original occurrence, request or posting slot |
+
+Exit 1 is unassigned. A partial query may return an `Indeterminate` claim with exit 4. Exit 9 represents
+an uncertain durable action commit (§33), gym confirmation admission (§32), or FA posting outcome (§39).
 
 ### 12.5 Invariants, guards and refusals
 
@@ -829,9 +829,10 @@
   fields on all paths. Error formatting follows the same no-claim and access rules as success.
 - **INV-SURF-2.** **G-NOCLAIM-1** blocks wording that asserts unsupported assurance, power, observed
   counterfactuals or authorization. Provenance and certified scope survive text, JSON and derived export.
-- **INV-SURF-3.** **G-NEXT-1** resolves suggested argv against the same visibility and verb registry. After
-  exit 9 its actionable command is an exact status query, never a fresh mutation. The receiving process must
-  enforce its own guard even when a suggestion was valid at issue time.
+- **INV-SURF-3.** **G-NEXT-1** resolves suggested argv against the same visibility and verb registry. For
+  exit 9, emit only the owning route's authorized read-side query on the original identity. Use
+  `fquarry action status --occurrence ID` for 310 (§33), `fquarry gym confirm status --request ID` for 606 (§32),
+  and `fquarry acct reconcile --slot ID --json` for 508 (§39). The receiving process enforces its own guard.
 
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
@@ -857,8 +858,10 @@
   strings for `i128::MAX+1`, `i128::MIN-1`, `-1` as `u128`, `u128::MAX+1`, `den="0"`, `{"num":"2","den":"4"}` and
   non-canonical `{"num":"0","den":"2"}` (ADR-VERIFY-02). Repeat exact-number conformance across M1 CLI
   (`WP-19/BD-043`), M2 MCP (`WP-22/BD-045`) and DecisionCard (`WP-24/BD-045`), and M3 TUI (`WP-25/BD-046`)
-  `GATE-SURF-02` exit stages. An envelope, effect or scope failure moves the date (§45.1, §45.3). WP-24 can
-  close on independently verified descriptive views only for a decision-evidence shortfall.
+  `GATE-SURF-02` exit stages. For each admitted exit-9 route, parse and issue the emitted read-side command
+  under the fixture grant and verify that it resolves the original identity. Reject a wrong route or substituted
+  identity in the recovery projection. An envelope, effect or scope failure moves the date (§45.1, §45.3).
+  WP-24 can close on independently verified descriptive views only for a decision-evidence shortfall.
 - **KILL-SURF-WIRE.** A mismatch or leakage disables the affected projection. Fall back to CLI with verified
   structured reads and scoped dispositions. Quarantine the implicated release artifacts before requalification.
 - **OPEN-SURF-1.** Surface owner and lead, M0. Ratify the provisional sixth field in the release schema.
@@ -1129,7 +1132,7 @@
 FMT-ENV-1 | Versioned envelope with exact integer strings, typed refusals and scoped recovery | §12.4
 INV-SURF-1 | All envelopes satisfy schema, flags and status-to-exit agreement | §12.5
 INV-SURF-2 | Wording and exports respect claim ceilings and visible lineage | §12.5
-INV-SURF-3 | Recovery commands remain scoped and preserve occurrence identity | §12.5
+INV-SURF-3 | Recovery commands preserve scope and the owning route’s original identity | §12.5
 G-ENV-1 | Check envelope version, status, flags and compatible fields | §12.5
 G-NOCLAIM-1 | Refuse unsupported assurance wording and outputs | §12.5
 G-NEXT-1 | Validate each remedy argv against role and world | §12.5
```

## Checked and fine

Recomputed the 50/48/73 st counted-population fixture, the exact 21.77243376 t conversion, the $17/st and $22/st
ASP values and the −$280,000 contribution change. The dated route-certificate scopes preserve each predicate,
and both Bridge Table rounding examples match ADJ-R1-1. Verified the ledger-independent Day-1 commitment and
import seam, the −.12/+.33 Brier and −.10 cohort checks, the 80/76 calibration cutoffs, and the 47-items/month
DOT sensitivity. The exact wire arithmetic, stable exogenous draw key, and P2 stage treatments in §45.3 agree
with their consumers. Draft assembly found all 48 sections and 10 appendices. The surface audit had zero findings.
