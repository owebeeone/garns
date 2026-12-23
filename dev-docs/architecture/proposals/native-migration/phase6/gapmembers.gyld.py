"""Phase 6 | Local qualified member correction following gapbindings.gyld.py."""
from gyld import Component, model, use


class Correction(Component):
    evidence = """Gaps-ReviewCode-3.md and Gaps-ReviewState-3.md demonstrate that qualified selections can have equal suffixes and multiple targets on one module. Keep exact resolved member and provider references on the existing expression children for package or alias heads. Require agreement with the parent selection. Keep the inventory resolution path for direct names and bound shared sources. No grammar, schema or consumer changes."""
    limits = """This checks reference consistency in the provided graph. It does not reconstruct the original source or independently authenticate a coordinated rewrite of all evidence. Regression controls change each path reference independently in both directions."""


@model
class GapMembers(Component):
    correction = use(Correction)
