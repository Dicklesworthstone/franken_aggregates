# Round 2 surface seam audit by cod_1

Scope is every `planning/plan_parts/P*.md`, plus `GEN_registers.md` as a refusal projection.
P5 §34 and the owning verb sections are the documented argv contracts. An omitted unbracketed
selector or explicit mode is a documentation finding, pending an executable schema or a documented
default. Bracketed options, policy aliases and namespace mentions are handled separately. P5 §34.3
specifies a future machine-readable registry. This run checks the written contract and cannot establish
parser behavior or undocumented defaults.
Appendix I is generated at assembly. Its marker and the generated refusal projection do not
constitute separate owners. Automated meaning checks compare projected definitions, explicit kind names
and the exit-9 distinction between uncertain commit and known settlement. Free-form text still needs review.

Scanned 19 parts, 372 CLI entries including home forms and references, 133 documented command paths, 547 refusal entries and 493 exit mentions.
Checked 112 refusal owner rows against 112 projection rows and their citations.
Excluded 3 explicit prohibitions or rejection fixtures for exit 1.
The input snapshot fingerprint is `75784e8f6b6872a527a8a3c98907d2229657249dac8cd7c1c4ec2f3351383969`. Source locations are relative to `planning/plan_parts/`.

## Results

| Check | Findings |
|---|---:|
| undefined command | 0 |
| bare command group default absent | 1 |
| divergent homes | 3 |
| flags absent from home | 4 |
| missing documented arguments | 13 |
| undefined refusal | 0 |
| duplicate refusal definition | 0 |
| duplicate home refusal row | 0 |
| refusal exit mismatch | 0 |
| refusal kind mismatch | 0 |
| refusal meaning drift | 1 |
| invalid local exit | 0 |

## Findings

| Finding | Category | Severity | Contract or comparison | Proposed change |
|---|---|---|---|---|
| surface-01 | bare command group default absent | major | `robot-docs` | Use `fquarry robot-docs tour` in P6A.md §§35.6 and 36.6. P5.md §34.7 defines that argv and its scoped result. |
| surface-02 | divergent homes | major | `aggdb compile-pack (flags)` | In P6A.md §37.6, label `--check-parity` as the bridge workflow and point to the complete argv in P3A.md §18.7. |
| surface-03 | divergent homes | major | `aggdb query (flags)` | In P6A.md §37.6, label producer/material/program as one form and point to P3A.md §18.7 for both query forms. |
| surface-04 | divergent homes | major | `forecast lanes (flags)` | Add the optional `--show-power` form from P2.md §11.6 to the P5.md §32.8 projection, subject to the same visibility check. |
| surface-05 | flags absent from home | major | `claim explain (--show-flip)` | List the optional `--show-flip` flag in P5.md §34.7 and include the P2.md §8.6 refusal remedy in the argv parity check. |
| surface-06 | flags absent from home | major | `twin balance (--legal-only)` | Fix P4.md to use an admitted form, or declare and test the alternative in the owning section. |
| surface-07 | flags absent from home | major | `twin coverage (--show-unverified)` | Fix P4.md to use an admitted form, or declare and test the alternative in the owning section. |
| surface-08 | flags absent from home | major | `twin rollup (--native-basis, --show-exclusions)` | Fix P4.md to use an admitted form, or declare and test the alternative in the owning section. |
| surface-09 | missing documented arguments | major | `acct close (--as-of)` | Pass the authorized close cut explicitly in P3C.md and P6A.md. For stale preparation, resolve the new cut before issuing the follow-up. |
| surface-10 | missing documented arguments | major | `corpus audit (--manifest)` | In P4.md, pass the authorized manifest alongside the doctrine. If the manifest itself is unavailable, expose that prerequisite through the remedy. |
| surface-11 | missing documented arguments | major | `desk brief (--as-of)` | Pass the admitted decision cut explicitly in P3C.md and P5.md. |
| surface-12 | missing documented arguments | major | `logistics lane (--as-of)` | Supply the documented inputs in P3B.md or explicitly document the authorized defaults in the home. |
| surface-13 | missing documented arguments | major | `maintenance inspect (--as-of)` | Supply the documented inputs in P3B.md or explicitly document the authorized defaults in the home. |
| surface-14 | missing documented arguments | major | `market compare-actions (--as-of, --baseline, --candidate)` | In P3B.md, bind the remedy to the baseline, candidate and cut when visible. If a selector is missing, request it before rendering the comparison command. |
| surface-15 | missing documented arguments | major | `market cost-floor (--window)` | Supply the documented inputs in P3B.md or explicitly document the authorized defaults in the home. |
| surface-16 | missing documented arguments | major | `quality evaluate-use (--cut, --ship-at)` | Supply the documented inputs in P6A.md or explicitly document the authorized defaults in the home. |
| surface-17 | missing documented arguments | major | `twin balance (--quarter, --scenario, --support)` | Supply the documented inputs in P4.md or explicitly document the authorized defaults in the home. |
| surface-18 | missing documented arguments | major | `twin bound (--baseline, --known-at, --loss-budget)` | In P4.md §31.7, give the case-scoped information-cut and proof-gap reads their own documented argv. Supply the full selectors for bound computation. |
| surface-19 | missing documented arguments | major | `twin coverage (--as-of, --known-at, --product, --use)` | Supply the documented inputs in P4.md or explicitly document the authorized defaults in the home. |
| surface-20 | missing documented arguments | major | `twin resolve (--as-of, --known-at)` | Supply the documented inputs in P4.md or explicitly document the authorized defaults in the home. |
| surface-21 | missing documented arguments | major | `twin rollup (--known-at, --support, --vintage)` | Supply the documented inputs in P4.md or explicitly document the authorized defaults in the home. |
| surface-22 | refusal meaning drift | major | `FQUARRY-REF-310` | Narrow P3B.md to a possibly committed action whose disposition is unverified. Keep an independently known unsettled transaction in its normal settlement state. |

