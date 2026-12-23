"""Phase 5 | Typed context references in the checked graph"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """Batch 2 follows the context publication gap in queries9.gyld.py and afterdefaultsverdict.gyld.py. Scope includes native resolver graph publication and import, synthetic Rust controls and the changed publication expectation in tests/test_expression_rules.py. No schema, generated code, Python product, host execution or backend change."""
    representation = """A selected data context keeps its host declaration kind. The existing field view carries its declared type, including an applied identity type and its resource argument. It has no storage relationship properties. A bare read uses the name edge and the same type as its result. A callable with no parameters still uses the callable view and a call edge. Resolving data declarations before bodies preserves forward references."""
    validation = """Verify the syntax spelling, declaration view, result type, bindings and lexical component of each context read. Use inventory membership for world declarations. A provider outside the inventory requires the corresponding module path and an unambiguous local declaration. Respect query parameters and row scope. Reject a call to a data declaration and a missing local context argument in predicate and type guards. This checks consistency of the graph without authenticating an independently rewritten source or invoking a provider."""
    separate_finding = """The genericgraphs installed wheel accepts a context in an intent guard and accepts a generic context selected with Integer or Text. For requires context actor:Text, standalone query output show actor instead yields E_NATIVE_REPORT_UNSUPPORTED. With requires pure function greet(who:Text):Text, show greet(actor) yields E_ARGUMENT_KIND. Both stop before graph publication. This limits query output forms and does not block checked guard or filter reads. Assess the intended source semantics separately before extending the query checker."""
    evidence = """native/resolver/tests/context_graphs.rs covers repeated instances, forward reads, zero argument calls, parameter shadowing, resource identity in authority and filters, detached providers and pure host arguments. Corruption controls redirect or remove edges and alter declared or result types. The Python query check compares live and reimported reference and type identities. No phase exit or independent review claimed."""


@model
class ContextGraphs(Component):
    ledger = use(Ledger)
