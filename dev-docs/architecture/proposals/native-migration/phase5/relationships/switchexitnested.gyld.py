"""Phase 5 | Nested policy and external resource use repair"""
from gyld import Component, model, use


class Scope(Component):
    authority = """DRAFT. Following switchexitcollectionsverdict.gyld.py the owner directed correction of all three defects and surrounding combinations, followed by independent review against explicit acceptance criteria. See SwitchExit-RemPlan-9.md and SwitchExit-ReviewCode-9.md and SwitchExit-ReviewState-9.md. Preserve ../../plan.gyld.py Switch and Review. Limit edits to native resolver and graph, tests, evidence and workspace lock. Parser, application models, Python product, SQL and dependencies remain reference-only."""
    criteria = """A and B require equivalent payload traversal in declaration proof and field checking at every nesting level. Preserve guard and both arm checks and reject unproved conversions. C requires structural validation of the full external resource atom throughout supported resource use types. D preserves prior report and graph regressions and requires the application and installed routes. E requires two independent GO verdicts on the same tuple, zero unresolved P0 to P2 and recorded P3 follow-ups."""


@model
class SwitchExitNested(Component):
    scope = use(Scope)