## Line evidence

### surface-01 — robot-docs

- Use `P6A.md:151` · `| FQUARRY-REF-531 | 4 | Optional closure, oracle or worker unavailable before dispatch | 'fquarry robot-docs' |`
- Use `P6A.md:347` · `| FQUARRY-REF-533 | 4 | Verb or integration milestone unavailable | 'fquarry robot-docs' |`
- Contract `P5.md:1121` · `### 34.7 Verbs, triage and projections`
- Contract `P6A.md:157` · `'fquarry robot-docs' exposes admitted verbs and permitted next actions. 'fquarry action status --occurrence ID'`

### surface-02 — aggdb compile-pack (flags)

- Use `P6A.md:532` · `source or derived class, axes, scoped evidence locator and next action. 'aggdb compile-pack --manifest PATH`
- Contract `P3A.md:1239` · `fquarry aggdb compile-pack --manifest PATH (--validate|--check-parity) --json`

### surface-03 — aggdb query (flags)

- Use `P6A.md:531` · `'fquarry aggdb query --producer CODE --material CODE --program KEY --json' returns the exact selection,`
- Contract `P3A.md:1240` · `fquarry aggdb query --producer CODE --material CODE --program KEY --json`
- Contract `P3A.md:1241` · `fquarry aggdb query --property KEY (--list-methods|--raw-only) --json`

### surface-04 — forecast lanes (flags)

- Use `P5.md:320` · `| 'fquarry forecast lanes --json' | Reality, scope, roster, available contracts and effective information. |`
- Contract `P2.md:617` · `permitted discovery results (§33). 'show --opportunity ID', 'score --lane L --author A' and 'lanes --show-power'`

### surface-05 — claim explain (--show-flip)

- Use `P2.md:150` · `| FQUARRY-REF-202 | 3 | Missing UU term or reference class | 'fquarry claim explain --ref ID --show-flip' |`
- Use `P2.md:154` · `flip margin on the compact card. 'fquarry claim explain --ref ID [--show-flip]' identifies limiting inputs and`
- Contract `P5.md:1133` · `| 'fquarry claim explain --ref <id>' | Cut, lineage and basis of an authorized claim. |`

