"""Phase 6 | Repair after GraphClose-ReviewCode.md and GraphClose-ReviewState.md."""
from gyld import Component, model, use


class Ownership(Component):
    scope = """Follow graphclose.gyld.py and GraphClose-RemPlan.md. Both reviewers reproduced query-local binding substitution. A provider without direct members also needs its detached creation recognized."""
    result = """Follow the inventory instance to its module and check the formal binding and positional actual. An exact detached component may have descendants without a direct inventory. Keep collision rejection. Eleven focused tests pass including coordinated swaps, sibling redirection and detached nested providers. Re-review required."""
    validation = """A trial lookup by world membership alone failed positive controls because creation targets can sit outside the inventory. Discarded that trial. Overlapping builds invalidated two documentation test inputs on the first candidate after 1257 native passes. Rerun the revised source on its own."""


@model
class GraphRepair(Component):
    ownership = use(Ownership)
