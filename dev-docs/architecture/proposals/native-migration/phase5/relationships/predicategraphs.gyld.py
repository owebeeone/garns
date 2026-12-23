"""Phase 5 | Publication and import of existential predicates"""
from gyld import Component, model, use


class PredicateBindings(Component):
    scope = """Batch 2 addresses the predicate graph gap in afterdefaultsverdict.gyld.py. The owner chose an explicit existence test as recorded in guards16.gyld.py. Publish the checked read with the existing graph contract. This change covers the native resolver and focused regression tests only. No new source syntax, query semantics, host execution or backend behavior."""
    publication = """An existence test can be true even if its row alias is unused. Require a checked resource reference and source binding at the head before publishing the predicate. Use the selected component and ordinary expression edges for the source, each projection and each correlated read. A keyless row can supply its fields but cannot supply a bare identity operand. See keylessgraph.gyld.py."""
    validation = """Reconstruct the source from the world inventory, component markers and path before admitting a new alias. The alias cannot replace a predicate parameter, the reserved row name or an enclosing alias. Keep outer rows visible in nested conditions. Verify each row reference against the visible binding and validate field identity and result type against the selected receiver. Reimport checks internal consistency without authenticating the source text or repeating type inference."""
    evidence = """native/resolver/tests/predicate_graphs.rs exercises selected and library validation, checked graph round trips, forged source and owner edges, crossed field identities, shadowing and redirected correlated reads. Complementary native tests include source_bindings.rs, predicate_guards.rs, application_graph.rs and keyless_graph.rs. This record grants no phase exit."""


class EveryFinding(Component):
    observation = """Separate pre-existing limitation in the keylessclose installed wheel. In predicate P(xs:list[Text])=every x in xs {x=="ok"}, the collection path references xs but the use of x has a structural path. Replacing just that use token with z still passes from_graph_json. This leaves a free name undetected on import. Consider reconstructing the element scope and validating its uses in a separately authorized change. The explicit resource existence test does not depend on collection quantification."""


@model
class PredicateGraphs(Component):
    bindings = use(PredicateBindings)
    separate_finding = use(EveryFinding)
