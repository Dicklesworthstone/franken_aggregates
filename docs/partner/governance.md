# Operator Data-Access Governance Package (`WP-31`, `§6.5`, `§21`, `§38`)

**Label:** DESIGN (`ADR-DATA-01..05`, `ADR-AUTH-01`, `ADR-AUTH-05`, `ADR-LIC-01`, `INV-P3`, `INV-P8`).
This governance package documents the technical enforcement gates and human controls protecting an operator partner's data from intake through retirement.

## 1. Typed World and Lane Separation

| Layer | Enforcement Mechanism | Refusal on Violation |
|---|---|---|
| Four-world boundary (`ADR-AUTH-01`) | Partner data live strictly in `Shadow` (read-only observation + private drafts); never `Sim` commitments, never `Reality` public monitor, never `Public` twin | `FQUARRY-REF-307` (exit 7) |
| Typed data lanes (`§7 L4`) | `Synthetic`, `Public`, and `Tenant` lanes are separate types; `synthetic: bool` is unremovable; `Tenant` artifacts never satisfy public gates or mix into `Public` | `FQUARRY-REF-259` (exit 7), `FQUARRY-REF-460` (exit 7) |
| Repository hygiene (`AGENTS.md`) | Zero raw mirror bytes, zero tenant exports, zero personal data, and zero prospective partner names enter git or RCH remote build syncs | `GATE-SCOPE-01` / review gate |

## 2. Technical Quarantine and Privacy Controls

1. **Strict dialect registration (`INV-DATA-4`):** Every inbound CSV/table must match a registered `FMT-DIALECT-1` row in `registries/dialects.toml`; unrecognized schemas fail closed (`FQUARRY-REF-260`, exit 3).
2. **Row conservation (`FQUARRY-REF-261`, exit 8):** Every input row is accounted for as `Accepted`, `Quarantined`, or structurally `Excluded`; `rows_dropped` must equal `0`.
3. **PII column drop + residual scan (`FQUARRY-REF-265`, exit 7):** Columns listed in `pii_drop_columns` are dropped before persistence while their `>=3`-character tokens are scanned against every emitted field, including free-text notes.
4. **Suppression & differencing integrity (`INV-DATA-6`, `ADR-DATA-03`):** Suppressed cells stay typed `Absence` (`FQUARRY-REF-254`, exit 3 on zero-coercion); confidentiality predicates compose conjunctively (`FQUARRY-REF-252`, exit 7 on reconstruction risk).
5. **Untrusted text containment (`ADR-DATA-05`):** All free-text notes remain `Untrusted<Text>` and are rejected by `G-NEXT-1` (`remedy.rs`) if shell metacharacters or unvalidated text ever attempt to enter a CLI `NextAction`.

## 3. Competition Wall & Legal Gates (`§21`, `OPEN-PROG-1`, `OPEN-WALL-1`, `OPEN-LIC-1`)

- **No non-public competitor data (`FQUARRY-REF-701`):** Screened by provenance before persistence, never by cosmetic field scrubbing.
- **No joint pricing / rival tracking / bid rotation (`FQUARRY-REF-702`):** Single-firm shadow analysis only; pricing modules stay Sim-only until `OPEN-PROG-1` counsel review completes.
- **Suite licence rider (`ADR-LIC-01`, `OPEN-LIC-1`):** Until resolved by the licensor, zero Restricted-Party-hosted model calls are admitted (`FQUARRY-REF-269`, exit 7).

## 4. Human Role Accountability (`§44.1`)

- **Owner:** Sole person authorized to initiate partner outreach, negotiate grants, and resolve `OPEN-PROG-2` / `OPEN-DATA-6`.
- **Evidence Lead:** Independent human role who reviews this package's digest and records a dated review verdict in `docs/partner/EVIDENCE_LEAD_REVIEW.md` (never authored by an agent).
- **Independent Verifier (`fquarry-verify`):** Separately re-runs deterministic quarantine, conservation, and join-key checks under its own trust root before any gate reaches `Pass` (`ADJ-R1-3`).
