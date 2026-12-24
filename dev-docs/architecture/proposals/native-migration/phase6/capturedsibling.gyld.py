"""Phase 6 | Sibling traversal after Captured-ReviewCode.md and Captured-ReviewState.md."""
from gyld import Component, model, use


class Sibling(Component):
    scope = """Both reviewers reproduced P2-1 on the same valid sibling graph. Preserve the lexical reader when stepping across a creator whose declaration does not enclose it. Continue until the actual declaring ancestor supplies the provider."""
    evidence = """All fourteen focused tests pass. The capture test includes generic and plain siblings, nested and direct readers, exact round trips and coordinated substitutions including intermediate copies. Additional wheel probes for one through five intervening creation levels round-tripped. Independent closure review and full gates pending."""


@model
class CapturedSibling(Component):
    sibling = use(Sibling)
