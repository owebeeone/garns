"""Phase 6 | Follow GraphClose-ReviewCode-2.md and GraphClose-ReviewState-2.md."""
from gyld import Component, model, use


class Binding(Component):
    scope = """Local repair of the same import check under graphrepair.gyld.py. Both reviewers found a missing-binding variant. The owner asked to fix graph failures while keeping validation intact."""
    evidence = """The owning creation determines the component binding required before lexical lookup. Check the component arguments even if both local and creation bindings disappear. Twelve focused tests pass, including outer namesakes with single and multiple formals and both omission mutations. Full verification and renewed review pending."""


@model
class GraphBinding(Component):
    binding = use(Binding)
