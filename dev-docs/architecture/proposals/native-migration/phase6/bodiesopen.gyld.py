"""Phase 6 | Open override comparisons after bodiesrepair.gyld.py"""
from gyld import Component, model, use


class Findings(Component):
    issue = """Bodies-ReviewCode-2.md and Bodies-ReviewState-2.md confirm closure of the original five failures but identify an open override regression. An independent comparison of the prior checkpoint and 47656ff3 confirms that an operation with matching Text parameters loses acceptance when no instance is created."""
    scope = """Bodies-RemPlan-2.md specifies controls. Use symbolic arguments for the inherited declaration in native library checks. Concrete use must neither mask a bad declaration nor be required to prove a valid open one. This does not authorize a different generic application model or new runtime behavior."""


@model
class BodiesOpen(Component):
    findings = use(Findings)
