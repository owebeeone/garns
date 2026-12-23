"""Phase 6 | Review corrections following declarations.gyld.py"""
from gyld import Component, model, use


class Corrections(Component):
    scope = """Declarations-ReviewCode.md and Declarations-ReviewState.md found two distinct breaches of the scoped declaration check at 518600e. Preserve baseline obligations for unbound trait guards in selected analysis. Require bare specialized trait fields, checking direct tokens as well as child nodes. See Declarations-RemPlan.md for the merged checks."""
    boundary = """Presence of diagnostics in historical library checking, validity of a selected specialization and completeness of the enclosing world are distinct observations. A valid selection cannot authorize publishing other unproved declarations. No public contract changes."""


@model
class DeclarationRepair(Component):
    corrections = use(Corrections)
