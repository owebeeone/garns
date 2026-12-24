"""Phase 6 | Captured provider ownership after graphcloseverdict.gyld.py."""
from gyld import Component, model, use


class Focus(Component):
    scope = """Owner authorized a focused correction and renewed review of the GraphClose P2-1 blocker. Limit changes to native graph import, synthetic regressions and review records. Leave Python APIs, applications, SQL, grammar and dependencies untouched."""
    rule = """The provider used by a nested query must agree with the actual supplied at the declaring creation. Check captured bindings along the creation path, separating lexical capture from unrelated nested creation. Preserve ordinary lookup and existing source-position validation."""
    evidence = """All fourteen context_graphs tests passed. The new regression covers generic and plain inner modules with one and two levels of capture. Both corresponding inner copies and query bodies are swapped. A second mutation swaps the intermediate capture too. The original graphs must round-trip exactly and each mutation must fail. Full tests and both reviews pending."""


@model
class Captured(Component):
    focus = use(Focus)
