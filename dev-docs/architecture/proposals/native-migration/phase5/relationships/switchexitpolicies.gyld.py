"""Phase 5 | Owner-directed repair following the coverage review"""
from gyld import Component, model, use


class Scope(Component):
    authority = """DRAFT. Following switchexitcoverageverdict.gyld.py the owner directed correction of all nine findings, starting with the assignment regression, then independent re-review. See SwitchExit-RemPlan-6.md and SwitchExit-ReviewCode-6.md and SwitchExit-ReviewState-6.md. Preserve ../../plan.gyld.py Switch and Review. Limit changes to native checker and graph, tests, review evidence and workspace lock. No parser, application, Python product, SQL or dependency changes."""
    invariant = """An explicit argument supplies the binding regardless of a formal default. A sibling of the identical symbolic type supplies an assignment without concrete evaluation. Actual applications still need normal checking. Check runtime callbacks and collections in the enclosing frame, preserving selected coverage. Validate imported value and type syntax recursively before graph access."""


@model
class SwitchExitPolicies(Component):
    scope = use(Scope)
