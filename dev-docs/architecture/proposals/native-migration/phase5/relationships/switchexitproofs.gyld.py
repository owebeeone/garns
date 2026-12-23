"""Phase 5 | Owner-directed field proof and expression repair"""
from gyld import Component, model, use


class Scope(Component):
    authority = """DRAFT. Following switchexitpoliciesverdict.gyld.py the owner authorized all five repairs in one pass followed by independent review. See SwitchExit-RemPlan-7.md and SwitchExit-ReviewCode-7.md and SwitchExit-ReviewState-7.md. Preserve ../../plan.gyld.py Switch and Review. Native resolver and graph, regression tests, review evidence and workspace lock only. Parser, application models, SQL backend, Python product and dependencies remain reference-only."""
    invariant = """Object labels stay structural while dynamic values use the field expression checker. A sibling of identical symbolic type may supply a default or assignment, including promotion to an optional with that exact payload. An open constructor alone cannot prove assignability. Graph value slots must preserve the grammar's comparison tails, supports expressions and operator precedence. Only explicit grouping resets precedence. Verify both public graph routes and malformed imports."""


@model
class SwitchExitProofs(Component):
    scope = use(Scope)
