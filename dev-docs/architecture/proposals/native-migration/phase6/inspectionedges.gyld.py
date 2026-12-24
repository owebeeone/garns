"""Phase 6 | Local inspection edge repairs following inspectionrepair.gyld.py."""
from gyld import Component, model, use


class Edges(Component):
    scope = """Inspection-ReviewCode-2.md and Inspection-ReviewState-2.md closed the original five findings and identified two omissions at member 336684ce919cad26b015771487353ef5b6a56453. Inspection-RemPlan-2.md maps both to tests. The same private inventory requirement applies to resources selected by a bare alias and to explicit resource relationships. Keep changes local to the inspection example, selection tests and review records. Preserve runner, boundaries and existing retirement holds."""
    criteria = """Resolve an exact root only when it denotes a resource, source or view. Compare direct and alias requests within one batch. Separate reachability from resolution and reject the wrong owner for either path. Check fields on the selected resource and its row using their own receivers. Required and optional relationship clauses must expose a single target in the isolated example, and the wrong target must fail. Repeat inventory and removal checks on the cumulative result."""


@model
class InspectionEdges(Component):
    edges = use(Edges)
