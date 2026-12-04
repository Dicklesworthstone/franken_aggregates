# Operator Data-Access Package (WP-31 / BD-056)

**Status:** DESIGN (M0 package assembled; Evidence Lead human review `Pending`; partner review tracked by M2 under `BD-045` / `OPEN-PROG-2`).
**Synthetic & Confidentiality Notice:** Every export example, identifier, mass, timestamp, and placeholder dollar amount in this directory is **100% synthetic** (`synthetic: true`). Zero personal data, zero real operators, zero real customers, zero real people, and zero real market prices appear anywhere in this package or repository (`AGENTS.md`, `INV-P8`, `FQUARRY-REF-701..704`).

## Purpose and Scope (`§6.5`, `WP-31`)

The operator data-access program starts at M0 under `OPEN-PROG-2` without waiting for a signed grant. Its goal is to give the project **owner** (never an agent) a concrete, verifiable technical and governance package to evaluate with a prospective operator partner by M2:

- **Owner-only outward contact:** Only the human owner contacts any prospective operator (`§6.5`, `WP-31`).
- **Fail-closed default (`OPEN-PROG-2`, `KILL-PROG-SHADOW`):** If no read-only grant is executed, the synthetic gym and `Replay` continue unchanged; physical-lane shadow claims remain `Pending` / `Replay`-only.
- **No actuation (`NONGOAL-1`, `INV-P3`):** FrankenAggregates never writes to or actuates any scale, plant PLC, dispatch, quoting, ERP, or accounting system. All shadow intake is strictly read-only.

## Package Manifest

| Item | Plan Source | Path |
|---|---|---|
| Data inventory | WP-31 | [data_inventory.md](data_inventory.md) |
| Synthetic export examples (7 families) | §6.5 | [examples/](examples/) (`tickets.csv`, `scale.csv`, `plant_historian.csv`, `lab.csv`, `maintenance.csv`, `quotes.csv`, `ar.csv`) |
| Registered dialect rows (`FMT-DIALECT-1`) | WP-31, ADR-DATA-05 | `registries/dialects.toml` (`synthetic_partner_*_v1`) & `fquarry-ingest::dialect` |
| Join-key map | §6.5 | [join_key_map.md](join_key_map.md) |
| Source-quality and timing checklist | §6.5 | [source_quality_and_timing_checklist.md](source_quality_and_timing_checklist.md) |
| Minimum viable export (`MVE`) | WP-31 | [minimum_viable_export.md](minimum_viable_export.md) |
| Authorized-use and grant template | §6.5, WP-31 | [authorized_use_and_grant_template.md](authorized_use_and_grant_template.md) |
| Governance package | WP-31 | [governance.md](governance.md) |
| Proposed user workflow | §6.5 | [proposed_user_workflow.md](proposed_user_workflow.md) |
| First measurable decision | §6.5, §47 | [first_measurable_decision.md](first_measurable_decision.md) |
| Evidence Lead review record (human-authored) | §44.1, §47 | [EVIDENCE_LEAD_REVIEW.md](EVIDENCE_LEAD_REVIEW.md) |
