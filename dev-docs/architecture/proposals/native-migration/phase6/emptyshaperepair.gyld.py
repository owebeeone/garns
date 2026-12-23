"""Phase 6 | Empty shape review correction following emptyshape.gyld.py"""
from gyld import Component, model, use


class Repair(Component):
    findings = """EmptyShape-ReviewCode.md and EmptyShape-ReviewState.md each identify one P2 in ade5225. Both demonstrate the same inconsistency between direct constraints and callable admission. See EmptyShape-RemPlan.md for the regression matrix."""
    rule = """Under the owner's record-only ruling, the callable path should preserve the declared operand for structural admission. Transparent aliases to records qualify. A distinct value declaration backed by a record does not. Keep unrelated scalar evaluation unchanged."""


@model
class EmptyShapeRepair(Component):
    repair = use(Repair)