### surface-06 — twin balance (--legal-only)

- Use `P4.md:667` · `- For 454 use 'fquarry twin balance --metro DFW --legal-only'.`
- Contract `P4.md:680` · `- 'fquarry twin balance --metro DFW --quarter <quarter> --support <grain> --scenario <id> --show-residuals'`

### surface-07 — twin coverage (--show-unverified)

- Use `P4.md:666` · `- For 453 use 'fquarry twin coverage --metro DFW --show-unverified'.`
- Contract `P4.md:677` · `- 'fquarry twin coverage --metro DFW --product <id> --use <id> --as-of <date> --known-at <instant>' reports`

### surface-08 — twin rollup (--native-basis, --show-exclusions)

- Use `P4.md:375` · `- For 452 use 'fquarry twin rollup --series <id> --native-basis --show-exclusions'.`
- Contract `P4.md:384` · `- 'fquarry twin rollup --series <id> --support <grain> --vintage <id> --known-at <instant>' returns a typed`

### surface-09 — acct close (--as-of)

- Use `P3C.md:617` · `| FQUARRY-REF-438 | 4 | Cost, cutoff or tax basis incomplete | 'fquarry acct close --period <period> --explain' |`
- Use `P3C.md:619` · `| FQUARRY-REF-302 (§33) | 6 | Preparation cut stale | 'fquarry acct close --period <period> --explain' |`
- Use `P6A.md:752` · `| FQUARRY-REF-502 | 3 | Exit 3, accounting law or feed cap | 'fquarry acct close --period PERIOD --explain' |`
- Contract `P3C.md:627` · `- 'fquarry acct close --period <period> --as-of <cut> --explain' shows expected effects and blockers.`
- Contract `P6A.md:765` · `'acct close --period PERIOD --as-of CUT --explain' and 'acct verify --close REF' expose effects, blockers and`

### surface-10 — corpus audit (--manifest)

- Use `P4.md:376` · `- For 270 use 'fquarry corpus audit --require-noncircular' before any physical-output gate.`
- Use `P4.md:389` · `- 'fquarry corpus audit --require-noncircular' and the §11 'forecast register', 'forecast resolve' and`
- Contract `P6B.md:456` · `fquarry corpus audit --manifest <p> [--require-noncircular] [--check-absences]`

### surface-11 — desk brief (--as-of)

- Use `P3C.md:1127` · `| FQUARRY-REF-303 (§33) | 7 | Required mandate or signatory unavailable | 'fquarry desk brief' |`
- Use `P5.md:858` · `| FQUARRY-REF-303 'MandateUnavailable' | 7 | 'fquarry desk brief' for the charter and permitted escalation. |`
- Contract `P5.md:875` · `| 'fquarry desk brief --as-of <cut>' | Mandate path, scoped resources and obligations, next review, fallback. |`

### surface-12 — logistics lane (--as-of)

- Use `P3B.md:1219` · `| FQUARRY-REF-434 | 4 | Unproved right, handling or headroom | 'fquarry logistics lane --id ID' |`
- Contract `P3B.md:1227` · `fquarry logistics lane --id ID --as-of TIME --show-assessments --json`

### surface-13 — maintenance inspect (--as-of)

- Use `P3B.md:194` · `| FQUARRY-REF-430 | 4 | Unmatched condition, meter or denominator | 'fquarry maintenance inspect --asset ID' |`
- Use `P3B.md:195` · `| FQUARRY-REF-431 | 3 | Wear limit, bad window or missing parts | 'fquarry maintenance inspect --asset ID' |`
- Contract `P3B.md:205` · `fquarry maintenance inspect --asset ID --as-of TIME --json`

### surface-14 — market compare-actions (--as-of, --baseline, --candidate)

