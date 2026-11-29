## Appendix I — Refusal catalogue

### I.1 Grammar

A refusal is a first-class result, not an error. Under FMT-ENV-1 (§12.4) the envelope carries the `exit` code and
scoped `next_actions`, and a `RefusalView` carries the code (`FQUARRY-REF-nnn`), kind, a bounded `why`, the visible
evidence and scope, a structured reason, the retry class, an optional hint and docs. Exit codes (spine §S10, §12.4): 0
success, 2 usage or invalid input (FQUARRY-REF-492 for CLI usage, FQUARRY-REF-501 for FA caller input), 3 domain law,
4 degraded, 5 foundation I/O, 6 conflict or stale, 7 safety or authorization, 8 verification failure, 9 outcome
unknown; never 1. An exit-4 result can still carry admitted claims, and an epistemic `Indeterminate` is exit 0 or 4.
Exit 9 means a durable effect may exist: the remedy is the owning route's status query on the original occurrence,
request or FA slot (§§12, 32, 33, 39), never a blind retry. Each suggested command is governed by the current verb
registry, scope and receiving guard (§34). An agent that receives a refusal should never be able to get the same
effect by rewording the request. BD-007 requires a fixture for every registered code and its exit.

### I.2 Blocks

Spine §S10 allocates the blocks. The owner of each code is its **Defined in** section in the generated catalogue
(I.3); shared uses and context-specific remedies stay in the owning section.

| Block | Meaning |
|---|---|
| 100–199 | domain law and semantics |
| 200–249 | evidence, provenance, staleness, claim support |
| 250–299 | data lane: licence, confidentiality, quarantine, mirrors (270 = circular validation) |
| 300–399 | authority, mandate, worlds, admission, walls, separation of duties, release |
| 400–489 | claim limits |
| 490–499 | Part II no-claim wording guards (490), envelope, exact-number, status and flag validation (491) and CLI usage (492) |
| 500–599 | integration: FA bridge (501–529), runtime and suite/scope (530–534), workers, oracles and MCP |
| 600–699 | gym |
| 700–799 | market wall and commercial (701 keeps its number) |
| 800–899 | deposit, plant, product and quality |

### I.3 Catalogue

<!-- GEN:REFUSALS -->
