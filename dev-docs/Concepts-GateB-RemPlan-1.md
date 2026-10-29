# Concepts Gate B remediation 1

Status: correction planned, P2-1 remains open until independent verification.
Reviewed tuple: workspace 2b5ec83dd7d60c14057a1280a132e838842a1a9a /
member 9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf.
Code reports GO; State reports one local P2. This is remediation round 1.

| Finding | Disposition | Closure test |
|---|---|---|
| State P2-1 | Complete needed formal and return-type validation before retaining a dependent actual mismatch; preserve hard independent signature errors and receiver-only arity; no body execution | Both routes, malformed later formal type and return type, positional/reordered named calls, wrong-name/arity controls, valid-signature dependent mismatch still falls back |

Validate the signature as a complete required interface. If type formation itself
can fail dependently, preserve shared typed scheduling so an earlier dependent
type error cannot hide an independent later signature error. Do not merely move
one early return, broaden dependence, or catch hard diagnostics. Reuse existing
shared scheduling where needed; no new interpreter, binder or exception policy.

Editable components: the affected callable validity adapters and focused tests.
No graph/API, architecture or unrelated Gate C work in this patch. Check the
promoted selected-world analyze path as well as ordinary whole-file checking,
since whole-file definition validation must not mask a path-specific gap.
Settle one merged correction and ask the same two reviewers to verify it.
