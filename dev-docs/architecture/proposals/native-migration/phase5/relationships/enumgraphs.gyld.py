"""Phase 5 | Nominal enum membership in selected application graphs"""
from gyld import Component, model, use


class Membership(Component):
    scope = """The owner authorized enum graph work in batch 2 following afterdefaultsverdict.gyld.py. The contextual checks described in literals948.gyld.py establish whether a variant belongs to the destination enum. This increment publishes selected component declarations and the variant references already checked for query comparisons, singleton enum guards and direct operation assignments. It does not publish field defaults or introduce a storage representation."""
    facts = """A selected enum is a type with no record fields. Its TypeDetails.variants sequence references distinct enum_variant declarations in authored order. The nested path, source position, and binding context belong to that selected enum. Equal names across separate creations do not merge their identities. Consumers use variants() for membership. Non-enums omit this optional sequence on the wire, preserving existing graph documents."""
    links = """The expression name edge selects the variant. Its result type selects the nominal enum. Import checks membership, ordering, the selected provider reached through the authored path, and the expression result type. The independent operation path check detects a stripped reference. Import validates published facts without invoking resolution or authenticating source text."""
    evidence = """native/resolver/tests/enum_graph.rs covers ordered declarations, created modules, query and write bindings, and mutations of the member sequence and expression links. tests/test_native_enum_graph.py exercises native and restored Python views. Declaration membership does not promise support for additional expression forms, detached file declarations or a backend enum implementation."""


@model
class EnumGraphs(Component):
    membership = use(Membership)
