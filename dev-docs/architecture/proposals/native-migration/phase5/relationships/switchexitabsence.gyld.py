"""Phase 5 | Optional promotion, empty carriers and supports"""
from gyld import Component, model, use


class Scope(Component):
    authority = """DRAFT. Following switchexitnestedverdict.gyld.py the owner directed a combined repair in all four areas and re-review under the same SwitchExit-RemPlan-9.md criteria A through E. See SwitchExit-RemPlan-10.md and SwitchExit-ReviewCode-10.md and SwitchExit-ReviewState-10.md. Preserve ../../plan.gyld.py Switch and Review. Only native resolver and graph, tests, evidence and workspace lock may change. Parser, applications, Python product, SQL backend and dependencies remain reference-only."""
    invariant = """Promotion follows optional destinations only. Presence and empty shapes can be proved independently of a record's type parameter where no payload is converted. Preserve module binding obligations as exercised in generic_defaults.rs and test_nullable_defaults.py. Keep bare external resource operands inside supports subject to the same token validation as resource use types."""


@model
class SwitchExitAbsence(Component):
    scope = use(Scope)
