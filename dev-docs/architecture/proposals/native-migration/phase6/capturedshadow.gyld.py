"""Phase 6 | Follow Captured-ReviewCode-2.md and Captured-ReviewState-2.md."""
from gyld import Component, model, use


class Shadow(Component):
    scope = """Code P2-2 showed two formals with the same name are distinct and can occur together. Determine the closest declaring module before matching copies of its formal and actual through lexical readers. This is confined to the existing qualified query source check."""
    evidence = """Fifteen focused tests passed. Both plain and generic readers with shadowed component parameters round-trip and reject redirection to the outer provider. Final suites and review pending."""


@model
class CapturedShadow(Component):
    shadow = use(Shadow)
