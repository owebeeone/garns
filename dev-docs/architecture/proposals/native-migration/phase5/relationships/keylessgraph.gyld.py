"""Phase 5 | Keyless resource graph publication and import"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """The owner's later rulings following keyless.gyld.py authorize the explicit keyless resource prefix, duplicate appends without returned identities, and update and removal of every occurrence matching application criteria. See keylessdispatch.gyld.py for template matching. This subject covers Rust graph publication and import only."""
    transport = """The existing resource constraint sequence carries the original KW_KEYLESS token with its authored coordinates. A keyless declaration has exactly that marker, a concrete record row, and absent identity paths. The graph-local declaration identity still identifies the owner and selected declaration. Ordinary resource encoding stays unchanged. Missing or empty identity paths alone do not confer keylessness. Import verifies the marker, row, fields and component bindings. A keyless resource cannot supply the type argument of an applied identity or support inverse identity lookup."""
    writes = """Each standalone new effect retains its own checked target reference. Matching occurrences remain separate in the operation tree. Filtered set and remove retain the where token, Boolean condition, parameter edges, row projections and checked resource. Import uses the selected component binding and name to validate the target and verifies each direct row field against the same receiver. Identity-based writes and unfiltered set or remove grant no such access."""
    evidence = """native/resolver/tests/keyless_graph.rs exercises two module instantiations, nullable endpoints and deletion, duplicate insertions, filtered mutation, graph round trips and altered markers, resource targets, filters, identity references and owner links. native/resolver/tests/application_graph.rs contains the unchanged ordinary application JSON fixture. These tests check structural consistency of recorded facts. They neither run a storage backend nor authenticate graph contents against external source text."""
    limits = """The existing graph encodes assignment heads structurally. The resolver checks assignments against the row before publication. Import does not repeat full type checking or execute criteria. The direct filter projection checks do not establish support for nested query bindings, calls or multi-hop paths in mutation filters. Graph support for other operation forms remains separate."""


@model
class KeylessGraph(Component):
    ledger = use(Ledger)