- Use `P3B.md:885` · `| FQUARRY-REF-705 | 4 | Unsupported response or share claim | 'fquarry market compare-actions --explain' |`
- Contract `P3B.md:897` · `fquarry market compare-actions --baseline ID --candidate ID --as-of TIME --explain --json`

### surface-15 — market cost-floor (--window)

- Use `P3B.md:883` · `| FQUARRY-REF-703 | 3 | Sim quote below admitted own-side floor | 'fquarry market cost-floor --offer ID' |`
- Contract `P3B.md:898` · `fquarry market cost-floor --offer ID --window WINDOW --json`

### surface-16 — quality evaluate-use (--cut, --ship-at)

- Use `P6A.md:525` · `| FQUARRY-REF-210 | 3 | Colour exceeds 'Estimated' | 'fquarry quality evaluate-use --lot ID --spec ID' |`
- Contract `P3A.md:1235` · `fquarry quality evaluate-use --lot ID --spec ID --ship-at TIME [--project ID] --cut DIGEST --json`

### surface-17 — twin balance (--quarter, --scenario, --support)

- Use `P4.md:667` · `- For 454 use 'fquarry twin balance --metro DFW --legal-only'.`
- Use `P4.md:668` · `- For 455 use 'fquarry twin balance --metro DFW --show-residuals'.`
- Contract `P4.md:680` · `- 'fquarry twin balance --metro DFW --quarter <quarter> --support <grain> --scenario <id> --show-residuals'`

### surface-18 — twin bound (--baseline, --known-at, --loss-budget)

- Use `P4.md:908` · `- For 456 use 'fquarry twin bound --case <id> --show-information-cut'.`
- Use `P4.md:909` · `- For 457 use 'fquarry twin bound --case <id> --show-proof-gaps'.`
- Contract `P4.md:919` · `- 'fquarry twin bound --case <id> --baseline <policy> --loss-budget <amount> --known-at <instant>' returns`

### surface-19 — twin coverage (--as-of, --known-at, --product, --use)

- Use `P4.md:666` · `- For 453 use 'fquarry twin coverage --metro DFW --show-unverified'.`
- Contract `P4.md:677` · `- 'fquarry twin coverage --metro DFW --product <id> --use <id> --as-of <date> --known-at <instant>' reports`

### surface-20 — twin resolve (--as-of, --known-at)

- Use `P4.md:153` · `- For 450 use 'fquarry twin resolve --site <id> --show-alternatives'.`
- Contract `P4.md:164` · `- 'fquarry twin resolve --site <id> --as-of <date> --known-at <instant> --show-alternatives' returns graded`

### surface-21 — twin rollup (--known-at, --support, --vintage)

- Use `P4.md:375` · `- For 452 use 'fquarry twin rollup --series <id> --native-basis --show-exclusions'.`
- Contract `P4.md:384` · `- 'fquarry twin rollup --series <id> --support <grain> --vintage <id> --known-at <instant>' returns a typed`

### surface-22 — FQUARRY-REF-310

- Use `P3B.md:514` · `| FQUARRY-REF-310 | 9 | Unsettled effect outcome (§33) | 'fquarry action status --occurrence ID' |`
- Contract `P5.md:865` · `| FQUARRY-REF-310 'CommitStatusUnavailable' | 9 | 'fquarry action status --occurrence <id>' on the same cell. |`
- Contract `P5.md:1305` · `FQUARRY-REF-310 | Exit 9, Sim-local commit status unavailable | §33.7`

## Rerun

`python3 -I planning/tools/audit_surface.py` returns exit 3 on findings. Use `--format json` for the extracted entries and `--format markdown` to regenerate this report.

An independent text scan matched all 547 full refusal citations and all 334 lines with a direct `fquarry` invocation. The exit-1 clauses at `P2.md:769`, `P2.md:798` and `P5.md:1118` explicitly reserve or reject that value. The clean fixture returned 0. Mutated fixtures returned 3 and detected unknown commands, missing selectors, conflicting audiences, undefined and duplicate refusals, exit and meaning mismatches, and exits outside the allowed set.
