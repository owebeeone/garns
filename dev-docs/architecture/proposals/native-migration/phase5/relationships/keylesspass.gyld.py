"""Phase 5 | Explicit keyless resources and constrained targets"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """DRAFT for implementation review following afterdefaultsverdict.gyld.py and keyless.gyld.py. Owner approved a resource prefix and matching target constraints, then clarified that insertion needs no identity and that applications supply predicates for updates and deletions. These decisions supersede the earlier body marker and read-only proposal. They do not change ordinary resource identities or introduce general overload resolution."""
    scope = """GARNS grammar, generated parser table, native declaration, target selection, resolver and graph checking, regression coverage, CAPE translation and mapping evidence only. Reference-only dependencies, upstream source, SQL backend, Python production code and unrelated guide work. No claim of runtime execution, backend support or phase exit."""
    syntax = """Use public keyless resource before the name, with visibility as usual. An empty ordinary resource does not opt in. Keep the declaration and deployment identity while withholding per-row identity. Preserve row multiplicity and optional endpoints. No synthetic ID, pair uniqueness or implicit distinct. Existing CAPE task and machine association reads and deployment paths must remain intact."""
    selection = """Keep ordinary resource constraints keyed. A keyless resource target accepts explicitly keyless declarations, and a bare target admits either. A mismatched specialization is ineligible. A selected implementation error stays hard. Check both declaration orders, aliases, forwarding and direct failures. See keylessdispatch.gyld.py."""
    effects = """Permit duplicate inserts without an identity result. Require an explicit Boolean where predicate for set and remove. Every match is affected, including duplicate occurrences. Zero or many matches are valid. Applications choose the filter, including an explicit true, and bear responsibility for its selectivity. Validate row fields and expressions. Never target a link by individual identity. See keylessreads.gyld.py and keylessgraph.gyld.py for implemented boundaries."""
    verification = """Exercise both compiler modes, graph round trips and malformed graphs, ordinary keyed regressions and the CAPE source audit. Separate unsupported graph forms from language rejection. Repeat corpus counts and track pending obligations independently. Require Code and State review of the same candidate."""


@model
class KeylessPass(Component):
    ledger = use(Ledger)
