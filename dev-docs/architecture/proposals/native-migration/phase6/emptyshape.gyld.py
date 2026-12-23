"""Phase 6 | Empty structural type after genericverdict.gyld.py"""
from gyld import Component, model, use


class Decision(Component):
    scope = """The owner approved an empty structural type matching any record. In historical case 51.1 the argument in module M[type T] {} export create M[{}] as x is a type. Preserve the object interpretation in value positions. Keep grammar, Python, applications, SQL, formatter and dependencies unchanged."""
    representation = """Use a canonical builtin for the empty structural type. In a structural constraint there are no required members, but the candidate still has to be a record. Distinguish exact type patterns from structural satisfaction. Keep ordinary scalar and collection types outside the match. Check dependent bindings after substitution. No implicit permission for nonempty structural type literals."""
    evidence = """The previous release rejects the historical application of M in both modes and accepts malformed imported builtin references carrying arguments. Exercise type and value positions, selected instances, concrete and deferred constraints, aliases, defaults, specialization and graph validation in empty_structural.rs and empty_shape_graph.rs. Require independent review and historical replay before acceptance."""


@model
class EmptyShape(Component):
    decision = use(Decision)
